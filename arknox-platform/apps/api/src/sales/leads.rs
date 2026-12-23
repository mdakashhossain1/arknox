//! Leads: the company's own records of enquiries. They belong to no organization until a
//! client exists, so every access is by staff permission.

use chrono::Utc;
use loco_rs::prelude::*;
use sea_orm::{
    ActiveValue::Set, DatabaseTransaction, FromQueryResult, PaginatorTrait, QueryOrder, Statement,
    Value,
};
use uuid::Uuid;

use crate::{
    billing::{conflict, invalid, Actor},
    clients::{is_country, optional_email, text},
    controllers::contains_pattern,
    dtos::sales::{
        LeadClientResponse, LeadCounts, LeadFileResponse, LeadInput, LeadPage, LeadResponse,
        LeadSummaryResponse,
    },
    files::{self, Checked},
    models::{audit_logs, files as file_rows, lead_files, leads, organizations, quotations, staff},
    money::{is_amount, minor_digits},
    rich_text,
    staff_access::not_found,
};

pub const SOURCES: [&str; 5] = ["website", "referral", "tender", "gem", "other"];
/// The statuses staff choose; `quoted` and `won` set themselves.
pub const CHOSEN: [&str; 3] = ["new", "talking", "lost"];
pub const TABS: [&str; 3] = ["open", "won", "lost"];
pub const FILE_LIMIT: u64 = 20;

fn tab_statuses(tab: &str) -> &'static str {
    match tab {
        "won" => "{won}",
        "lost" => "{lost}",
        _ => "{new,talking,quoted}",
    }
}

/// What a lead says, checked.
pub struct Fields {
    title: String,
    contact_name: String,
    email: Option<String>,
    phone: Option<String>,
    country: Option<String>,
    source: String,
    tender_ref: Option<String>,
    value: Option<i64>,
    currency: Option<String>,
    organization_id: Option<i64>,
}

fn some(value: String) -> Option<String> {
    Some(value).filter(|value| !value.is_empty())
}

fn title(value: &str) -> Result<String> {
    let value = value.trim();
    if (2..=150).contains(&value.chars().count())
        && !value.contains(['<', '>'])
        && !value.chars().any(char::is_control)
    {
        Ok(value.to_owned())
    } else {
        Err(invalid("invalid_name"))
    }
}

/// # Errors
///
/// `invalid_name`, `invalid_amount`, `invalid_currency`, `invalid_email` or
/// `invalid_request`.
pub async fn fields<C: ConnectionTrait>(db: &C, input: &LeadInput) -> Result<Fields> {
    let source = SOURCES
        .iter()
        .find(|source| **source == input.source)
        .ok_or_else(|| invalid("invalid_request"))?;
    let tender_ref = if matches!(*source, "tender" | "gem") {
        some(text(&input.tender_number, 100, false)?)
    } else {
        None
    };
    let (value, currency) = if input.value == 0 {
        (None, None)
    } else {
        if !is_amount(input.value) {
            return Err(invalid("invalid_amount"));
        }
        if minor_digits(&input.currency).is_none() {
            return Err(invalid("invalid_currency"));
        }
        (Some(input.value), Some(input.currency.clone()))
    };
    let country = text(&input.country, 2, false)?.to_uppercase();
    if !country.is_empty() && !is_country(&country) {
        return Err(invalid("invalid_request"));
    }
    let organization_id = match input.client_pid.as_deref().filter(|pid| !pid.is_empty()) {
        Some(pid) => {
            let pid = Uuid::parse_str(pid).map_err(|_| invalid("invalid_request"))?;
            Some(
                organizations::Model::find_by_pid(db, pid)
                    .await?
                    .ok_or_else(|| invalid("invalid_request"))?
                    .id,
            )
        }
        None => None,
    };
    Ok(Fields {
        title: title(&input.title)?,
        contact_name: crate::identity::clean_name(&input.contact_name)
            .ok_or_else(|| invalid("invalid_name"))?,
        email: some(optional_email(&input.email)?),
        phone: some(text(&input.phone, 40, false)?),
        country: some(country),
        source: (*source).to_owned(),
        tender_ref,
        value,
        currency,
        organization_id,
    })
}

