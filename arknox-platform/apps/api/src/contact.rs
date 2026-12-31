//! Messages from the website contact form (`docs/specs/contact-messages.md`).
//!
//! The stored row is the inbox and is always on. Every other way staff hear about a message
//! is a [`Channel`]; a new one is added to [`Channel::ALL`] and nothing else changes.

use axum::http::StatusCode;
use chrono::{Duration, Utc};
use loco_rs::prelude::*;
use sea_orm::{
    sea_query::Expr, ActiveValue::Set, ConnectionTrait, DatabaseTransaction, PaginatorTrait,
    QueryOrder, QuerySelect, Statement, TransactionTrait,
};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::{
    activity::{self, Entry, Event},
    controllers::coded_error,
    identity::{clean_name, normalize_email},
    jobs::{self, NewJob},
    models::{audit_logs, company_profile, contact_messages, staff::is_email},
    staff_access::{not_found, CurrentStaff},
};

pub const SERVICES: [&str; 5] = [
    "App Development",
    "Web Development",
    "Source Code Purchase",
    "Consultation",
    "Other",
];
pub const STATUSES: [&str; 2] = ["new", "handled"];
pub const MESSAGE_LIMIT: usize = 1000;
const PHONE_LIMIT: usize = 25;
const PER_EMAIL: u64 = 3;
const PER_EMAIL_HOURS: i64 = 1;
const PER_IP: u64 = 3;
const MAIL_PER_DAY: u64 = 200;
const KEEP_MONTHS: u32 = 12;
const KEEP_IP_DAYS: i64 = 7;
const HANDLED_ACTION: &str = "contact_message_handled";

#[derive(Debug, Deserialize)]
pub struct Input {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub phone: String,
    #[serde(default)]
    pub service: String,
    #[serde(default)]
    pub message: String,
    /// A field people never see; only a program fills it.
    #[serde(default)]
    pub website: String,
}

pub struct Clean {
    pub name: String,
    pub email: String,
    pub phone: String,
    pub service: String,
    pub message: String,
}

pub enum Outcome {
    Saved,
    /// Seconds until the same address may write again.
    TooMany(u64),
}

fn invalid(code: &str) -> Error {
    coded_error(StatusCode::BAD_REQUEST, code, code)
}

const fn unseen(c: char) -> bool {
    matches!(c, '\u{200b}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2069}' | '\u{feff}')
}

/// The code point of the zero in each script whose decimal digits people type into phone
/// fields.
const DIGIT_ZEROS: [u32; 14] = [
    0x0660, 0x06F0, 0x0966, 0x09E6, 0x0A66, 0x0AE6, 0x0B66, 0x0BE6, 0x0C66, 0x0CE6, 0x0D66, 0x0E50,
    0x0ED0, 0xFF10,
];

fn ascii_digit(c: char) -> char {
    let code = u32::from(c);
    DIGIT_ZEROS
        .iter()
        .find(|zero| (**zero..**zero + 10).contains(&code))
        .and_then(|zero| char::from_digit(code - zero, 10))
        .unwrap_or(c)
}

/// # Errors
///
/// `invalid_name`, `invalid_email`, `invalid_phone`, `invalid_service` or `invalid_message`.
pub fn clean(input: &Input) -> Result<Clean> {
    let name = clean_name(&input.name).ok_or_else(|| invalid("invalid_name"))?;
    let email = normalize_email(&input.email);
    let local = email.rsplit_once('@').map_or("", |(local, _)| local);
    let mailto_syntax = |c: char| c.is_whitespace() || matches!(c, '?' | '&' | '%' | '=');
    if !is_email(&email)
        || email.contains(char::is_control)
        || email.contains(unseen)
        || local.contains(mailto_syntax)
    {
        return Err(invalid("invalid_email"));
    }
    let phone: String = input.phone.trim().chars().map(ascii_digit).collect();
    let digits = phone.chars().filter(char::is_ascii_digit).count();
    let shape = phone
        .chars()
        .all(|c| c.is_ascii_digit() || matches!(c, '+' | ' ' | '-' | '.' | '(' | ')'));
    if phone.chars().count() > PHONE_LIMIT || !shape || !(7..=15).contains(&digits) {
        return Err(invalid("invalid_phone"));
    }
    if !SERVICES.contains(&input.service.as_str()) {
        return Err(invalid("invalid_service"));
    }
    let message = input.message.replace("\r\n", "\n");
    let message = message.trim();
    let hidden = |c: char| (c.is_control() && c != '\n' && c != '\t') || unseen(c);
    if !(1..=MESSAGE_LIMIT).contains(&message.chars().count()) || message.contains(hidden) {
        return Err(invalid("invalid_message"));
    }
    Ok(Clean {
        name,
        email,
        phone,
        service: input.service.clone(),
        message: message.to_owned(),
    })
}

