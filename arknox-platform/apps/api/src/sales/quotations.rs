//! Quotations: drafts, versions, numbering and issuing. Acceptance is in `acceptance`; mail
//! and the view link come in later steps (`docs/specs/sales-backend.md`, build order 10, 11).
//!
//! Status is worked out, never stored: accepted, else withdrawn, else draft (nothing issued),
//! else expired, else viewed or sent.

use chrono::{NaiveDate, Utc};
use loco_rs::mailer::DEFAULT_FROM_SENDER;
use loco_rs::prelude::*;
use sea_orm::{
    sea_query::Expr, ActiveValue::Set, DatabaseTransaction, FromQueryResult, QueryOrder, Statement,
    Value,
};
use serde_json::json;
use uuid::Uuid;

use super::{
    content::{self, Checked, Content, TaxKind, Totals},
    render::{self, Source, TAX_IS_SAMPLE},
};
use crate::{
    billing::{conflict, invalid, projects, Actor},
    clients, company,
    controllers::contains_pattern,
    dtos::sales::{
        OpenedResponse, QuotationActivityResponse, QuotationCounts, QuotationPage,
        QuotationResponse, QuotationSummaryResponse, QuoteAcceptanceResponse, QuoteProjectResponse,
        QuoteTotalsResponse, QuoteVersionResponse, SalesDefaultsResponse, SellerResponse,
        SenderResponse, TaxLineResponse, ViewLinkResponse,
    },
    email::{outgoing_route, MailState, Purpose, Route},
    files::{self, Kind},
    models::{
        audit_logs, billing_settings, files as file_rows, leads, organizations, quotation_activity,
        quotation_versions, quotations, staff,
    },
    pdf::labels::Language,
    staff_access::not_found,
};

pub const VIEWS: [&str; 4] = ["draft", "sent", "accepted", "closed"];

/// `Q-0012`, from the number, never the row id.
#[must_use]
pub fn display_number(number: i32) -> String {
    format!("Q-{number:04}")
}

fn pdf_url(quotation: Uuid, version: i32) -> String {
    format!("/api/v1/admin/quotations/{quotation}/versions/{version}/pdf")
}

fn person(actor: Actor<'_>) -> Result<&staff::Model> {
    actor.staff.ok_or_else(not_found)
}

async fn organization<C: ConnectionTrait>(db: &C, pid: Uuid) -> Result<organizations::Model> {
    organizations::Model::find_by_pid(db, pid)
        .await?
        .ok_or_else(|| invalid("invalid_request"))
}

/// The tax rate and kind a version uses now: billing's rate, and the kind from where the
/// company and the client are.
async fn tax_for<C: ConnectionTrait>(db: &C, client: Uuid) -> Result<(i32, TaxKind)> {
    let rate = billing_settings::Model::get(db).await?.tax_rate_bp;
    let company = company::profile(db).await?;
    let client = clients::show(db, client).await?;
    let kind = TaxKind::between(
        (company.country.as_str(), company.region.as_str()),
        (client.country.as_str(), client.state.as_str()),
    );
    Ok((rate, kind))
}

fn stored(checked: &Checked) -> Result<serde_json::Value> {
    serde_json::to_value(&checked.content).map_err(|err| Error::Message(err.to_string()))
}

pub(super) fn content_of(version: &quotation_versions::Model) -> Result<Content> {
    serde_json::from_value(version.content.clone()).map_err(|err| Error::Message(err.to_string()))
}

fn apply(row: &mut quotation_versions::ActiveModel, checked: &Checked, rate: i32, totals: &Totals) {
    row.title = Set(checked.title.clone());
    row.currency = Set(checked.currency.clone());
    row.valid_until = Set(checked.valid_until);
    row.language = Set(checked.language.clone());
    row.tax_rate_bp = Set(rate);
    row.tax_kind = Set(totals.kind.as_str().to_owned());
    row.subtotal = Set(totals.subtotal);
    row.discount = Set(totals.discount);
    row.tax = Set(totals.tax);
    row.total = Set(totals.total);
}

/// Links the lead, giving it the client when it has none.
async fn link_lead(
    txn: &DatabaseTransaction,
    lead_pid: Option<&str>,
    organization_id: i64,
) -> Result<Option<i64>> {
    let Some(pid) = lead_pid.map(str::trim).filter(|pid| !pid.is_empty()) else {
        return Ok(None);
    };
    let pid = Uuid::parse_str(pid).map_err(|_| invalid("invalid_request"))?;
    let lead = leads::Entity::find()
        .filter(leads::Column::Pid.eq(pid))
        .lock_exclusive()
        .one(txn)
        .await?
        .ok_or_else(|| invalid("invalid_request"))?;
    match lead.organization_id {
        Some(id) if id != organization_id => Err(invalid("invalid_request")),
        Some(_) => Ok(Some(lead.id)),
        None => {
            let id = lead.id;
            let mut row = lead.into_active_model();
            row.organization_id = Set(Some(organization_id));
            row.updated_at = Set(Utc::now().into());
            row.update(txn).await?;
            Ok(Some(id))
        }
    }
}

