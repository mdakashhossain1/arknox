//! The client's side of a quotation: the page behind the view link, its PDF, the email code
//! and the client's own acceptance (`docs/specs/sales-backend.md`, "Public view and accept",
//! build order 11).
//!
//! The token arrives in the request body only. An unknown, revoked or withdrawn link all
//! answer the same `link_unavailable`. A code is 6 digits, kept only as a keyed hash, works
//! for 10 minutes and once, allows 5 tries, and is made by the job that mails it, so none
//! waits in the queue. A new code ends the old one; at most one a minute and five a day.

use axum::http::StatusCode;
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use chrono::{Duration, Utc};
use loco_rs::prelude::*;
use rand::{Rng, RngCore};
use sea_orm::{
    sea_query::Expr, ActiveValue::Set, DatabaseTransaction, FromQueryResult, Statement,
    TransactionTrait,
};
use serde_json::json;
use uuid::Uuid;

use super::{
    acceptance::{self, ClientAcceptance},
    content,
    quotations::{content_of, display_number, totals_response},
    render::Snapshot,
};
use crate::{
    billing::{conflict, invalid},
    clients, company,
    controllers::coded_error,
    dtos::sales::{
        PublicAcceptedResponse, PublicLineResponse, PublicPartyResponse, PublicQuotationResponse,
        PublicSectionResponse, PublicStageResponse,
    },
    email::{self, Outgoing, Purpose},
    files,
    identity::{clean_name, token_hash},
    jobs::{self, Kind, NewJob},
    models::{
        billing_settings, files as file_rows, organizations, quotation_activity, quotation_codes,
        quotation_versions, quotations,
    },
    pdf::labels::Language,
    staff_access::{self, not_found},
};

/// How long a code works.
const CODE_MINUTES: i64 = 10;
/// Tries a code allows.
const CODE_TRIES: i32 = 5;
const CODES_A_DAY: u64 = 5;
/// Codes one address (an IPv4 address or an IPv6 /64) may ask for in an hour, across all
/// quotations, so whoever holds a forwarded link cannot use up the client's daily codes.
const CODES_AN_HOUR_PER_ADDRESS: u64 = 3;
const DESIGNATION_LIMIT: usize = 100;

fn unavailable() -> Error {
    coded_error(
        StatusCode::NOT_FOUND,
        "link_unavailable",
        "link_unavailable",
    )
}

fn too_many() -> Error {
    coded_error(
        StatusCode::TOO_MANY_REQUESTS,
        "too_many_attempts",
        "too_many_attempts",
    )
}

/// The quotation a token opens, or `link_unavailable`. A withdrawn quotation opens nothing.
async fn find<C: ConnectionTrait>(db: &C, token: &str) -> Result<quotations::Model> {
    if token.is_empty() || token.len() > 100 {
        return Err(unavailable());
    }
    let quotation = quotations::Entity::find()
        .filter(quotations::Column::TokenHash.eq(token_hash(token)))
        .one(db)
        .await?
        .ok_or_else(unavailable)?;
    if quotation.withdrawn_at.is_some() || quotation.current_version.is_none() {
        return Err(unavailable());
    }
    Ok(quotation)
}

async fn locked(txn: &DatabaseTransaction, token: &str) -> Result<quotations::Model> {
    let quotation = find(txn, token).await?;
    let quotation = quotations::Entity::find_by_id(quotation.id)
        .lock_exclusive()
        .one(txn)
        .await?
        .ok_or_else(unavailable)?;
    // The link may have been revoked or changed while this request waited for the lock.
    if quotation.token_hash.as_deref() != Some(token_hash(token).as_str())
        || quotation.withdrawn_at.is_some()
    {
        return Err(unavailable());
    }
    Ok(quotation)
}

async fn current_version<C: ConnectionTrait>(
    db: &C,
    quotation: &quotations::Model,
) -> Result<quotation_versions::Model> {
    let n = quotation.current_version.ok_or_else(unavailable)?;
    quotation_versions::Entity::find()
        .filter(quotation_versions::Column::QuotationId.eq(quotation.id))
        .filter(quotation_versions::Column::N.eq(n))
        .filter(quotation_versions::Column::IssuedAt.is_not_null())
        .one(db)
        .await?
        .ok_or_else(unavailable)
}