fn apply(row: &mut leads::ActiveModel, fields: Fields) {
    row.title = Set(fields.title);
    row.contact_name = Set(fields.contact_name);
    row.email = Set(fields.email);
    row.phone = Set(fields.phone);
    row.country = Set(fields.country);
    row.source = Set(fields.source);
    row.tender_ref = Set(fields.tender_ref);
    row.value = Set(fields.value);
    row.currency = Set(fields.currency);
    row.organization_id = Set(fields.organization_id);
    row.updated_at = Set(Utc::now().into());
}

async fn record(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    action: &str,
    lead: &leads::Model,
    change: Option<String>,
) -> Result<()> {
    let mut event = actor.event(action, lead.organization_id);
    event.target = Some(change.map_or_else(
        || lead.title.clone(),
        |change| format!("{}; {change}", lead.title),
    ));
    audit_logs::Model::record_staff(txn, event).await?;
    Ok(())
}

/// # Errors
///
/// On a database error.
pub async fn create(txn: &DatabaseTransaction, actor: Actor<'_>, fields: Fields) -> Result<Uuid> {
    let mut row = leads::ActiveModel {
        pid: Set(Uuid::new_v4()),
        status: Set("new".to_owned()),
        requirements_html: Set(String::new()),
        ..Default::default()
    };
    apply(&mut row, fields);
    let lead = row.insert(txn).await?;
    record(txn, actor, "lead_created", &lead, None).await?;
    Ok(lead.pid)
}

/// The lead, locked for a change.
///
/// # Errors
///
/// `not_found`.
pub async fn locked(txn: &DatabaseTransaction, pid: Uuid) -> Result<leads::Model> {
    leads::Entity::find()
        .filter(leads::Column::Pid.eq(pid))
        .lock_exclusive()
        .one(txn)
        .await?
        .ok_or_else(not_found)
}

/// A lead with quotations stays with their client: one left out of `fields` is kept.
///
/// # Errors
///
/// `locked` for another client than the quotations', or on a database error.
pub async fn update(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    lead: leads::Model,
    mut fields: Fields,
) -> Result<()> {
    if lead.organization_id.is_some() && fields.organization_id != lead.organization_id {
        let quoted = quotations::Entity::find()
            .filter(quotations::Column::LeadId.eq(lead.id))
            .count(txn)
            .await?;
        if quoted > 0 {
            if fields.organization_id.is_some() {
                return Err(conflict("locked"));
            }
            fields.organization_id = lead.organization_id;
        }
    }
    let mut row = lead.into_active_model();
    apply(&mut row, fields);
    let lead = row.update(txn).await?;
    record(txn, actor, "lead_updated", &lead, None).await
}

/// # Errors
///
/// `invalid_request` for a status staff do not choose, `locked` for a won lead,
/// `lost_reason_required`.
pub async fn set_status(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    lead: leads::Model,
    status: &str,
    reason: Option<&str>,
) -> Result<()> {
    if !CHOSEN.contains(&status) {
        return Err(invalid("invalid_request"));
    }
    if lead.status == "won" {
        return Err(conflict("locked"));
    }
    let reason = if status == "lost" {
        let reason = text(reason.unwrap_or_default(), 500, true)?;
        if reason.chars().count() < 3 {
            return Err(invalid("lost_reason_required"));
        }
        Some(reason)
    } else {
        None
    };
    let was = lead.status.clone();
    let mut row = lead.into_active_model();
    row.status = Set(status.to_owned());
    row.lost_reason = Set(reason);
    row.updated_at = Set(Utc::now().into());
    let lead = row.update(txn).await?;
    record(
        txn,
        actor,
        "lead_updated",
        &lead,
        Some(format!("status {was}>{status}")),
    )
    .await
}

/// Draft text, like a quotation's, is not audited.
///
/// # Errors
///
/// `invalid_request` when the cleaned text is too long.
pub async fn set_requirements(
    txn: &DatabaseTransaction,
    lead: leads::Model,
    html: &str,
) -> Result<()> {
    let cleaned = rich_text::clean(html);
    if cleaned.chars().count() > rich_text::MAX_LENGTH {
        return Err(invalid("invalid_request"));
    }
    let mut row = lead.into_active_model();
    row.requirements_html = Set(cleaned);
    row.updated_at = Set(Utc::now().into());
    row.update(txn).await?;
    Ok(())
}

