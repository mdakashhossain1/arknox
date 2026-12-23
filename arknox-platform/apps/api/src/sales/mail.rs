//! Sending a quotation by mail, and its view link (`docs/specs/sales-backend.md`, build
//! order 10 and "Public view and accept").
//!
//! A send writes an `email` activity row in the same transaction as the change and queues a
//! job that names only that row; the job writes the mail when it runs, so no address, text
//! or link waits in the queue. The link token is kept as a hash for lookups and sealed with
//! the staff keyring so staff can copy it again (D7).

use std::fmt::Write;

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use chrono::{Duration, NaiveDate};
use loco_rs::prelude::*;
use rand::RngCore;
use sea_orm::{ActiveValue::Set, DatabaseTransaction, QueryOrder, SqlErr};
use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

use super::quotations::{self as sales_quotations, closed, display_number};
use crate::{
    billing::{conflict, invalid, Actor},
    email::{self, Attachment, Outgoing, Purpose, Route},
    files,
    identity::{normalize_email, token_hash},
    jobs::{self, Kind, NewJob},
    models::{
        audit_logs, billing_settings, files as file_rows, quotation_activity, quotation_versions,
        quotations, staff::is_email,
    },
    pdf::labels::Language,
    rich_text,
    settings::Settings,
    staff_access::{self, not_found},
};

const SUBJECT_LIMIT: usize = 200;
/// The message is rich text from the editor; this is the longest cleaned form kept.
const MESSAGE_LIMIT: usize = 20_000;
const COPY_LIMIT: usize = 5;
/// The furthest a link's expiry may be set.
const LONGEST_LINK_DAYS: i64 = 366;

/// What staff type in the send popup.
pub struct SendInput<'a> {
    pub to: &'a str,
    /// Copy addresses, separated by commas or semicolons.
    pub cc: &'a str,
    pub subject: &'a str,
    /// Rich text from the editor; cleaned before it is kept.
    pub message: &'a str,
    pub attach: bool,
    pub link_expires_on: NaiveDate,
}

/// The part of a send the job needs, kept on the activity row.
#[derive(Debug, Serialize, Deserialize)]
struct Mail {
    cc: Vec<String>,
    subject: String,
    /// Cleaned rich text.
    message: String,
    attach: bool,
}

fn address(value: &str) -> Result<String> {
    let email = normalize_email(value);
    if is_email(&email) {
        Ok(email)
    } else {
        Err(invalid("invalid_email"))
    }
}

fn copies(value: &str) -> Result<Vec<String>> {
    let copies = value
        .split([',', ';'])
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(address)
        .collect::<Result<Vec<_>>>()?;
    if copies.len() > COPY_LIMIT {
        return Err(invalid("invalid_email"));
    }
    Ok(copies)
}

fn subject(value: &str) -> Result<String> {
    let value = value.trim();
    if value.is_empty()
        || value.chars().count() > SUBJECT_LIMIT
        || value.chars().any(char::is_control)
    {
        return Err(invalid("invalid_request"));
    }
    Ok(value.to_owned())
}

fn message(value: &str) -> Result<String> {
    let cleaned = rich_text::clean(value);
    if cleaned.chars().count() > MESSAGE_LIMIT {
        return Err(invalid("invalid_request"));
    }
    Ok(cleaned)
}

/// The plain text part of a mail from cleaned rich text: block ends become line breaks,
/// the remaining tags go and entities are decoded.
fn text_of(html: &str) -> String {
    let mut text = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(start) = rest.find('<') {
        text.push_str(&rest[..start]);
        let Some(end) = rest[start..].find('>') else {
            break;
        };
        let tag = &rest[start + 1..start + end];
        let name = tag
            .trim_start_matches('/')
            .split_whitespace()
            .next()
            .unwrap_or_default();
        match name {
            "br" | "li" if name == "br" || tag.starts_with('/') => text.push('\n'),
            "p" | "h2" | "h3" | "blockquote" | "ul" | "ol" if tag.starts_with('/') => {
                text.push_str("\n\n");
            }
            "li" => text.push_str("- "),
            _ => {}
        }
        rest = &rest[start + end + 1..];
    }
    text.push_str(rest);
    decode_entities(&text).trim().to_owned()
}

fn seal_context(quotation: Uuid) -> String {
    format!("quotation_token:{quotation}")
}