fn expired(quotation: &quotations::Model, today: chrono::NaiveDate) -> bool {
    quotation.link_expires_on.is_some_and(|day| day < today)
}

fn state(quotation: &quotations::Model, today: chrono::NaiveDate) -> &'static str {
    if quotation.accepted_at.is_some() {
        "accepted"
    } else if expired(quotation, today) {
        "expired"
    } else {
        "open"
    }
}

/// Counts the view: the first and last time, the count, and one `opened` row an hour.
async fn count_view(db: &DatabaseConnection, quotation: &quotations::Model) -> Result<()> {
    let now = Utc::now();
    quotations::Entity::update_many()
        .col_expr(
            quotations::Column::ViewedAt,
            Expr::cust("COALESCE(viewed_at, now())"),
        )
        .col_expr(quotations::Column::LastViewedAt, Expr::current_timestamp())
        .col_expr(quotations::Column::ViewCount, Expr::cust("view_count + 1"))
        .filter(quotations::Column::Id.eq(quotation.id))
        .exec(db)
        .await?;
    let recent = quotation_activity::Entity::find()
        .filter(quotation_activity::Column::QuotationId.eq(quotation.id))
        .filter(quotation_activity::Column::Kind.eq("opened"))
        .filter(quotation_activity::Column::CreatedAt.gt(now - Duration::hours(1)))
        .one(db)
        .await?;
    if recent.is_none() {
        quotation_activity::ActiveModel {
            pid: Set(Uuid::new_v4()),
            quotation_id: Set(quotation.id),
            kind: Set("opened".to_owned()),
            ..Default::default()
        }
        .insert(db)
        .await?;
    }
    Ok(())
}

/// The page. Opening it counts as a view.
///
/// # Errors
///
/// `link_unavailable`.
pub async fn view(ctx: &AppContext, token: &str) -> Result<PublicQuotationResponse> {
    let db = &ctx.db;
    let quotation = find(db, token).await?;
    let version = current_version(db, &quotation).await?;
    let today = billing_settings::Model::today(db).await?;
    count_view(db, &quotation).await?;
    let document = content_of(&version)?;
    let snapshot: Snapshot = version
        .snapshot
        .clone()
        .map(serde_json::from_value)
        .transpose()
        .map_err(|err| Error::Message(err.to_string()))?
        .unwrap_or_default();
    let taxable = version.subtotal - version.discount;
    let stage_amounts = content::stage_amounts(&document.stages, taxable);
    let accepted = quotation
        .accepted_on
        .zip(quotation.accepted_name.clone())
        .map(|(on, name)| PublicAcceptedResponse {
            on: on.to_string(),
            name: if quotation.accepted_via.as_deref() == Some("link") {
                name
            } else {
                // A staff member recorded it: their name stays in the app.
                String::new()
            },
        });
    Ok(PublicQuotationResponse {
        state: state(&quotation, today).to_owned(),
        number: quotation.number.map(display_number).unwrap_or_default(),
        version: version.n,
        title: version.title.clone(),
        language: version.language.clone(),
        currency: version.currency.clone(),
        valid_until: version.valid_until.to_string(),
        link_expires_on: quotation
            .link_expires_on
            .unwrap_or(version.valid_until)
            .to_string(),
        company: PublicPartyResponse {
            name: snapshot.company.name,
            lines: snapshot.company.lines,
            tax_id: snapshot.company.tax_id,
            email: snapshot.company.email,
        },
        client: snapshot.client.name,
        lines: document
            .lines
            .iter()
            .map(|line| PublicLineResponse {
                name: line.name.clone(),
                details: line.details.clone(),
                quantity: content::decimal(line.quantity),
                unit: line.unit.clone(),
                rate: line.rate,
                amount: line_amount(line.quantity, line.rate),
            })
            .collect(),
        stages: document
            .stages
            .iter()
            .zip(stage_amounts)
            .map(|(stage, amount)| PublicStageResponse {
                title: stage.title.clone(),
                amount,
                due: stage.due.clone(),
                date: stage.date.map(|day| day.to_string()),
            })
            .collect(),
        sections: document
            .sections
            .iter()
            .map(|section| PublicSectionResponse {
                heading: section.heading.clone(),
                body: section.body.clone(),
            })
            .collect(),
        terms: document.terms.clone(),
        totals: totals_response(&version),
        accepted,
    })
}