/// The quotation this key made before, when it was asked for the same thing. Once its first
/// draft is saved again what was asked is gone, and only the client and the lead are compared.
async fn replayed(
    txn: &DatabaseTransaction,
    lead_pid: Option<&str>,
    checked: &Checked,
    key: Uuid,
) -> Result<Option<Uuid>> {
    let Some(quotation) = quotations::Entity::find()
        .filter(quotations::Column::RequestKey.eq(key))
        .one(txn)
        .await?
    else {
        return Ok(None);
    };
    let client = organization(txn, checked.client_pid).await?;
    let lead = link_lead(txn, lead_pid, client.id).await?;
    let first = versions(txn, &quotation).await?.into_iter().next();
    let same = quotation.organization_id == client.id
        && quotation.lead_id == lead
        && first.is_none_or(|first| {
            first.revision != 1
                || (first.title == checked.title
                    && first.currency == checked.currency
                    && first.valid_until == checked.valid_until
                    && first.language == checked.language
                    && stored(checked).is_ok_and(|content| content == first.content))
        });
    if same {
        Ok(Some(quotation.pid))
    } else {
        Err(conflict("idempotency_mismatch"))
    }
}

/// A new quotation with its first draft; a repeated key answers the one it made. Drafts are
/// not audited.
///
/// # Errors
///
/// The document's checks, `invalid_request` for an unknown client or lead, or
/// `idempotency_mismatch` when the key made another quotation.
pub async fn create(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    lead_pid: Option<&str>,
    checked: &Checked,
    key: Uuid,
) -> Result<Uuid> {
    let by = person(actor)?;
    if let Some(pid) = replayed(txn, lead_pid, checked, key).await? {
        return Ok(pid);
    }
    let client = organization(txn, checked.client_pid).await?;
    let (rate, kind) = tax_for(txn, client.pid).await?;
    let totals = content::totals(&checked.content, rate, kind)?;
    let linked = link_lead(txn, lead_pid, client.id).await?;
    let quotation = quotations::ActiveModel {
        pid: Set(Uuid::new_v4()),
        organization_id: Set(client.id),
        lead_id: Set(linked),
        view_count: Set(0),
        request_key: Set(Some(key)),
        ..Default::default()
    }
    .insert(txn)
    .await?;
    let mut row = quotation_versions::ActiveModel {
        quotation_id: Set(quotation.id),
        n: Set(1),
        revision: Set(1),
        content: Set(stored(checked)?),
        by_pid: Set(by.pid),
        by_name: Set(by.name.clone()),
        ..Default::default()
    };
    apply(&mut row, checked, rate, &totals);
    row.insert(txn).await?;
    Ok(quotation.pid)
}

/// The quotation, locked for a change.
///
/// # Errors
///
/// `not_found`.
pub async fn locked(txn: &DatabaseTransaction, pid: Uuid) -> Result<quotations::Model> {
    quotations::Entity::find()
        .filter(quotations::Column::Pid.eq(pid))
        .lock_exclusive()
        .one(txn)
        .await?
        .ok_or_else(not_found)
}

async fn find<C: ConnectionTrait>(db: &C, pid: Uuid) -> Result<quotations::Model> {
    quotations::Entity::find()
        .filter(quotations::Column::Pid.eq(pid))
        .one(db)
        .await?
        .ok_or_else(not_found)
}

async fn versions<C: ConnectionTrait>(
    db: &C,
    quotation: &quotations::Model,
) -> Result<Vec<quotation_versions::Model>> {
    Ok(quotation_versions::Entity::find()
        .filter(quotation_versions::Column::QuotationId.eq(quotation.id))
        .order_by_asc(quotation_versions::Column::N)
        .all(db)
        .await?)
}

pub(super) async fn draft_of<C: ConnectionTrait>(
    db: &C,
    quotation: &quotations::Model,
) -> Result<Option<quotation_versions::Model>> {
    Ok(quotation_versions::Entity::find()
        .filter(quotation_versions::Column::QuotationId.eq(quotation.id))
        .filter(quotation_versions::Column::IssuedAt.is_null())
        .one(db)
        .await?)
}

pub(super) const fn closed(quotation: &quotations::Model) -> bool {
    quotation.accepted_at.is_some() || quotation.withdrawn_at.is_some()
}

/// Saves the draft. Only the unissued version is editable.
///
/// # Errors
///
/// `locked` without a draft or for another client, `stale` for an old revision, and the
/// document's checks.
pub async fn save_draft(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    quotation: &quotations::Model,
    revision: i32,
    checked: &Checked,
) -> Result<()> {
    let by = person(actor)?;
    if closed(quotation) {
        return Err(conflict("locked"));
    }
    let client = organization(txn, checked.client_pid).await?;
    if client.id != quotation.organization_id {
        return Err(conflict("locked"));
    }
    let draft = draft_of(txn, quotation)
        .await?
        .ok_or_else(|| conflict("locked"))?;
    if draft.revision != revision {
        return Err(conflict("stale"));
    }
    let (rate, kind) = tax_for(txn, client.pid).await?;
    let totals = content::totals(&checked.content, rate, kind)?;
    let next = draft.revision + 1;
    let mut row = draft.into_active_model();
    apply(&mut row, checked, rate, &totals);
    row.content = Set(stored(checked)?);
    row.revision = Set(next);
    row.by_pid = Set(by.pid);
    row.by_name = Set(by.name.clone());
    row.update(txn).await?;
    Ok(())
}