/// A new link token: 32 random bytes. Returns the token, its hash and its sealed form.
fn new_token(ctx: &AppContext, quotation: Uuid) -> Result<(String, String, String)> {
    let mut bytes = [0_u8; 32];
    rand::rng().fill_bytes(&mut bytes);
    let token = URL_SAFE_NO_PAD.encode(bytes);
    let sealed = staff_access::keys(ctx)?.encrypt(token.as_bytes(), &seal_context(quotation));
    Ok((token_hash(&token), URL_SAFE_NO_PAD.encode(sealed), token))
}

/// The token of the quotation's link, unsealed, or `None` without a link or when no key can
/// open it any more (after a key was dropped, staff make a new link).
///
/// # Errors
///
/// When the keyring is not set up.
pub fn token(ctx: &AppContext, quotation: &quotations::Model) -> Result<Option<String>> {
    let Some(sealed) = quotation.token_sealed.as_deref() else {
        return Ok(None);
    };
    let Ok(sealed) = URL_SAFE_NO_PAD.decode(sealed) else {
        return Ok(None);
    };
    Ok(staff_access::keys(ctx)?
        .decrypt(&sealed, &seal_context(quotation.pid))
        .and_then(|plain| String::from_utf8(plain).ok()))
}

/// The page a client opens: the token after `#`, so it never reaches a server log.
///
/// # Errors
///
/// When the settings or the keyring cannot be read.
pub fn link_url(ctx: &AppContext, quotation: &quotations::Model) -> Result<Option<String>> {
    let Some(token) = token(ctx, quotation)? else {
        return Ok(None);
    };
    let panel = Settings::load(&ctx.config)?.panel_url;
    Ok(Some(format!("{panel}/q#{token}")))
}

async fn activity_row(
    txn: &DatabaseTransaction,
    quotation: &quotations::Model,
    kind: &str,
    by_name: &str,
) -> Result<quotation_activity::Model> {
    Ok(quotation_activity::ActiveModel {
        pid: Set(Uuid::new_v4()),
        quotation_id: Set(quotation.id),
        kind: Set(kind.to_owned()),
        by_name: Set(by_name.to_owned()),
        ..Default::default()
    }
    .insert(txn)
    .await?)
}

async fn audit(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    action: &str,
    quotation: &quotations::Model,
    reason: Option<String>,
) -> Result<()> {
    let mut event = actor.event(action, Some(quotation.organization_id));
    event.target = Some(format!(
        "{} v{}",
        quotation.number.map(display_number).unwrap_or_default(),
        quotation.current_version.unwrap_or_default()
    ));
    event.reason = reason;
    audit_logs::Model::record_staff(txn, event).await?;
    Ok(())
}

/// Gives the quotation a link when it has none, or none that can still be opened for copying,
/// expiring on `expires_on`. A replaced link opens nothing any more, nor do its codes.
async fn ensure_link(
    ctx: &AppContext,
    txn: &DatabaseTransaction,
    quotation: quotations::Model,
    expires_on: NaiveDate,
    by_name: &str,
) -> Result<quotations::Model> {
    let fresh = token(ctx, &quotation)?.is_none();
    if fresh && quotation.token_hash.is_some() {
        super::link::end_codes(txn, quotation.id).await?;
    }
    let mut row = quotation.clone().into_active_model();
    if fresh {
        let (hash, sealed, _) = new_token(ctx, quotation.pid)?;
        row.token_hash = Set(Some(hash));
        row.token_sealed = Set(Some(sealed));
    }
    row.link_expires_on = Set(Some(expires_on));
    let quotation = row.update(txn).await?;
    if fresh {
        activity_row(txn, &quotation, "link", by_name).await?;
    }
    Ok(quotation)
}

fn usable(quotation: &quotations::Model) -> Result<()> {
    if closed(quotation) {
        return Err(conflict("locked"));
    }
    Ok(())
}

async fn expiry_in_range(txn: &DatabaseTransaction, day: NaiveDate) -> Result<()> {
    let today = billing_settings::Model::today(txn).await?;
    if day < today || day > today + Duration::days(LONGEST_LINK_DAYS) {
        return Err(invalid("invalid_request"));
    }
    Ok(())
}