/// A line's amount the way the totals work it out: quantity in hundredths, half up.
fn line_amount(quantity: i64, rate: i64) -> i64 {
    let value = i128::from(quantity) * i128::from(rate);
    i64::try_from((value + 50).div_euclid(100)).unwrap_or(i64::MAX)
}

/// The stored PDF of the version on the page. Never compiles.
///
/// # Errors
///
/// `link_unavailable`, or `expired` for an open quotation past its link's last day.
pub async fn pdf(ctx: &AppContext, token: &str) -> Result<(String, Vec<u8>)> {
    let quotation = find(&ctx.db, token).await?;
    let today = billing_settings::Model::today(&ctx.db).await?;
    if quotation.accepted_at.is_none() && expired(&quotation, today) {
        return Err(conflict("expired"));
    }
    let version = current_version(&ctx.db, &quotation).await?;
    let id = version.pdf_file_id.ok_or_else(unavailable)?;
    let file = file_rows::Entity::find_by_id(id)
        .one(&ctx.db)
        .await?
        .ok_or_else(not_found)?;
    Ok((file.name.clone(), files::bytes(ctx, &file).await?))
}

/// `h***@asha.example`: enough to recognise the address, not to learn it.
fn masked(email: &str) -> String {
    let (local, domain) = email.split_once('@').unwrap_or((email, ""));
    let first: String = local.chars().take(1).collect();
    format!("{first}***@{domain}")
}

/// The address a code goes to: the one the quotation was last mailed to, else the client's.
/// Copy addresses never get it.
async fn code_address<C: ConnectionTrait>(db: &C, quotation: &quotations::Model) -> Result<String> {
    if let Some(sent_to) = quotation.sent_to.clone().filter(|to| !to.is_empty()) {
        return Ok(sent_to);
    }
    let organization = organizations::Entity::find_by_id(quotation.organization_id)
        .one(db)
        .await?
        .ok_or_else(not_found)?;
    let client = clients::show(db, organization.pid).await?;
    if client.email.is_empty() {
        return Err(unavailable());
    }
    Ok(client.email)
}

#[derive(FromQueryResult)]
struct Count {
    count: i64,
}

async fn codes_since(
    txn: &DatabaseTransaction,
    quotation: &quotations::Model,
    since: Duration,
) -> Result<u64> {
    let row = Count::find_by_statement(Statement::from_sql_and_values(
        txn.get_database_backend(),
        "SELECT count(*) AS count FROM quotation_codes \
         WHERE quotation_id = $1 AND created_at > now() - $2::interval",
        [
            quotation.id.into(),
            format!("{} seconds", since.num_seconds()).into(),
        ],
    ))
    .one(txn)
    .await?;
    Ok(row.map_or(0, |row| row.count.unsigned_abs()))
}

async fn codes_from(txn: &DatabaseTransaction, from: &str) -> Result<u64> {
    let row = Count::find_by_statement(Statement::from_sql_and_values(
        txn.get_database_backend(),
        "SELECT count(*) AS count FROM quotation_codes \
         WHERE requested_from = $1 AND created_at > now() - interval '1 hour'",
        [from.into()],
    ))
    .one(txn)
    .await?;
    Ok(row.map_or(0, |row| row.count.unsigned_abs()))
}

/// A new code asked for by one browser.
pub struct AskedCode {
    /// The masked address the code goes to.
    pub email: String,
    /// Handed to the asking browser only; tries count against this code only with it.
    pub ticket: String,
    /// The job that makes and mails the code.
    pub job: Uuid,
}