/// # Errors
///
/// `file_limit` at 20 files.
pub async fn add_file(
    ctx: &AppContext,
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    person: &staff::Model,
    lead: &leads::Model,
    checked: Checked,
) -> Result<file_rows::Model> {
    let held = lead_files::Entity::find()
        .filter(lead_files::Column::LeadId.eq(lead.id))
        .count(txn)
        .await?;
    if held >= FILE_LIMIT {
        return Err(conflict("file_limit"));
    }
    let file = files::save(ctx, txn, person, checked).await?;
    lead_files::ActiveModel {
        lead_id: Set(lead.id),
        file_id: Set(file.id),
        ..Default::default()
    }
    .insert(txn)
    .await?;
    touch(txn, lead).await?;
    record(
        txn,
        actor,
        "lead_file_changed",
        lead,
        Some(format!("file_added {}", file.name)),
    )
    .await?;
    Ok(file)
}

async fn touch(txn: &DatabaseTransaction, lead: &leads::Model) -> Result<()> {
    let mut row = lead.clone().into_active_model();
    row.updated_at = Set(Utc::now().into());
    row.update(txn).await?;
    Ok(())
}

/// The file, when it belongs to this lead.
///
/// # Errors
///
/// `not_found`.
pub async fn file<C: ConnectionTrait>(
    db: &C,
    lead: &leads::Model,
    pid: Uuid,
) -> Result<file_rows::Model> {
    let file = file_rows::Entity::find()
        .filter(file_rows::Column::Pid.eq(pid))
        .one(db)
        .await?
        .ok_or_else(not_found)?;
    lead_files::Entity::find_by_id((lead.id, file.id))
        .one(db)
        .await?
        .ok_or_else(not_found)?;
    Ok(file)
}

/// Removes the rows; the caller discards the stored bytes after the commit.
///
/// # Errors
///
/// `not_found`.
pub async fn remove_file(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    lead: &leads::Model,
    pid: Uuid,
) -> Result<file_rows::Model> {
    let file = file(txn, lead, pid).await?;
    lead_files::Entity::delete_by_id((lead.id, file.id))
        .exec(txn)
        .await?;
    file_rows::Entity::delete_by_id(file.id).exec(txn).await?;
    touch(txn, lead).await?;
    record(
        txn,
        actor,
        "lead_file_changed",
        lead,
        Some(format!("file_removed {}", file.name)),
    )
    .await?;
    Ok(file)
}

#[must_use]
pub fn file_url(lead: Uuid, file: Uuid) -> String {
    format!("/api/v1/admin/leads/{lead}/files/{file}")
}

/// # Errors
///
/// `not_found`, or on a database error.
pub async fn show<C: ConnectionTrait>(db: &C, pid: Uuid) -> Result<LeadResponse> {
    let lead = leads::Entity::find()
        .filter(leads::Column::Pid.eq(pid))
        .one(db)
        .await?
        .ok_or_else(not_found)?;
    let client = match lead.organization_id {
        Some(id) => {
            let organization = organizations::Entity::find_by_id(id)
                .one(db)
                .await?
                .ok_or_else(not_found)?;
            let profile = crate::models::client_profiles::Entity::find_by_id(id)
                .one(db)
                .await?;
            Some(LeadClientResponse {
                pid: organization.pid.to_string(),
                name: profile.map_or(organization.name, |profile| profile.legal_name),
            })
        }
        None => None,
    };
    let held = lead_files::Entity::find()
        .filter(lead_files::Column::LeadId.eq(lead.id))
        .order_by_asc(lead_files::Column::CreatedAt)
        .all(db)
        .await?;
    let ids: Vec<i64> = held.iter().map(|row| row.file_id).collect();
    let mut found = file_rows::Entity::find()
        .filter(file_rows::Column::Id.is_in(ids.clone()))
        .all(db)
        .await?;
    found.sort_by_key(|file| ids.iter().position(|id| *id == file.id));
    let files = found
        .into_iter()
        .map(|file| LeadFileResponse {
            url: file_url(lead.pid, file.pid),
            pid: file.pid.to_string(),
            name: file.name,
            size: file.size,
            added_at: file.created_at.to_utc().to_rfc3339(),
        })
        .collect();
    Ok(LeadResponse {
        pid: lead.pid.to_string(),
        title: lead.title,
        source: lead.source,
        tender_number: lead.tender_ref.unwrap_or_default(),
        contact_name: lead.contact_name,
        email: lead.email.unwrap_or_default(),
        phone: lead.phone.unwrap_or_default(),
        country: lead.country.unwrap_or_default(),
        value: lead.value.unwrap_or_default(),
        currency: lead.currency.unwrap_or_default(),
        status: lead.status,
        lost_reason: lead.lost_reason,
        client,
        requirements: lead.requirements_html,
        files,
        quotations: super::quotations::for_lead(db, lead.id).await?,
        updated_at: lead.updated_at.to_utc().to_rfc3339(),
    })
}