/// Deletes a quotation that was never numbered.
///
/// # Errors
///
/// `locked` once it has a number.
pub async fn delete(txn: &DatabaseTransaction, quotation: quotations::Model) -> Result<()> {
    if quotation.number.is_some() {
        return Err(conflict("locked"));
    }
    quotations::Entity::delete_by_id(quotation.id)
        .exec(txn)
        .await?;
    Ok(())
}

/// Copies the latest version into a new draft. The client keeps seeing the issued one.
///
/// # Errors
///
/// `locked` when there is a draft already, nothing was issued, or the quotation is closed.
pub async fn new_version(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    quotation: &quotations::Model,
) -> Result<()> {
    let by = person(actor)?;
    if closed(quotation) || draft_of(txn, quotation).await?.is_some() {
        return Err(conflict("locked"));
    }
    let latest = versions(txn, quotation)
        .await?
        .pop()
        .ok_or_else(|| conflict("locked"))?;
    copy_version(txn, by, quotation.id, latest.n + 1, &latest).await
}

async fn copy_version(
    txn: &DatabaseTransaction,
    by: &staff::Model,
    quotation_id: i64,
    n: i32,
    from: &quotation_versions::Model,
) -> Result<()> {
    quotation_versions::ActiveModel {
        quotation_id: Set(quotation_id),
        n: Set(n),
        revision: Set(1),
        title: Set(from.title.clone()),
        currency: Set(from.currency.clone()),
        valid_until: Set(from.valid_until),
        language: Set(from.language.clone()),
        content: Set(from.content.clone()),
        tax_rate_bp: Set(from.tax_rate_bp),
        tax_kind: Set(from.tax_kind.clone()),
        subtotal: Set(from.subtotal),
        discount: Set(from.discount),
        tax: Set(from.tax),
        total: Set(from.total),
        by_pid: Set(by.pid),
        by_name: Set(by.name.clone()),
        ..Default::default()
    }
    .insert(txn)
    .await?;
    Ok(())
}

/// A new, unnumbered quotation for the same client and lead, from the latest version.
///
/// # Errors
///
/// On a database error.
pub async fn duplicate(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    quotation: &quotations::Model,
) -> Result<Uuid> {
    let by = person(actor)?;
    let latest = versions(txn, quotation)
        .await?
        .pop()
        .ok_or_else(not_found)?;
    let copy = quotations::ActiveModel {
        pid: Set(Uuid::new_v4()),
        organization_id: Set(quotation.organization_id),
        lead_id: Set(quotation.lead_id),
        view_count: Set(0),
        ..Default::default()
    }
    .insert(txn)
    .await?;
    copy_version(txn, by, copy.id, 1, &latest).await?;
    Ok(copy.pid)
}

pub(super) async fn activity(
    txn: &DatabaseTransaction,
    quotation: &quotations::Model,
    kind: &str,
    by_name: &str,
) -> Result<()> {
    quotation_activity::ActiveModel {
        pid: Set(Uuid::new_v4()),
        quotation_id: Set(quotation.id),
        kind: Set(kind.to_owned()),
        by_name: Set(by_name.to_owned()),
        ..Default::default()
    }
    .insert(txn)
    .await?;
    Ok(())
}

pub(super) async fn audit(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    action: &str,
    quotation: &quotations::Model,
    target: String,
) -> Result<()> {
    let mut event = actor.event(action, Some(quotation.organization_id));
    event.target = Some(target);
    audit_logs::Model::record_staff(txn, event).await?;
    Ok(())
}

/// Ends a numbered quotation. Its draft, if any, goes.
///
/// # Errors
///
/// `locked` when it is unnumbered (delete it instead), accepted or withdrawn already.
pub async fn withdraw(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    quotation: quotations::Model,
) -> Result<()> {
    let by = person(actor)?;
    let Some(number) = quotation.number else {
        return Err(conflict("locked"));
    };
    if closed(&quotation) {
        return Err(conflict("locked"));
    }
    if let Some(draft) = draft_of(txn, &quotation).await? {
        quotation_versions::Entity::delete_by_id(draft.id)
            .exec(txn)
            .await?;
    }
    super::link::end_codes(txn, quotation.id).await?;
    let mut row = quotation.clone().into_active_model();
    row.withdrawn_at = Set(Some(Utc::now().into()));
    let quotation = row.update(txn).await?;
    activity(txn, &quotation, "withdrawn", &by.name).await?;
    audit(
        txn,
        actor,
        "quotation_withdrawn",
        &quotation,
        display_number(number),
    )
    .await
}