/// Sends the latest version, issuing the draft first. Returns the job to dispatch after
/// commit, or `None` when this `Idempotency-Key` already sent it.
///
/// # Errors
///
/// `invalid_email`, `invalid_request` for a subject, message or link expiry out of range,
/// `no_sender` when no sender is on for sales mail, `locked` for an accepted or withdrawn
/// quotation, `idempotency_mismatch` for a key used on another quotation, and the issue's
/// errors.
pub async fn send(
    ctx: &AppContext,
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    quotation: quotations::Model,
    input: SendInput<'_>,
    key: Uuid,
) -> Result<Option<Uuid>> {
    let by = actor.staff.ok_or_else(not_found)?;
    if let Some(earlier) = quotation_activity::Entity::find()
        .filter(quotation_activity::Column::RequestKey.eq(key))
        .one(txn)
        .await?
    {
        return if earlier.quotation_id == quotation.id {
            Ok(None)
        } else {
            Err(conflict("idempotency_mismatch"))
        };
    }
    usable(&quotation)?;
    let to = address(input.to)?;
    let mail = Mail {
        cc: copies(input.cc)?,
        subject: subject(input.subject)?,
        message: message(input.message)?,
        attach: input.attach,
    };
    expiry_in_range(txn, input.link_expires_on).await?;
    let route = email::MailState::load(txn).await?.route(Purpose::Sales);
    if matches!(email::outgoing_route(&ctx.environment, route), Route::Off) {
        return Err(conflict("no_sender"));
    }
    let quotation = if sales_quotations::draft_of(txn, &quotation).await?.is_some() {
        let pid = quotation.pid;
        sales_quotations::issue(ctx, txn, actor, quotation).await?;
        sales_quotations::locked(txn, pid).await?
    } else {
        quotation
    };
    let version = quotation
        .current_version
        .ok_or_else(|| conflict("locked"))?;
    let quotation = ensure_link(ctx, txn, quotation, input.link_expires_on, &by.name).await?;
    // A code mailed before went to the old address or covered an older version.
    super::link::end_codes(txn, quotation.id).await?;
    let mut row = quotation.clone().into_active_model();
    row.sent_to = Set(Some(to.clone()));
    let quotation = row.update(txn).await?;
    let sent = quotation_activity::ActiveModel {
        pid: Set(Uuid::new_v4()),
        quotation_id: Set(quotation.id),
        kind: Set("email".to_owned()),
        email: Set(Some(to)),
        mail_state: Set(Some("queued".to_owned())),
        by_name: Set(by.name.clone()),
        request_key: Set(Some(key)),
        mail: Set(Some(
            serde_json::to_value(&mail).map_err(|err| Error::Message(err.to_string()))?,
        )),
        version: Set(Some(version)),
        ..Default::default()
    }
    .insert(txn)
    .await
    .map_err(|err| match err.sql_err() {
        // The same key, sent at once for another quotation under that quotation's lock.
        Some(SqlErr::UniqueConstraintViolation(_)) => conflict("idempotency_mismatch"),
        _ => err.into(),
    })?;
    audit(txn, actor, "quotation_sent", &quotation, None).await?;
    Ok(Some(
        jobs::enqueue(txn, NewJob::quotation_mail(sent.pid)).await?,
    ))
}

/// Queues a failed mail again, as it was written. Its address becomes the one acceptance
/// codes go to. Returns the job to dispatch after commit.
///
/// # Errors
///
/// `not_found` for another quotation's or an unknown row, `locked` when the mail did not
/// fail, it carries an older version, or the quotation is accepted or withdrawn.
pub async fn resend(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    quotation: &quotations::Model,
    activity: Uuid,
) -> Result<Uuid> {
    usable(quotation)?;
    let row = quotation_activity::Entity::find()
        .filter(quotation_activity::Column::Pid.eq(activity))
        .filter(quotation_activity::Column::QuotationId.eq(quotation.id))
        .filter(quotation_activity::Column::Kind.eq("email"))
        .one(txn)
        .await?
        .ok_or_else(not_found)?;
    if row.mail_state.as_deref() != Some("failed") || row.version != quotation.current_version {
        return Err(conflict("locked"));
    }
    if row.email.is_some() && row.email != quotation.sent_to {
        // A code mailed to the other address cannot accept this one.
        super::link::end_codes(txn, quotation.id).await?;
        let mut sent = quotation.clone().into_active_model();
        sent.sent_to = Set(row.email.clone());
        sent.update(txn).await?;
    }
    let pid = row.pid;
    let mut row = row.into_active_model();
    row.mail_state = Set(Some("queued".to_owned()));
    row.update(txn).await?;
    audit(txn, actor, "quotation_sent", quotation, None).await?;
    jobs::enqueue_replacing(txn, NewJob::quotation_mail(pid)).await
}