/// Asks for a code, tied to a ticket that only the asking browser gets.
///
/// Whoever else holds the link can neither try that code nor end it. A new code ends only the
/// codes this address asked for before; codes other askers hold stay live.
///
/// `from` is the asker's address, already reduced to the counted bucket.
///
/// # Errors
///
/// `link_unavailable`, `expired`, `already_accepted`, or `too_many_attempts` within a minute
/// of the last code, after five codes in a day, or after three codes in an hour from `from`.
pub async fn ask_code(
    txn: &DatabaseTransaction,
    token: &str,
    from: Option<&str>,
) -> Result<AskedCode> {
    let quotation = locked(txn, token).await?;
    if quotation.accepted_at.is_some() {
        return Err(conflict("already_accepted"));
    }
    let today = billing_settings::Model::today(txn).await?;
    if expired(&quotation, today) {
        return Err(conflict("expired"));
    }
    if let Some(from) = from {
        if codes_from(txn, from).await? >= CODES_AN_HOUR_PER_ADDRESS {
            return Err(too_many());
        }
    }
    if codes_since(txn, &quotation, Duration::minutes(1)).await? > 0
        || codes_since(txn, &quotation, Duration::days(1)).await? >= CODES_A_DAY
    {
        return Err(too_many());
    }
    let email = code_address(txn, &quotation).await?;
    // A new code ends the ones this address asked for before, never another asker's.
    end_codes_from(txn, quotation.id, from).await?;
    let mut bytes = [0_u8; 32];
    rand::rng().fill_bytes(&mut bytes);
    let ticket = URL_SAFE_NO_PAD.encode(bytes);
    let code = quotation_codes::ActiveModel {
        pid: Set(Uuid::new_v4()),
        quotation_id: Set(quotation.id),
        email: Set(email.clone()),
        requested_from: Set(from.map(str::to_owned)),
        ticket_hash: Set(Some(token_hash(&ticket))),
        ..Default::default()
    }
    .insert(txn)
    .await?;
    let job = jobs::enqueue(txn, NewJob::quotation_code(code.pid)).await?;
    Ok(AskedCode {
        email: masked(&email),
        ticket,
        job,
    })
}

fn sealed_hash(key_id: &str, hash: &[u8]) -> String {
    format!("{key_id}:{}", URL_SAFE_NO_PAD.encode(hash))
}

/// Makes the code, keeps its keyed hash and mails it. A code row that is no longer the
/// waiting one (ended by a newer code, or already made) is left alone.
///
/// # Errors
///
/// On a database error, or when the mail cannot be sent, so the job runs again.
pub async fn deliver_code(ctx: &AppContext, pid: Uuid) -> Result<()> {
    let Some(row) = quotation_codes::Entity::find()
        .filter(quotation_codes::Column::Pid.eq(pid))
        .one(&ctx.db)
        .await?
    else {
        return Ok(());
    };
    if row.code_hash.is_some() || row.expires_at.is_some() || row.used_at.is_some() {
        return Ok(());
    }
    let quotation = quotations::Entity::find_by_id(row.quotation_id)
        .one(&ctx.db)
        .await?
        .ok_or_else(not_found)?;
    let today = billing_settings::Model::today(&ctx.db).await?;
    let still_open = quotation.token_hash.is_some()
        && quotation.withdrawn_at.is_none()
        && quotation.accepted_at.is_none()
        && !expired(&quotation, today);
    if !still_open {
        end_code(&ctx.db, row.id).await?;
        return Ok(());
    }
    let version = current_version(&ctx.db, &quotation).await?;
    let code = format!("{:06}", rand::rng().random_range(0..1_000_000_u32));
    let (key_id, hash) = staff_access::keys(ctx)?.hash(code.as_bytes());
    let made = quotation_codes::Entity::update_many()
        .col_expr(
            quotation_codes::Column::CodeHash,
            Expr::value(sealed_hash(&key_id, &hash)),
        )
        .col_expr(
            quotation_codes::Column::ExpiresAt,
            Expr::value(Utc::now() + Duration::minutes(CODE_MINUTES)),
        )
        .filter(quotation_codes::Column::Id.eq(row.id))
        .filter(quotation_codes::Column::CodeHash.is_null())
        .filter(quotation_codes::Column::ExpiresAt.is_null())
        .exec(&ctx.db)
        .await?;
    if made.rows_affected == 0 {
        return Ok(());
    }
    let labels = language(&version.language).labels();
    let number = quotation.number.map(display_number).unwrap_or_default();
    let text = fill(&labels.mail_code, &[("number", &number), ("code", &code)]);
    let mail = Outgoing {
        to: row.email.clone(),
        cc: Vec::new(),
        subject: fill(&labels.mail_code_subject, &[("number", &number)]),
        html: format!(
            "<html><body dir=\"{}\"><p>{}</p></body></html>",
            direction(&version.language),
            escape(&text)
        ),
        text,
        attachment: None,
    };
    match email::send_outgoing(ctx, Purpose::Sales, &mail).await {
        Ok(true) => Ok(()),
        Ok(false) => {
            tracing::warn!(code = %row.pid, "no sender is on for sales mail; the code was not sent");
            end_code(&ctx.db, row.id).await
        }
        Err(err) => {
            // Unmake the code so the job's retry makes and mails a new one.
            quotation_codes::Entity::update_many()
                .col_expr(
                    quotation_codes::Column::CodeHash,
                    Expr::value(Option::<String>::None),
                )
                .col_expr(
                    quotation_codes::Column::ExpiresAt,
                    Expr::value(Option::<chrono::DateTime<Utc>>::None),
                )
                .filter(quotation_codes::Column::Id.eq(row.id))
                .filter(quotation_codes::Column::CodeHash.eq(sealed_hash(&key_id, &hash)))
                .filter(quotation_codes::Column::UsedAt.is_null())
                // A code ended meanwhile (new address, version or link) stays ended.
                .filter(quotation_codes::Column::ExpiresAt.gt(Utc::now()))
                .exec(&ctx.db)
                .await?;
            Err(err)
        }
    }
}