/// What an issue still lacks, as keys the builder shows.
async fn missing<C: ConnectionTrait>(
    db: &C,
    draft: &quotation_versions::Model,
    content: &Content,
    client: &crate::dtos::sales::ClientResponse,
    today: NaiveDate,
) -> Result<Vec<&'static str>> {
    let company = company::profile(db).await?;
    let mut missing = Vec::new();
    if draft.title.trim().is_empty() {
        missing.push("title");
    }
    if content.lines.is_empty() || draft.subtotal - draft.discount <= 0 {
        missing.push("items");
    }
    if draft.valid_until < today {
        missing.push("valid_until");
    }
    // Each stage becomes an instalment on acceptance, which needs a title.
    if content
        .stages
        .iter()
        .any(|stage| stage.title.trim().is_empty())
    {
        missing.push("stages");
    }
    if client.legal_name.trim().is_empty() {
        missing.push("client_name");
    }
    if client.address.trim().is_empty() {
        missing.push("client_address");
    }
    if client.country.is_empty() {
        missing.push("client_country");
    }
    if client.country == "IN" && client.state.is_empty() {
        missing.push("client_region");
    }
    if client.email.is_empty() {
        missing.push("client_email");
    }
    if company.legal_name.trim().is_empty() || company.address.trim().is_empty() {
        missing.push("company");
    }
    Ok(missing)
}

fn incomplete(missing: &[&str]) -> Error {
    let mut detail = loco_rs::controller::ErrorDetail::new("incomplete", "incomplete");
    detail.errors = Some(json!({ "missing": missing }));
    Error::CustomError(axum::http::StatusCode::CONFLICT, detail)
}

fn language(code: &str) -> Language {
    match code {
        "hi" => Language::Hi,
        "ar" => Language::Ar,
        _ => Language::En,
    }
}

/// Issues the draft, in the caller's transaction.
///
/// Checks it, numbers the quotation if it has no number, takes the snapshot, compiles and
/// stores the PDF. The counter stays locked while compiling, so a failed compile rolls the
/// number back and numbers have no gaps.
///
/// # Errors
///
/// `locked` without a draft or when closed, `incomplete` with the missing keys, and the
/// renderer's codes.
pub async fn issue(
    ctx: &AppContext,
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    quotation: quotations::Model,
) -> Result<()> {
    let by = person(actor)?;
    if closed(&quotation) {
        return Err(conflict("locked"));
    }
    let draft = draft_of(txn, &quotation)
        .await?
        .ok_or_else(|| conflict("locked"))?;
    let content = content_of(&draft)?;
    let organization = organizations::Entity::find_by_id(quotation.organization_id)
        .one(txn)
        .await?
        .ok_or_else(not_found)?;
    let client = clients::show(txn, organization.pid).await?;
    let today = billing_settings::Model::today(txn).await?;
    let gaps = missing(txn, &draft, &content, &client, today).await?;
    if !gaps.is_empty() {
        return Err(incomplete(&gaps));
    }
    let (rate, kind) = tax_for(txn, organization.pid).await?;
    let totals = content::totals(&content, rate, kind)?;
    let number = match quotation.number {
        Some(number) => number,
        None => next_number(txn).await?,
    };
    let mut snapshot =
        render::company_snapshot(txn, &content, today, language(&draft.language)).await?;
    snapshot.client = render::client_party(&client, language(&draft.language));
    let images = render::images(ctx, txn, snapshot.signer.is_some()).await?;
    let source = Source {
        number: Some(display_number(number)),
        draft: false,
        date: today,
        version: &draft,
        content: &content,
        totals: &totals,
        snapshot: &snapshot,
        images: &images,
    };
    let pdf = render::compile(ctx, &source).await?;
    let name = format!("{}-v{}.pdf", display_number(number), draft.n);
    let checked = files::check(Kind::Quotation, &name, pdf.into())?;
    let file = files::save(ctx, txn, by, checked).await?;

    let n = draft.n;
    let valid_until = draft.valid_until;
    let mut row = draft.into_active_model();
    row.tax_rate_bp = Set(rate);
    row.tax_kind = Set(kind.as_str().to_owned());
    row.subtotal = Set(totals.subtotal);
    row.discount = Set(totals.discount);
    row.tax = Set(totals.tax);
    row.total = Set(totals.total);
    row.snapshot = Set(Some(
        serde_json::to_value(&snapshot).map_err(|err| Error::Message(err.to_string()))?,
    ));
    row.pdf_file_id = Set(Some(file.id));
    row.issued_at = Set(Some(Utc::now().into()));
    row.update(txn).await?;

    // A code mailed for the older version cannot accept this one.
    super::link::end_codes(txn, quotation.id).await?;
    let lead_id = quotation.lead_id;
    let has_link = quotation.token_hash.is_some();
    let mut row = quotation.into_active_model();
    row.number = Set(Some(number));
    row.current_version = Set(Some(n));
    // Nobody has opened this version yet.
    row.viewed_at = Set(None);
    row.last_viewed_at = Set(None);
    row.view_count = Set(0);
    if has_link {
        // An existing link now shows this version, so its last day starts again from this
        // version's valid-until date; staff may change it in the send popup.
        row.link_expires_on = Set(Some(valid_until));
    }
    let quotation = row.update(txn).await?;
    if let Some(lead_id) = lead_id {
        leads::Entity::update_many()
            .col_expr(leads::Column::Status, Expr::value("quoted"))
            .col_expr(leads::Column::UpdatedAt, Expr::current_timestamp())
            .filter(leads::Column::Id.eq(lead_id))
            .filter(leads::Column::Status.is_in(["new", "talking"]))
            .exec(txn)
            .await?;
    }
    activity(txn, &quotation, "issued", &by.name).await?;
    audit(
        txn,
        actor,
        "quotation_issued",
        &quotation,
        format!("{} v{n}", display_number(number)),
    )
    .await
}