/// Makes the link when there is none, expiring with the latest version. An existing link
/// stays as it is, so it can be copied again; one no key can open any more is replaced.
///
/// # Errors
///
/// `locked` without an issued version, or when accepted or withdrawn.
pub async fn create_link(
    ctx: &AppContext,
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    quotation: quotations::Model,
) -> Result<()> {
    let by = actor.staff.ok_or_else(not_found)?;
    usable(&quotation)?;
    if token(ctx, &quotation)?.is_some() {
        return Ok(());
    }
    let n = quotation
        .current_version
        .ok_or_else(|| conflict("locked"))?;
    let version = quotation_versions::Entity::find()
        .filter(quotation_versions::Column::QuotationId.eq(quotation.id))
        .filter(quotation_versions::Column::N.eq(n))
        .one(txn)
        .await?
        .ok_or_else(|| conflict("locked"))?;
    let today = billing_settings::Model::today(txn).await?;
    let quotation = ensure_link(
        ctx,
        txn,
        quotation,
        version.valid_until.max(today),
        &by.name,
    )
    .await?;
    audit(
        txn,
        actor,
        "quotation_link_changed",
        &quotation,
        Some("created".to_owned()),
    )
    .await
}

/// Ends the link: it opens nothing any more. A later link is a new one.
///
/// # Errors
///
/// `locked` when there is no link.
pub async fn revoke_link(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    quotation: quotations::Model,
) -> Result<()> {
    let by = actor.staff.ok_or_else(not_found)?;
    if quotation.token_hash.is_none() {
        return Err(conflict("locked"));
    }
    super::link::end_codes(txn, quotation.id).await?;
    let mut row = quotation.into_active_model();
    row.token_hash = Set(None);
    row.token_sealed = Set(None);
    row.link_expires_on = Set(None);
    let quotation = row.update(txn).await?;
    activity_row(txn, &quotation, "link_revoked", &by.name).await?;
    audit(
        txn,
        actor,
        "quotation_link_changed",
        &quotation,
        Some("revoked".to_owned()),
    )
    .await
}

/// Decodes the entities cleaned rich text can hold: the named few and numeric ones.
fn decode_entities(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('&') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        let decoded = after.find(';').filter(|end| *end <= 10).and_then(|end| {
            let name = &after[..end];
            let character = match name {
                "lt" => Some('<'),
                "gt" => Some('>'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                "nbsp" => Some(' '),
                "amp" => Some('&'),
                _ => name
                    .strip_prefix("#x")
                    .or_else(|| name.strip_prefix("#X"))
                    .map_or_else(
                        || name.strip_prefix('#').and_then(|n| n.parse().ok()),
                        |hex| u32::from_str_radix(hex, 16).ok(),
                    )
                    .and_then(char::from_u32),
            };
            character.map(|c| (c, end))
        });
        if let Some((character, end)) = decoded {
            out.push(character);
            rest = &after[end + 1..];
        } else {
            out.push('&');
            rest = after;
        }
    }
    out.push_str(rest);
    out
}

fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn language(code: &str) -> Language {
    match code {
        "hi" => Language::Hi,
        "ar" => Language::Ar,
        _ => Language::En,
    }
}

/// Writes and sends the mail of an `email` activity row, then marks it `sent` or `failed`.
///
/// Does nothing when the row is not waiting, so a job that runs again sends no copy (unless
/// the mark itself fails after the server took the mail: then the retry sends it again).
///
/// # Errors
///
/// On a database or storage error, so the job runs again; a refused mail, a quotation
/// withdrawn or accepted meanwhile and no sender mark the row `failed` instead.
pub async fn deliver(ctx: &AppContext, activity: Uuid) -> Result<()> {
    let Some(row) = quotation_activity::Entity::find()
        .filter(quotation_activity::Column::Pid.eq(activity))
        .filter(quotation_activity::Column::Kind.eq("email"))
        .one(&ctx.db)
        .await?
    else {
        return Ok(());
    };
    if row.mail_state.as_deref() != Some("queued") {
        return Ok(());
    }
    let state = match prepare(ctx, &row).await? {
        None => "failed",
        Some(outgoing) => match email::send_outgoing(ctx, Purpose::Sales, &outgoing).await {
            Ok(true) => "sent",
            Ok(false) => "failed",
            Err(err) => {
                tracing::warn!(activity = %row.pid, error = %err, "quotation mail was not sent");
                "failed"
            }
        },
    };
    quotation_activity::Entity::update_many()
        .col_expr(
            quotation_activity::Column::MailState,
            sea_orm::sea_query::Expr::value(state),
        )
        .filter(quotation_activity::Column::Id.eq(row.id))
        .filter(quotation_activity::Column::MailState.eq("queued"))
        .exec(&ctx.db)
        .await?;
    Ok(())
}