#[derive(FromQueryResult)]
struct SummaryRow {
    pid: Uuid,
    title: String,
    source: String,
    status: String,
    value: Option<i64>,
    currency: Option<String>,
    updated_at: chrono::DateTime<chrono::FixedOffset>,
    contact_name: String,
    client_pid: Option<Uuid>,
    client_name: Option<String>,
}

#[derive(FromQueryResult)]
struct TabRow {
    tab: String,
    count: i64,
}

#[derive(FromQueryResult)]
struct CountRow {
    count: i64,
}

pub struct ListQuery<'a> {
    pub tab: &'a str,
    pub source: Option<&'a str>,
    pub search: &'a str,
    pub page: u32,
    pub size: u32,
}

const FILTER: &str = "FROM leads l \
    LEFT JOIN organizations o ON o.id = l.organization_id \
    LEFT JOIN client_profiles c ON c.organization_id = o.id \
    WHERE ($1::varchar IS NULL OR l.source = $1) \
    AND ($2 = '%%' OR l.title ILIKE $2 OR l.contact_name ILIKE $2 OR l.email ILIKE $2 \
         OR coalesce(c.legal_name, o.name) ILIKE $2)";

/// # Errors
///
/// On a database error.
pub async fn list<C: ConnectionTrait>(db: &C, query: ListQuery<'_>) -> Result<LeadPage> {
    let backend = db.get_database_backend();
    let base: Vec<Value> = vec![
        query.source.map(str::to_owned).into(),
        contains_pattern(query.search.trim()).into(),
    ];
    let mut values = base.clone();
    values.extend([
        tab_statuses(query.tab).into(),
        i64::from(query.size).into(),
        (i64::from(query.page - 1) * i64::from(query.size)).into(),
    ]);
    let rows = SummaryRow::find_by_statement(Statement::from_sql_and_values(
        backend,
        format!(
            "SELECT l.pid, l.title, l.source, l.status, l.value, l.currency, l.updated_at, \
             l.contact_name, o.pid AS client_pid, coalesce(c.legal_name, o.name) AS client_name \
             {FILTER} AND l.status = ANY($3::varchar[]) \
             ORDER BY l.updated_at DESC, l.pid LIMIT $4 OFFSET $5"
        ),
        values,
    ))
    .all(db)
    .await?;
    let mut counts = LeadCounts::default();
    for row in TabRow::find_by_statement(Statement::from_sql_and_values(
        backend,
        format!(
            "SELECT CASE WHEN l.status IN ('won', 'lost') THEN l.status ELSE 'open' END AS tab, \
             count(*) AS count {FILTER} GROUP BY 1"
        ),
        base,
    ))
    .all(db)
    .await?
    {
        match row.tab.as_str() {
            "won" => counts.won = row.count,
            "lost" => counts.lost = row.count,
            _ => counts.open = row.count,
        }
    }
    let total = match query.tab {
        "won" => counts.won,
        "lost" => counts.lost,
        _ => counts.open,
    };
    let unfiltered = CountRow::find_by_statement(Statement::from_string(
        backend,
        "SELECT count(*) AS count FROM leads",
    ))
    .one(db)
    .await?
    .map_or(0, |row| row.count);
    Ok(LeadPage {
        items: rows
            .into_iter()
            .map(|row| LeadSummaryResponse {
                pid: row.pid.to_string(),
                title: row.title,
                source: row.source,
                status: row.status,
                value: row.value.unwrap_or_default(),
                currency: row.currency.unwrap_or_default(),
                updated_at: row.updated_at.to_utc().to_rfc3339(),
                contact: row.client_name.unwrap_or(row.contact_name),
                client_pid: row.client_pid.map(|pid| pid.to_string()),
            })
            .collect(),
        total: u64::try_from(total).unwrap_or(0),
        total_unfiltered: u64::try_from(unfiltered).unwrap_or(0),
        counts,
    })
}