#[derive(FromQueryResult)]
struct Last {
    last: i32,
}

/// Waits at most a few seconds for another issue's compile, so issues queued behind it do
/// not hold every database connection; the wait answers `pdf_busy`.
async fn next_number(txn: &DatabaseTransaction) -> Result<i32> {
    txn.execute_unprepared("SET LOCAL lock_timeout = '10s'")
        .await?;
    Last::find_by_statement(Statement::from_string(
        txn.get_database_backend(),
        "UPDATE quotation_counter SET last = last + 1 WHERE id = 1 RETURNING last",
    ))
    .one(txn)
    .await
    .map_err(|err| {
        if err.to_string().contains("lock timeout") {
            render::busy()
        } else {
            err.into()
        }
    })?
    .map(|row| row.last)
    .ok_or_else(|| Error::Message("quotation_counter is empty".to_owned()))
}

/// What the builder starts from: billing's tax rate, where the company is, its default terms
/// and its name.
///
/// # Errors
///
/// On a database error.
pub async fn defaults(ctx: &AppContext) -> Result<SalesDefaultsResponse> {
    let db = &ctx.db;
    let rate = billing_settings::Model::get(db).await?.tax_rate_bp;
    let company = company::profile(db).await?;
    let route = MailState::load(db).await?.route(Purpose::Sales);
    let today = billing_settings::Model::today(db).await?;
    let sender = match outgoing_route(&ctx.environment, route) {
        Route::Off => None,
        Route::Through { sender, .. } => Some(SenderResponse {
            from_name: sender.from_name,
            from_address: sender.from_address,
        }),
        // No sender is set up yet: the server's own mailer configuration sends it.
        Route::AppMailer => DEFAULT_FROM_SENDER
            .parse::<lettre::message::Mailbox>()
            .ok()
            .map(|mailbox| SenderResponse {
                from_name: mailbox.name.unwrap_or_default(),
                from_address: mailbox.email.to_string(),
            }),
    };
    Ok(SalesDefaultsResponse {
        tax_rate: rate,
        seller: SellerResponse {
            country: company.country.clone(),
            state: company.region.clone(),
        },
        terms: company.default_terms.clone(),
        company_name: if company.trade_name.is_empty() {
            company.legal_name
        } else {
            company.trade_name
        },
        today: today.format("%Y-%m-%d").to_string(),
        sender,
    })
}

/// The draft as a PDF with the draft stamp; without a draft, the stored PDF of the current
/// version. Nothing is stored and no number is taken.
///
/// # Errors
///
/// `not_found`, and the renderer's codes.
pub async fn preview(ctx: &AppContext, pid: Uuid) -> Result<Vec<u8>> {
    let quotation = find(&ctx.db, pid).await?;
    let Some(version) = draft_of(&ctx.db, &quotation).await? else {
        // Without a draft the preview is the PDF the client received.
        let latest = quotation.current_version.ok_or_else(not_found)?;
        let file = version_file(&ctx.db, pid, latest).await?;
        return files::bytes(ctx, &file).await;
    };
    let content = content_of(&version)?;
    let organization = organizations::Entity::find_by_id(quotation.organization_id)
        .one(&ctx.db)
        .await?
        .ok_or_else(not_found)?;
    let client = clients::show(&ctx.db, organization.pid).await?;
    let today = billing_settings::Model::today(&ctx.db).await?;
    let (rate, kind) = tax_for(&ctx.db, organization.pid).await?;
    let totals = content::totals(&content, rate, kind)?;
    let mut snapshot =
        render::company_snapshot(&ctx.db, &content, today, language(&version.language)).await?;
    snapshot.client = render::client_party(&client, language(&version.language));
    let images = render::images(ctx, &ctx.db, snapshot.signer.is_some()).await?;
    let source = Source {
        number: quotation.number.map(display_number),
        draft: true,
        date: today,
        version: &version,
        content: &content,
        totals: &totals,
        snapshot: &snapshot,
        images: &images,
    };
    render::compile(ctx, &source).await
}