/// The mail to send, or `None` when the quotation was withdrawn or accepted meanwhile.
async fn prepare(ctx: &AppContext, row: &quotation_activity::Model) -> Result<Option<Outgoing>> {
    let quotation = quotations::Entity::find_by_id(row.quotation_id)
        .one(&ctx.db)
        .await?
        .ok_or_else(not_found)?;
    if closed(&quotation) {
        return Ok(None);
    }
    // serde's message can quote the stored address or body: it goes to the log only.
    let mail: Mail = serde_json::from_value(row.mail.clone().unwrap_or_default()).map_err(|err| {
        tracing::warn!(activity = %row.pid, error = %err, "stored quotation mail cannot be read");
        Error::Message("mail_payload_invalid".to_owned())
    })?;
    let n = row.version.ok_or_else(not_found)?;
    let version = quotation_versions::Entity::find()
        .filter(quotation_versions::Column::QuotationId.eq(quotation.id))
        .filter(quotation_versions::Column::N.eq(n))
        .order_by_asc(quotation_versions::Column::Id)
        .one(&ctx.db)
        .await?
        .ok_or_else(not_found)?;
    let labels = language(&version.language).labels();
    let link = link_url(ctx, &quotation)?;
    let attachment = match (mail.attach, version.pdf_file_id) {
        (true, Some(id)) => {
            let file = file_rows::Entity::find_by_id(id)
                .one(&ctx.db)
                .await?
                .ok_or_else(not_found)?;
            Some(Attachment {
                name: file.name.clone(),
                content_type: "application/pdf",
                bytes: files::bytes(ctx, &file).await?,
            })
        }
        _ => None,
    };
    let mut text = text_of(&mail.message);
    // The message was cleaned when it was kept: only the editor's own markup is left.
    let mut html = format!("<div dir=\"auto\">{}</div>", mail.message);
    if let Some(link) = &link {
        let _ = write!(text, "\n\n{}: {link}", labels.mail_view);
        let _ = write!(
            html,
            "<p><a href=\"{}\">{}</a></p>",
            escape(link),
            escape(&labels.mail_view)
        );
    }
    if attachment.is_some() {
        let _ = write!(text, "\n\n{}", labels.mail_attached);
        let _ = write!(html, "<p>{}</p>", escape(&labels.mail_attached));
    }
    let dir = if language(&version.language).rtl() {
        "rtl"
    } else {
        "ltr"
    };
    let outgoing = Outgoing {
        to: row.email.clone().ok_or_else(not_found)?,
        cc: mail.cc,
        subject: mail.subject,
        text,
        html: format!("<html><body dir=\"{dir}\">{html}</body></html>"),
        attachment,
    };
    Ok(Some(outgoing))
}

impl NewJob {
    /// The mail of one `email` activity row of a quotation.
    #[must_use]
    pub fn quotation_mail(activity: Uuid) -> Self {
        Self {
            args: json!({ "activity": activity }),
            ..Self::new(Kind::MailQuotation)
        }
    }
}

/// Whether the link opens today: it exists, the quotation is open and it has not expired.
#[must_use]
pub fn link_open(quotation: &quotations::Model, today: NaiveDate) -> bool {
    quotation.token_hash.is_some()
        && !closed(quotation)
        && quotation.link_expires_on.is_none_or(|day| day >= today)
}

#[cfg(test)]
mod tests {
    use super::text_of;

    #[test]
    fn the_text_part_keeps_the_words_and_breaks() {
        let html =
            "<p>Hello &amp; welcome,</p><ul><li>One</li><li>Two &lt;3</li></ul><p>A<br>B</p>";
        assert_eq!(
            text_of(html),
            "Hello & welcome,\n\n- One\n- Two <3\n\n\nA\nB"
        );
    }
}