/// A way to tell staff that a message arrived, besides the stored inbox.
#[derive(Debug, Clone, Copy)]
pub enum Channel {
    Email,
}

impl Channel {
    pub const ALL: [Self; 1] = [Self::Email];

    async fn notify(self, ctx: &AppContext, message: Uuid) -> Result<()> {
        match self {
            Self::Email => {
                let job = jobs::enqueue(&ctx.db, NewJob::contact_message(message)).await?;
                jobs::dispatch_or_log(ctx, job).await;
                Ok(())
            }
        }
    }
}

async fn lock(txn: &DatabaseTransaction, scope: &str, key: &str) -> Result<()> {
    txn.execute_raw(Statement::from_sql_and_values(
        txn.get_database_backend(),
        "SELECT pg_advisory_xact_lock(hashtextextended($1::text || ':' || $2::text, 0))",
        [scope.into(), key.into()],
    ))
    .await?;
    Ok(())
}

/// Stores a cleaned message and tells every channel.
///
/// # Errors
///
/// On a database error.
pub async fn submit(
    ctx: &AppContext,
    clean: Clean,
    ip: Option<String>,
    country: Option<String>,
) -> Result<Outcome> {
    let txn = ctx.db.begin().await?;
    lock(&txn, "contact_email", &clean.email).await?;
    if let Some(ip) = ip.as_deref() {
        lock(&txn, "contact_ip", ip).await?;
    }
    let since = Utc::now() - Duration::hours(PER_EMAIL_HOURS);
    let recent = contact_messages::Entity::find()
        .filter(contact_messages::Column::Email.eq(clean.email.as_str()))
        .filter(contact_messages::Column::CreatedAt.gt(since))
        .count(&txn)
        .await?;
    let from_ip = match ip.as_deref() {
        Some(ip) => {
            contact_messages::Entity::find()
                .filter(contact_messages::Column::Ip.eq(ip))
                .filter(contact_messages::Column::CreatedAt.gt(since))
                .count(&txn)
                .await?
        }
        None => 0,
    };
    if recent >= PER_EMAIL || from_ip >= PER_IP {
        return Ok(Outcome::TooMany(PER_EMAIL_HOURS.unsigned_abs() * 3600));
    }
    let row = contact_messages::ActiveModel {
        pid: Set(Uuid::new_v4()),
        name: Set(clean.name),
        email: Set(clean.email),
        phone: Set(clean.phone),
        service: Set(clean.service),
        message: Set(clean.message),
        ip: Set(ip),
        country: Set(country),
        status: Set("new".to_owned()),
        ..Default::default()
    }
    .insert(&txn)
    .await?;
    let today = contact_messages::Entity::find()
        .filter(contact_messages::Column::CreatedAt.gt(Utc::now() - Duration::days(1)))
        .count(&txn)
        .await?;
    txn.commit().await?;
    if today > MAIL_PER_DAY {
        tracing::warn!(
            today,
            "daily contact mail cap reached; message stored, mail skipped"
        );
        return Ok(Outcome::Saved);
    }
    for channel in Channel::ALL {
        if let Err(err) = channel.notify(ctx, row.pid).await {
            tracing::error!(error = %err, ?channel, "contact message channel failed");
        }
    }
    Ok(Outcome::Saved)
}

/// The job behind [`NewJob::contact_message`]: mails the support address. Sends nothing when
/// the message is gone or the company has no address.
///
/// # Errors
///
/// On a database error, or when the mail cannot be sent, so the job runs again.
pub async fn deliver_email(ctx: &AppContext, pid: Uuid) -> Result<()> {
    let Some(message) = contact_messages::Entity::find()
        .filter(contact_messages::Column::Pid.eq(pid))
        .one(&ctx.db)
        .await?
    else {
        return Ok(());
    };
    let to = company_profile::Entity::find().one(&ctx.db).await?;
    let Some(to) = to.map(|row| row.email).filter(|email| is_email(email)) else {
        tracing::warn!("no support address in the company profile; contact mail not sent");
        return Ok(());
    };
    let received = message.created_at.to_utc();
    jobs::without_detail(
        crate::mailers::contact::ContactMailer::send_notice(ctx, &to, &message, received).await,
    )
}