/// The stored PDF of an issued version.
///
/// # Errors
///
/// `not_found`.
pub async fn version_file<C: ConnectionTrait>(
    db: &C,
    pid: Uuid,
    n: i32,
) -> Result<file_rows::Model> {
    let quotation = find(db, pid).await?;
    let version = quotation_versions::Entity::find()
        .filter(quotation_versions::Column::QuotationId.eq(quotation.id))
        .filter(quotation_versions::Column::N.eq(n))
        .one(db)
        .await?
        .ok_or_else(not_found)?;
    let id = version.pdf_file_id.ok_or_else(not_found)?;
    file_rows::Entity::find_by_id(id)
        .one(db)
        .await?
        .ok_or_else(not_found)
}

pub(super) fn totals_response(version: &quotation_versions::Model) -> QuoteTotalsResponse {
    let kind = TaxKind::parse(&version.tax_kind);
    let rate = version.tax_rate_bp;
    let taxes = match kind {
        TaxKind::CgstSgst => vec![
            TaxLineResponse {
                kind: "cgst".to_owned(),
                rate: rate / 2,
                amount: version.tax / 2,
            },
            TaxLineResponse {
                kind: "sgst".to_owned(),
                rate: rate - rate / 2,
                amount: version.tax - version.tax / 2,
            },
        ],
        TaxKind::Igst => vec![TaxLineResponse {
            kind: "igst".to_owned(),
            rate,
            amount: version.tax,
        }],
    };
    QuoteTotalsResponse {
        subtotal: version.subtotal,
        discount: version.discount,
        taxable: version.subtotal - version.discount,
        taxes,
        tax: version.tax,
        total: version.total,
        sample_tax: TAX_IS_SAMPLE,
    }
}

fn status(
    quotation: &quotations::Model,
    current: Option<&quotation_versions::Model>,
    today: NaiveDate,
) -> &'static str {
    if quotation.accepted_at.is_some() {
        "accepted"
    } else if quotation.withdrawn_at.is_some() {
        "withdrawn"
    } else if let Some(current) = current {
        let expired =
            // The link's last day rules while there is a link: staff may set it past the
            // valid-until date in the send popup.
            quotation
                .link_expires_on
                .map_or(current.valid_until < today, |day| day < today);
        if expired {
            "expired"
        } else if quotation.viewed_at.is_some() {
            "viewed"
        } else {
            "sent"
        }
    } else {
        "draft"
    }
}

/// # Errors
///
/// `not_found`, or on a database error.
pub async fn show(ctx: &AppContext, pid: Uuid) -> Result<QuotationResponse> {
    let db = &ctx.db;
    let quotation = find(db, pid).await?;
    let organization = organizations::Entity::find_by_id(quotation.organization_id)
        .one(db)
        .await?
        .ok_or_else(not_found)?;
    let client = clients::show(db, organization.pid).await?;
    let all = versions(db, &quotation).await?;
    let today = billing_settings::Model::today(db).await?;
    let current = all
        .iter()
        .find(|version| Some(version.n) == quotation.current_version);
    let lead_pid = match quotation.lead_id {
        Some(id) => leads::Entity::find_by_id(id)
            .one(db)
            .await?
            .map(|lead| lead.pid.to_string()),
        None => None,
    };
    let mut issued = Vec::new();
    let mut draft = None;
    for version in &all {
        let content = content_of(version)?;
        let document = content::document(
            organization.pid,
            &version.title,
            &version.currency,
            version.valid_until,
            &version.language,
            &content,
        );
        match version.issued_at {
            Some(at) => issued.push(QuoteVersionResponse {
                version: version.n,
                issued_at: at.to_utc().to_rfc3339(),
                document,
                totals: totals_response(version),
                pdf_url: pdf_url(quotation.pid, version.n),
            }),
            None => draft = Some((version, document)),
        }
    }
    let totals = draft
        .as_ref()
        .map(|(version, _)| *version)
        .or_else(|| all.last())
        .map(totals_response)
        .ok_or_else(not_found)?;
    let activity = history(db, &quotation, &issued).await?;
    let acceptance = acceptance_response(db, &quotation).await?;
    let link = link_response(ctx, &quotation)?;
    let project = project_response(db, &quotation).await?;
    Ok(QuotationResponse {
        pid: quotation.pid.to_string(),
        number: quotation.number.map(display_number),
        status: status(&quotation, current, today).to_owned(),
        revision: draft.as_ref().map_or(0, |(version, _)| version.revision),
        lead_pid,
        client,
        versions: issued,
        draft: draft.map(|(_, document)| document),
        totals,
        // Of the current version: a count always comes with the time of the last view.
        opened: quotation
            .viewed_at
            .and(quotation.last_viewed_at)
            .map_or_else(OpenedResponse::default, |at| OpenedResponse {
                count: i64::from(quotation.view_count),
                at: Some(at.to_utc().to_rfc3339()),
            }),
        activity,
        link,
        acceptance,
        project,
    })
}