async fn end_code<C: ConnectionTrait>(db: &C, id: i64) -> Result<()> {
    quotation_codes::Entity::update_many()
        .col_expr(
            quotation_codes::Column::ExpiresAt,
            Expr::current_timestamp(),
        )
        .filter(quotation_codes::Column::Id.eq(id))
        .filter(quotation_codes::Column::UsedAt.is_null())
        .exec(db)
        .await?;
    Ok(())
}

/// Ends the unused codes one address asked for (every unused code when the address is not
/// known).
async fn end_codes_from(
    txn: &DatabaseTransaction,
    quotation_id: i64,
    from: Option<&str>,
) -> Result<()> {
    let Some(from) = from else {
        return end_codes(txn, quotation_id).await;
    };
    quotation_codes::Entity::update_many()
        .col_expr(
            quotation_codes::Column::ExpiresAt,
            Expr::current_timestamp(),
        )
        .filter(quotation_codes::Column::QuotationId.eq(quotation_id))
        .filter(quotation_codes::Column::RequestedFrom.eq(from))
        .filter(quotation_codes::Column::UsedAt.is_null())
        .exec(txn)
        .await?;
    Ok(())
}

/// Ends every unused code of a quotation: called when its link, address, version or state
/// changes, so a code mailed before cannot accept what came after.
///
/// # Errors
///
/// On a database error.
pub async fn end_codes(txn: &DatabaseTransaction, quotation_id: i64) -> Result<()> {
    quotation_codes::Entity::update_many()
        .col_expr(
            quotation_codes::Column::ExpiresAt,
            Expr::current_timestamp(),
        )
        .filter(quotation_codes::Column::QuotationId.eq(quotation_id))
        .filter(quotation_codes::Column::UsedAt.is_null())
        .exec(txn)
        .await?;
    Ok(())
}

fn language(code: &str) -> Language {
    match code {
        "hi" => Language::Hi,
        "ar" => Language::Ar,
        _ => Language::En,
    }
}

fn direction(code: &str) -> &'static str {
    if language(code).rtl() {
        "rtl"
    } else {
        "ltr"
    }
}

fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[derive(FromQueryResult)]
struct Tried {
    id: i64,
    code_hash: String,
}

/// A label with its `{name}` places filled in.
fn fill(label: &str, values: &[(&str, &str)]) -> String {
    values.iter().fold(label.to_owned(), |text, (name, value)| {
        text.replace(&["{", name, "}"].concat(), value)
    })
}