/// Deletes messages older than twelve months, handled or not, and forgets the address of
/// every message older than a week. Logs only the counts.
///
/// # Errors
///
/// On a database error.
pub async fn purge(ctx: &AppContext) -> Result<()> {
    let now = Utc::now();
    let cutoff = now
        .checked_sub_months(chrono::Months::new(KEEP_MONTHS))
        .unwrap_or(now);
    let deleted = contact_messages::Entity::delete_many()
        .filter(contact_messages::Column::CreatedAt.lt(cutoff))
        .exec(&ctx.db)
        .await?
        .rows_affected;
    let cleared = contact_messages::Entity::update_many()
        .col_expr(
            contact_messages::Column::Ip,
            Expr::value(Option::<String>::None),
        )
        .filter(contact_messages::Column::Ip.is_not_null())
        .filter(contact_messages::Column::CreatedAt.lt(now - Duration::days(KEEP_IP_DAYS)))
        .exec(&ctx.db)
        .await?
        .rows_affected;
    tracing::info!(deleted, cleared, "contact messages purged");
    Ok(())
}

pub struct ListQuery<'a> {
    pub status: Option<&'a str>,
    pub page: u64,
    pub size: u64,
}

fn summary(row: &contact_messages::Model) -> Value {
    json!({
        "pid": row.pid,
        "name": row.name,
        "email": row.email,
        "service": row.service,
        "status": row.status,
        "createdAt": row.created_at.to_utc().to_rfc3339(),
    })
}

fn detail(row: &contact_messages::Model) -> Value {
    json!({
        "pid": row.pid,
        "name": row.name,
        "email": row.email,
        "phone": row.phone,
        "service": row.service,
        "message": row.message,
        "country": row.country,
        "status": row.status,
        "createdAt": row.created_at.to_utc().to_rfc3339(),
        "handledAt": row.handled_at.map(|at| at.to_utc().to_rfc3339()),
    })
}

/// # Errors
///
/// On a database error.
pub async fn list(ctx: &AppContext, query: ListQuery<'_>) -> Result<Value> {
    let mut rows = contact_messages::Entity::find();
    if let Some(status) = query.status {
        rows = rows.filter(contact_messages::Column::Status.eq(status));
    }
    let paged = rows
        .order_by_desc(contact_messages::Column::CreatedAt)
        .order_by_desc(contact_messages::Column::Id)
        .paginate(&ctx.db, query.size);
    let total = paged.num_items().await?;
    let items = paged.fetch_page(query.page - 1).await?;
    Ok(json!({
        "items": items.iter().map(summary).collect::<Vec<_>>(),
        "page": query.page,
        "pageSize": query.size,
        "total": total,
    }))
}

async fn find(ctx: &AppContext, pid: Uuid) -> Result<contact_messages::Model> {
    contact_messages::Entity::find()
        .filter(contact_messages::Column::Pid.eq(pid))
        .one(&ctx.db)
        .await?
        .ok_or_else(not_found)
}

/// Opening a message is logged like opening any person's data.
///
/// # Errors
///
/// `not_found`, or a database error.
pub async fn show(ctx: &AppContext, current: &CurrentStaff, pid: Uuid) -> Result<Value> {
    let row = find(ctx, pid).await?;
    activity::record(
        ctx,
        Entry::new(Event::ClientDataViewed, current.into()).about(pid),
    )
    .await?;
    Ok(detail(&row))
}

/// Marks a message handled, once; a second call changes nothing.
///
/// # Errors
///
/// `not_found`, or a database error.
pub async fn mark_handled(ctx: &AppContext, current: &CurrentStaff, pid: Uuid) -> Result<Value> {
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let row = contact_messages::Entity::find()
        .filter(contact_messages::Column::Pid.eq(pid))
        .lock_exclusive()
        .one(&txn)
        .await?
        .ok_or_else(not_found)?;
    let row = if row.status == "handled" {
        row
    } else {
        let mut active = row.into_active_model();
        active.status = Set("handled".to_owned());
        active.handled_by = Set(Some(current.staff.pid));
        active.handled_at = Set(Some(Utc::now().into()));
        let row = active.update(&txn).await?;
        let mut event = crate::billing::Actor {
            staff: Some(&current.staff),
            ip: current.ip.as_deref(),
        }
        .event(HANDLED_ACTION, None);
        event.target = Some(row.pid.to_string());
        audit_logs::Model::record_staff(&txn, event).await?;
        row
    };
    txn.commit().await?;
    Ok(detail(&row))
}