/// What happened to a quotation, newest first.
async fn history<C: ConnectionTrait>(
    db: &C,
    quotation: &quotations::Model,
    versions: &[QuoteVersionResponse],
) -> Result<Vec<QuotationActivityResponse>> {
    let mut rows = quotation_activity::Entity::find()
        .filter(quotation_activity::Column::QuotationId.eq(quotation.id))
        .order_by_desc(quotation_activity::Column::CreatedAt)
        .order_by_desc(quotation_activity::Column::Id)
        .all(db)
        .await?
        .into_iter()
        .map(|row| QuotationActivityResponse {
            pid: row.pid.to_string(),
            at: row.created_at.to_utc().to_rfc3339(),
            kind: match row.kind.as_str() {
                "email" => "sent".to_owned(),
                "link" => "link_created".to_owned(),
                other => other.to_owned(),
            },
            version: row.version,
            to: row.email,
            delivery: row.mail_state,
            by: Some(row.by_name).filter(|name| !name.is_empty()),
        })
        .collect::<Vec<_>>();
    // Each version was issued once, in order. The first issue also gave the number.
    let issues = rows.iter_mut().rev().filter(|row| row.kind == "issued");
    for (index, (row, version)) in issues.zip(versions).enumerate() {
        row.version = Some(version.version);
        if index == 0 {
            "numbered".clone_into(&mut row.kind);
        }
    }
    Ok(rows)
}

fn link_response(
    ctx: &AppContext,
    quotation: &quotations::Model,
) -> Result<Option<ViewLinkResponse>> {
    let url = super::mail::link_url(ctx, quotation)?;
    Ok(url
        .zip(quotation.link_expires_on)
        .map(|(url, day)| ViewLinkResponse {
            url,
            expires_at: day.to_string(),
        }))
}

async fn project_response<C: ConnectionTrait>(
    db: &C,
    quotation: &quotations::Model,
) -> Result<Option<QuoteProjectResponse>> {
    let Some(pid) = quotation.project_pid else {
        return Ok(None);
    };
    Ok(projects::name_of(db, pid)
        .await?
        .map(|name| QuoteProjectResponse {
            pid: pid.to_string(),
            name,
        }))
}

/// Where the acceptance's proof file downloads.
#[must_use]
pub fn proof_url(quotation: Uuid) -> String {
    format!("/api/v1/admin/quotations/{quotation}/acceptance/proof")
}

async fn acceptance_response<C: ConnectionTrait>(
    db: &C,
    quotation: &quotations::Model,
) -> Result<Option<QuoteAcceptanceResponse>> {
    let (Some(on), Some(version)) = (quotation.accepted_on, quotation.accepted_version) else {
        return Ok(None);
    };
    let proof = match quotation.proof_file_id {
        Some(id) => file_rows::Entity::find_by_id(id)
            .one(db)
            .await?
            .map(|file| file.name),
        None => None,
    };
    let how = if quotation.accepted_via.as_deref() == Some("link") {
        "link".to_owned()
    } else {
        quotation
            .accepted_method
            .clone()
            .unwrap_or_else(|| "other".to_owned())
    };
    Ok(Some(QuoteAcceptanceResponse {
        at: on.to_string(),
        version,
        by: quotation.accepted_name.clone().unwrap_or_default(),
        how,
        designation: quotation.accepted_designation.clone(),
        reference: quotation.accepted_reference.clone(),
        proof_url: proof.as_ref().map(|_| proof_url(quotation.pid)),
        proof,
        note: quotation.accepted_note.clone(),
    }))
}

/// The public id of the client a quotation is for.
///
/// # Errors
///
/// `not_found`, or on a database error.
pub async fn client_pid<C: ConnectionTrait>(db: &C, pid: Uuid) -> Result<Option<Uuid>> {
    let quotation = find(db, pid).await?;
    crate::activity::organization_pid(db, quotation.organization_id).await
}

/// The proof file staff attached to an acceptance.
///
/// # Errors
///
/// `not_found` when the quotation has none.
pub async fn proof_file<C: ConnectionTrait>(db: &C, pid: Uuid) -> Result<file_rows::Model> {
    let quotation = find(db, pid).await?;
    let id = quotation.proof_file_id.ok_or_else(not_found)?;
    file_rows::Entity::find_by_id(id)
        .one(db)
        .await?
        .ok_or_else(not_found)
}

#[derive(FromQueryResult)]
struct SummaryRow {
    pid: Uuid,
    number: Option<i32>,
    version: i32,
    client: String,
    client_pid: Uuid,
    title: String,
    total: i64,
    currency: String,
    status: String,
    valid_until: NaiveDate,
}

#[derive(FromQueryResult)]
struct ViewRow {
    view: String,
    count: i64,
}

#[derive(FromQueryResult)]
struct CountRow {
    count: i64,
}

pub struct ListQuery<'a> {
    pub view: Option<&'a str>,
    pub search: &'a str,
    pub client: Option<Uuid>,
    pub lead: Option<i64>,
    pub page: u32,
    pub size: u32,
}