/// Takes one of the code's tries, in its own transaction so a wrong guess counts even
/// though the acceptance is not written. Answers the code row when the code matches.
async fn try_code(
    ctx: &AppContext,
    quotation: &quotations::Model,
    code: &str,
    ticket: &str,
) -> Result<quotation_codes::Model> {
    let code = code.trim();
    if code.len() != 6 || !code.bytes().all(|byte| byte.is_ascii_digit()) || ticket.is_empty() {
        return Err(invalid("invalid_code"));
    }
    let ticket = token_hash(ticket);
    // The live code this browser asked for, only; the attempt is counted before the code is
    // compared, so another holder of the link cannot use up the client's tries.
    let tried = Tried::find_by_statement(Statement::from_sql_and_values(
        ctx.db.get_database_backend(),
        "UPDATE quotation_codes SET attempts = attempts + 1 \
         WHERE id = (SELECT id FROM quotation_codes WHERE quotation_id = $1 \
             AND ticket_hash = $3 \
             AND used_at IS NULL AND code_hash IS NOT NULL AND expires_at > now() \
             ORDER BY created_at DESC, id DESC LIMIT 1) \
         AND attempts < $2 RETURNING id, code_hash",
        [
            quotation.id.into(),
            CODE_TRIES.into(),
            ticket.clone().into(),
        ],
    ))
    .one(&ctx.db)
    .await?;
    let Some(tried) = tried else {
        let live = quotation_codes::Entity::find()
            .filter(quotation_codes::Column::QuotationId.eq(quotation.id))
            .filter(quotation_codes::Column::TicketHash.eq(ticket))
            .filter(quotation_codes::Column::UsedAt.is_null())
            .filter(quotation_codes::Column::CodeHash.is_not_null())
            .filter(quotation_codes::Column::ExpiresAt.gt(Utc::now()))
            .one(&ctx.db)
            .await?;
        return Err(if live.is_some() {
            too_many()
        } else {
            invalid("invalid_code")
        });
    };
    let matches = staff_access::keys(ctx)?
        .hashes(code.as_bytes())
        .iter()
        .any(|(key_id, hash)| sealed_hash(key_id, hash) == tried.code_hash);
    if !matches {
        return Err(invalid("invalid_code"));
    }
    quotation_codes::Entity::find_by_id(tried.id)
        .one(&ctx.db)
        .await?
        .ok_or_else(|| invalid("invalid_code"))
}

/// What the client sends to accept.
pub struct AcceptInput<'a> {
    pub token: &'a str,
    pub version: i32,
    pub code: &'a str,
    /// The ticket `/code` handed this browser.
    pub ticket: &'a str,
    pub name: &'a str,
    pub designation: &'a str,
    pub agreed: bool,
    pub ip: Option<&'a str>,
}

/// The client accepts the version on screen. Creates the project like a staff acceptance and
/// queues the confirmation to the client and the company.
///
/// # Errors
///
/// `link_unavailable`, `expired`, `already_accepted`, `version_changed`, `invalid_name`,
/// `invalid_request` without the agreement, `invalid_code`, `too_many_attempts`, and
/// billing's errors, in which case nothing but the counted try is written.
pub async fn accept(ctx: &AppContext, input: AcceptInput<'_>) -> Result<Uuid> {
    crate::billing::notices::sending(ctx, async {
        let name = clean_name(input.name)
            .filter(|name| plain(name))
            .ok_or_else(|| invalid("invalid_name"))?;
        let designation = input.designation.trim();
        if designation.chars().count() > DESIGNATION_LIMIT
            || designation.contains(['<', '>'])
            || !plain(designation)
        {
            return Err(invalid("invalid_request"));
        }
        if !input.agreed {
            return Err(invalid("invalid_request"));
        }
        let quotation = find(&ctx.db, input.token).await?;
        check_open(&ctx.db, &quotation, input.version).await?;
        let code = try_code(ctx, &quotation, input.code, input.ticket).await?;

        let txn = ctx.db.begin().await?;
        let quotation = locked(&txn, input.token).await?;
        check_open(&txn, &quotation, input.version).await?;
        if client_suspended(&txn, &quotation).await? {
            return Err(unavailable());
        }
        let used = quotation_codes::Entity::update_many()
            .col_expr(quotation_codes::Column::UsedAt, Expr::current_timestamp())
            .filter(quotation_codes::Column::Id.eq(code.id))
            .filter(quotation_codes::Column::UsedAt.is_null())
            .filter(quotation_codes::Column::ExpiresAt.gt(Utc::now()))
            .exec(&txn)
            .await?;
        if used.rows_affected == 0 {
            return Err(invalid("invalid_code"));
        }
        let version = current_version(&txn, &quotation).await?;
        let on = billing_settings::Model::today(&txn).await?;
        let pid = quotation.pid;
        let project = acceptance::by_client(
            &txn,
            quotation,
            &version.title,
            ClientAcceptance {
                on,
                name: &name,
                designation: Some(designation).filter(|value| !value.is_empty()),
                ip: input.ip,
            },
        )
        .await?;
        let mut confirmations = Vec::new();
        for to in ["client", "company"] {
            confirmations.push(
                jobs::enqueue(
                    &txn,
                    NewJob::new(Kind::MailQuotationAccepted)
                        .with_args(json!({ "quotation": pid, "to": to }))
                        .unique(format!("quotation-accepted:{pid}:{to}")),
                )
                .await?,
            );
        }
        txn.commit().await?;
        for job in confirmations {
            jobs::dispatch_or_log(ctx, job).await;
        }
        Ok(project)
    })
    .await
}

