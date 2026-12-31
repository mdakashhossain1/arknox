//! Messages from the website contact form (`docs/specs/contact-messages.md`).
//!
//! The stored row is the inbox and is always on. Every other way staff hear about a message
//! is a [`Channel`]; a new one is added to [`Channel::ALL`] and nothing else changes.

use axum::http::StatusCode;
use chrono::{Duration, Utc};
use loco_rs::prelude::*;
use sea_orm::{ActiveValue::Set, PaginatorTrait, QueryOrder, QuerySelect, TransactionTrait};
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

/// # Errors
///
/// `invalid_name`, `invalid_email`, `invalid_phone`, `invalid_service` or `invalid_message`.
pub fn clean(input: &Input) -> Result<Clean> {
    let name = clean_name(&input.name).ok_or_else(|| invalid("invalid_name"))?;
    let email = normalize_email(&input.email);
    if !is_email(&email) || email.contains(char::is_control) || email.contains(unseen) {
        return Err(invalid("invalid_email"));
    }
    let phone = input.phone.trim();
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
        phone: phone.to_owned(),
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
    let since = Utc::now() - Duration::hours(PER_EMAIL_HOURS);
    let recent = contact_messages::Entity::find()
        .filter(contact_messages::Column::Email.eq(clean.email.as_str()))
        .filter(contact_messages::Column::CreatedAt.gt(since))
        .count(&ctx.db)
        .await?;
    if recent >= PER_EMAIL {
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
    .insert(&ctx.db)
    .await?;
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