/// Every quotation with the version it shows (the latest issued, else the draft) and its
/// status and list view. `valid_until` is the day that decides expiry, the same one the
/// quotation page shows: the link's last day while there is a link.
const ROWS: &str = "WITH rows AS (\
    SELECT q.pid, q.number, q.created_at, coalesce(c.legal_name, o.name) AS client, \
    o.pid AS client_pid, lv.n AS version, lv.title, lv.total, lv.currency, \
    CASE WHEN q.current_version IS NULL THEN lv.valid_until \
         ELSE COALESCE(q.link_expires_on, cv.valid_until) END AS valid_until, \
    CASE WHEN q.accepted_at IS NOT NULL THEN 'accepted' \
         WHEN q.withdrawn_at IS NOT NULL THEN 'withdrawn' \
         WHEN q.current_version IS NULL THEN 'draft' \
         WHEN COALESCE(q.link_expires_on, cv.valid_until) < $1 THEN 'expired' \
         WHEN q.viewed_at IS NOT NULL THEN 'viewed' ELSE 'sent' END AS status \
    FROM quotations q \
    JOIN organizations o ON o.id = q.organization_id \
    LEFT JOIN client_profiles c ON c.organization_id = o.id \
    JOIN LATERAL (SELECT v.n, v.title, v.total, v.currency, v.valid_until \
        FROM quotation_versions v WHERE v.quotation_id = q.id \
        ORDER BY (v.issued_at IS NULL), v.n DESC LIMIT 1) lv ON true \
    LEFT JOIN quotation_versions cv ON cv.quotation_id = q.id AND cv.n = q.current_version \
    WHERE ($2::uuid IS NULL OR o.pid = $2) AND ($3::bigint IS NULL OR q.lead_id = $3) \
    AND ($4 = '%%' OR lv.title ILIKE $4 OR coalesce(c.legal_name, o.name) ILIKE $4 \
         OR ('Q-' || CASE WHEN q.number < 10000 THEN lpad(q.number::text, 4, '0') \
             ELSE q.number::text END) ILIKE $4)), \
    viewed AS (SELECT rows.*, CASE status WHEN 'viewed' THEN 'sent' WHEN 'expired' THEN 'closed' \
        WHEN 'withdrawn' THEN 'closed' ELSE status END AS view FROM rows) ";

/// # Errors
///
/// On a database error.
pub async fn list<C: ConnectionTrait>(db: &C, query: ListQuery<'_>) -> Result<QuotationPage> {
    let backend = db.get_database_backend();
    let today = billing_settings::Model::today(db).await?;
    let base: Vec<Value> = vec![
        today.into(),
        query.client.into(),
        query.lead.into(),
        contains_pattern(query.search.trim()).into(),
    ];
    let mut values = base.clone();
    values.extend([
        query.view.map(str::to_owned).into(),
        i64::from(query.size).into(),
        (i64::from(query.page.saturating_sub(1)) * i64::from(query.size)).into(),
    ]);
    let rows = SummaryRow::find_by_statement(Statement::from_sql_and_values(
        backend,
        format!(
            "{ROWS} SELECT pid, number, version, client, client_pid, title, total, currency, \
             status, valid_until FROM viewed WHERE ($5::varchar IS NULL OR view = $5) \
             ORDER BY created_at DESC, pid LIMIT $6 OFFSET $7"
        ),
        values,
    ))
    .all(db)
    .await?;
    let mut counts = QuotationCounts::default();
    for row in ViewRow::find_by_statement(Statement::from_sql_and_values(
        backend,
        format!("{ROWS} SELECT view, count(*) AS count FROM viewed GROUP BY view"),
        base,
    ))
    .all(db)
    .await?
    {
        match row.view.as_str() {
            "draft" => counts.draft = row.count,
            "sent" => counts.sent = row.count,
            "accepted" => counts.accepted = row.count,
            _ => counts.closed = row.count,
        }
    }
    let total = match query.view {
        Some("draft") => counts.draft,
        Some("sent") => counts.sent,
        Some("accepted") => counts.accepted,
        Some(_) => counts.closed,
        None => counts.draft + counts.sent + counts.accepted + counts.closed,
    };
    let unfiltered = CountRow::find_by_statement(Statement::from_string(
        backend,
        "SELECT count(*) AS count FROM quotations",
    ))
    .one(db)
    .await?
    .map_or(0, |row| row.count);
    Ok(QuotationPage {
        items: rows
            .into_iter()
            .map(|row| QuotationSummaryResponse {
                pid: row.pid.to_string(),
                number: row.number.map(display_number),
                version: row.version,
                client: row.client,
                client_pid: row.client_pid.to_string(),
                title: row.title,
                total: row.total,
                currency: row.currency,
                status: row.status,
                valid_until: row.valid_until.format("%Y-%m-%d").to_string(),
            })
            .collect(),
        total: u64::try_from(total).unwrap_or(0),
        total_unfiltered: u64::try_from(unfiltered).unwrap_or(0),
        counts,
    })
}

/// A lead's quotations, newest first.
///
/// # Errors
///
/// On a database error.
pub async fn for_lead<C: ConnectionTrait>(
    db: &C,
    lead_id: i64,
) -> Result<Vec<QuotationSummaryResponse>> {
    Ok(list(
        db,
        ListQuery {
            view: None,
            search: "",
            client: None,
            lead: Some(lead_id),
            page: 1,
            size: 100,
        },
    )
    .await?
    .items)
}