/// A suspended client's link opens but accepts nothing, so no project starts for it.
async fn client_suspended<C: ConnectionTrait>(
    db: &C,
    quotation: &quotations::Model,
) -> Result<bool> {
    Ok(organizations::Entity::find_by_id(quotation.organization_id)
        .one(db)
        .await?
        .is_some_and(|organization| organization.is_suspended()))
}

/// No control characters or direction overrides, which could make a signer's name read as
/// something else in mail and logs.
fn plain(value: &str) -> bool {
    !value.chars().any(|c| {
        c.is_control()
            || matches!(
                c,
                '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{200e}' | '\u{200f}' | '\u{061c}'
            )
    })
}

async fn check_open<C: ConnectionTrait>(
    db: &C,
    quotation: &quotations::Model,
    version: i32,
) -> Result<()> {
    if quotation.accepted_at.is_some() {
        return Err(conflict("already_accepted"));
    }
    let today = billing_settings::Model::today(db).await?;
    if expired(quotation, today) {
        return Err(conflict("expired"));
    }
    if quotation.current_version != Some(version) {
        return Err(conflict("version_changed"));
    }
    Ok(())
}

/// Mails the confirmation of a client's acceptance to the client or to the company.
///
/// One job each, so a retry repeats only its own mail. Does nothing for a quotation not
/// accepted by its link, or for the company when it has no address of its own.
///
/// # Errors
///
/// On a database error, or when the mail cannot be sent, so the job runs again.
pub async fn deliver_confirmation(ctx: &AppContext, pid: Uuid, to_company: bool) -> Result<()> {
    let Some(quotation) = quotations::Entity::find()
        .filter(quotations::Column::Pid.eq(pid))
        .one(&ctx.db)
        .await?
    else {
        return Ok(());
    };
    if quotation.accepted_via.as_deref() != Some("link") {
        return Ok(());
    }
    let (Some(n), Some(on)) = (quotation.accepted_version, quotation.accepted_on) else {
        return Ok(());
    };
    let version = quotation_versions::Entity::find()
        .filter(quotation_versions::Column::QuotationId.eq(quotation.id))
        .filter(quotation_versions::Column::N.eq(n))
        .one(&ctx.db)
        .await?
        .ok_or_else(not_found)?;
    let labels = language(&version.language).labels();
    let number = quotation.number.map(display_number).unwrap_or_default();
    let name = quotation.accepted_name.clone().unwrap_or_default();
    let text = fill(
        &labels.mail_accepted,
        &[
            ("number", &number),
            ("version", &n.to_string()),
            ("date", &language(&version.language).mail_date(on)),
            ("name", &name),
        ],
    );
    let client = code_address(&ctx.db, &quotation).await?;
    let to = if to_company {
        let company = company::profile(&ctx.db).await?.email;
        if company.is_empty() || company == client {
            return Ok(());
        }
        company
    } else {
        client
    };
    {
        let mail = Outgoing {
            to,
            cc: Vec::new(),
            subject: fill(&labels.mail_accepted_subject, &[("number", &number)]),
            html: format!(
                "<html><body dir=\"{}\"><p>{}</p></body></html>",
                direction(&version.language),
                escape(&text)
            ),
            text: text.clone(),
            attachment: None,
        };
        email::send_outgoing(ctx, Purpose::Sales, &mail).await?;
    }
    Ok(())
}

impl NewJob {
    /// Makes and mails one acceptance code, named by its row.
    #[must_use]
    pub fn quotation_code(code: Uuid) -> Self {
        Self::new(Kind::MailQuotationCode).with_args(json!({ "code": code }))
    }

    #[must_use]
    pub fn with_args(mut self, args: serde_json::Value) -> Self {
        self.args = args;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::{line_amount, masked};

    #[test]
    fn addresses_are_masked() {
        assert_eq!(masked("hello@asha.example"), "h***@asha.example");
    }

    #[test]
    fn line_amounts_round_half_up() {
        assert_eq!(line_amount(150, 33_333), 50_000);
        assert_eq!(line_amount(100, 1), 1);
    }
}
