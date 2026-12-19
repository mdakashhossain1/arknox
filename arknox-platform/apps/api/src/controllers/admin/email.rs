//! Admin > Settings > Email: connections, senders and what is sent from where.
//! Every change asks for a fresh authenticator code and is written to the audit log.

use std::collections::BTreeMap;

use axum::http::StatusCode;
use chrono::{Duration, Utc};
use loco_rs::{mailer::Args, prelude::*};
use sea_orm::{ActiveValue::Set, DatabaseTransaction, TransactionTrait};
use serde_json::json;
use uuid::Uuid;

use super::{actor, invalid_request, path_pid, refused, Body};
use crate::{
    dtos::email::{
        CodeInput, MailConnectionInput, MailPurposesInput, MailSenderInput, MailSettingsResponse,
    },
    email::{self, allows_local_servers, is_local_host, Encryption, MailState, Purpose},
    identity::normalize_email,
    initializers::rate_limit,
    mailers::email::test_template,
    models::{audit_logs, mail_connections, mail_purposes, mail_senders, staff::is_email},
    staff_access::{gate, keys, step_up, CurrentStaff, Gate, Permission},
};

const NAME_LIMIT: usize = 100;
const HOST_LIMIT: usize = 253;
const PASSWORD_LIMIT: usize = 1000;
/// Test sends one staff member may make in the window, on top of the per-client limit.
const TEST_LIMIT: u64 = 10;
const TEST_WINDOW_MINUTES: i64 = 10;

/// Trimmed, not empty, within `limit` characters and free of control characters, so it
/// cannot add a header line to a mail.
fn text(value: &str, limit: usize) -> Option<String> {
    let value = value.trim();
    let length = value.chars().count();
    ((1..=limit).contains(&length) && !value.chars().any(char::is_control))
        .then(|| value.to_owned())
}

fn address(value: &str) -> Option<String> {
    let value = normalize_email(value);
    is_email(&value).then_some(value)
}

fn host(value: &str) -> Option<String> {
    let value = value.trim().to_lowercase();
    let name_like = |host: &str| {
        host.split('.').all(|label| {
            (1..=63).contains(&label.len())
                && label
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-')
                && !label.starts_with('-')
                && !label.ends_with('-')
        })
    };
    let ok = value.len() <= HOST_LIMIT
        && (value.parse::<std::net::IpAddr>().is_ok() || name_like(&value));
    ok.then_some(value)
}

fn conflict(code: &str) -> Error {
    refused(StatusCode::CONFLICT, code)
}

/// A sender or connection removed meanwhile. Not `not_found`, which the admin app
/// reads as a session that has ended.
fn removed() -> Error {
    conflict("already_removed")
}

/// Refuses a request that would fail anyway before its code is spent. The same check
/// runs again under the lock.
async fn precheck(ctx: &AppContext, check: impl FnOnce(&MailState) -> Result<()>) -> Result<()> {
    check(&MailState::load(&ctx.db).await?)
}

/// Checks the rules against the rows as they now stand in the transaction.
async fn enforce_rules(txn: &DatabaseTransaction) -> Result<MailState> {
    let state = MailState::load(txn).await?;
    match state.problem() {
        Some("invalid_request") => Err(invalid_request()),
        Some(code) => Err(conflict(code)),
        None => Ok(state),
    }
}

async fn record(txn: &DatabaseTransaction, current: &CurrentStaff, what: &str) -> Result<()> {
    let mut event = actor(current).event("settings_updated", None);
    event.target = Some(format!("email: {what}"));
    audit_logs::Model::record_staff(txn, event).await?;
    Ok(())
}

#[debug_handler(state = AppContext)]
async fn show(_current: CurrentStaff, State(ctx): State<AppContext>) -> Result<Response> {
    let state = MailState::load(&ctx.db).await?;
    format::json(MailSettingsResponse::new(&state))
}

struct SenderFields {
    from_name: String,
    from_address: String,
    reply_to: Option<String>,
    connection: Uuid,
    on: bool,
}

fn sender_fields(input: &MailSenderInput) -> Result<SenderFields> {
    let reply_to = match input.reply_to.trim() {
        "" => None,
        value => Some(address(value).ok_or_else(invalid_request)?),
    };
    Ok(SenderFields {
        from_name: text(&input.from_name, NAME_LIMIT).ok_or_else(invalid_request)?,
        from_address: address(&input.from_address).ok_or_else(invalid_request)?,
        reply_to,
        connection: Uuid::parse_str(&input.connection).map_err(|_| invalid_request())?,
        on: input.on,
    })
}

/// The connection a sender names must exist; a body that names a missing one is
/// refused as invalid rather than as a missing page.
fn connection_of(state: &MailState, pid: Uuid) -> Result<i64> {
    state
        .connections
        .iter()
        .find(|row| row.pid == pid)
        .map(|row| row.id)
        .ok_or_else(invalid_request)
}

#[debug_handler]
async fn add_sender(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Body(input): Body<MailSenderInput>,
) -> Result<Response> {
    let fields = sender_fields(&input)?;
    step_up(&ctx, &current, &input.code).await?;

    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let state = MailState::lock(&txn).await?;
    let connection_id = connection_of(&state, fields.connection)?;
    let first = state.senders.is_empty();
    // The first sender is the default, and the default stays on.
    if first && !fields.on {
        return Err(conflict("sender_must_stay_on"));
    }
    let now = Utc::now().into();
    mail_senders::ActiveModel {
        pid: Set(Uuid::new_v4()),
        from_name: Set(fields.from_name),
        from_address: Set(fields.from_address.clone()),
        reply_to: Set(fields.reply_to),
        connection_id: Set(connection_id),
        is_default: Set(first),
        enabled: Set(fields.on),
        created_at: Set(now),
        updated_at: Set(now),
        ..Default::default()
    }
    .insert(&txn)
    .await?;
    enforce_rules(&txn).await?;
    record(
        &txn,
        &current,
        &format!("sender {} added", fields.from_address),
    )
    .await?;
    txn.commit().await?;
    format::json(json!({}))
}

#[debug_handler]
async fn update_sender(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    Body(input): Body<MailSenderInput>,
) -> Result<Response> {
    let pid = path_pid(&pid)?;
    let fields = sender_fields(&input)?;
    step_up(&ctx, &current, &input.code).await?;

    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let state = MailState::lock(&txn).await?;
    let sender = state
        .senders
        .iter()
        .find(|row| row.pid == pid)
        .ok_or_else(removed)?;
    let connection_id = connection_of(&state, fields.connection)?;
    let mut row = sender.clone().into_active_model();
    row.from_name = Set(fields.from_name);
    row.from_address = Set(fields.from_address.clone());
    row.reply_to = Set(fields.reply_to);
    row.connection_id = Set(connection_id);
    row.enabled = Set(fields.on);
    row.updated_at = Set(Utc::now().into());
    // The table refuses an off default, so this case gets its rule's own answer.
    if sender.is_default && !fields.on {
        return Err(conflict("sender_must_stay_on"));
    }
    row.update(&txn).await?;
    enforce_rules(&txn).await?;
    record(
        &txn,
        &current,
        &format!("sender {} updated", fields.from_address),
    )
    .await?;
    txn.commit().await?;
    format::json(json!({}))
}

#[debug_handler]
async fn make_default(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    Body(input): Body<CodeInput>,
) -> Result<Response> {
    let pid = path_pid(&pid)?;
    precheck(&ctx, |state| {
        let sender = state
            .senders
            .iter()
            .find(|row| row.pid == pid)
            .ok_or_else(removed)?;
        if sender.enabled {
            Ok(())
        } else {
            Err(conflict("sender_must_stay_on"))
        }
    })
    .await?;
    step_up(&ctx, &current, &input.code).await?;

    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let state = MailState::lock(&txn).await?;
    let sender = state
        .senders
        .iter()
        .find(|row| row.pid == pid)
        .ok_or_else(removed)?;
    if !sender.enabled {
        return Err(conflict("sender_must_stay_on"));
    }
    let now = Utc::now().into();
    if let Some(previous) = state.default_sender().filter(|row| row.id != sender.id) {
        let mut row = previous.clone().into_active_model();
        row.is_default = Set(false);
        row.updated_at = Set(now);
        row.update(&txn).await?;
    }
    let mut row = sender.clone().into_active_model();
    row.is_default = Set(true);
    row.updated_at = Set(now);
    row.update(&txn).await?;
    enforce_rules(&txn).await?;
    record(
        &txn,
        &current,
        &format!("default sender {}", sender.from_address),
    )
    .await?;
    txn.commit().await?;
    format::json(json!({}))
}

#[debug_handler]
async fn remove_sender(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    Body(input): Body<CodeInput>,
) -> Result<Response> {
    let pid = path_pid(&pid)?;
    precheck(&ctx, |state| {
        let sender = state
            .senders
            .iter()
            .find(|row| row.pid == pid)
            .ok_or_else(removed)?;
        if state.sender_in_use(sender) {
            Err(conflict("sender_in_use"))
        } else {
            Ok(())
        }
    })
    .await?;
    step_up(&ctx, &current, &input.code).await?;

    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let state = MailState::lock(&txn).await?;
    let sender = state
        .senders
        .iter()
        .find(|row| row.pid == pid)
        .ok_or_else(removed)?;
    if state.sender_in_use(sender) {
        return Err(conflict("sender_in_use"));
    }
    mail_senders::Entity::delete_by_id(sender.id)
        .exec(&txn)
        .await?;
    enforce_rules(&txn).await?;
    record(
        &txn,
        &current,
        &format!("sender {} removed", sender.from_address),
    )
    .await?;
    txn.commit().await?;
    format::json(json!({}))
}

struct ConnectionFields {
    name: String,
    host: String,
    port: i32,
    encryption: Encryption,
    username: String,
    password: Option<String>,
}

impl ConnectionFields {
    /// Whether the stored password would now be sent somewhere else.
    fn moves(&self, row: &mail_connections::Model) -> bool {
        self.host != row.host
            || self.port != row.port
            || self.username != row.username
            || self.encryption.as_str() != row.encryption
    }
}

fn connection_fields(ctx: &AppContext, input: &MailConnectionInput) -> Result<ConnectionFields> {
    let host = host(&input.host).ok_or_else(invalid_request)?;
    let encryption = Encryption::parse(&input.encryption).ok_or_else(invalid_request)?;
    let local = is_local_host(&host);
    // A local test server is for development and tests only, and only it may skip
    // encryption.
    let allowed = if allows_local_servers(&ctx.environment) {
        local || encryption != Encryption::None
    } else {
        !local && encryption != Encryption::None
    };
    if !allowed {
        return Err(invalid_request());
    }
    let password = match &input.password {
        None => None,
        Some(value) if value.is_empty() => None,
        Some(value)
            if value.chars().count() <= PASSWORD_LIMIT && !value.contains(['\r', '\n', '\0']) =>
        {
            Some(value.clone())
        }
        Some(_) => return Err(invalid_request()),
    };
    Ok(ConnectionFields {
        name: text(&input.name, NAME_LIMIT).ok_or_else(invalid_request)?,
        host,
        port: i32::try_from(input.port)
            .ok()
            .filter(|port| (1..=65_535).contains(port))
            .ok_or_else(invalid_request)?,
        encryption,
        username: text(&input.username, HOST_LIMIT).ok_or_else(invalid_request)?,
        password,
    })
}

fn password_required() -> Error {
    refused(StatusCode::BAD_REQUEST, "password_required")
}

#[debug_handler]
async fn add_connection(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Body(input): Body<MailConnectionInput>,
) -> Result<Response> {
    let fields = connection_fields(&ctx, &input)?;
    let password = fields.password.clone().ok_or_else(password_required)?;
    let keys = keys(&ctx)?;
    step_up(&ctx, &current, &input.code).await?;

    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    MailState::lock(&txn).await?;
    let pid = Uuid::new_v4();
    let now = Utc::now().into();
    mail_connections::ActiveModel {
        pid: Set(pid),
        name: Set(fields.name.clone()),
        host: Set(fields.host),
        port: Set(fields.port),
        encryption: Set(fields.encryption.as_str().to_owned()),
        username: Set(fields.username),
        password_secret: Set(keys.encrypt(
            password.as_bytes(),
            &mail_connections::password_context(pid),
        )),
        password_updated_at: Set(now),
        created_at: Set(now),
        updated_at: Set(now),
        ..Default::default()
    }
    .insert(&txn)
    .await?;
    record(&txn, &current, &format!("connection {} added", fields.name)).await?;
    txn.commit().await?;
    format::json(json!({}))
}

#[debug_handler]
async fn update_connection(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    Body(input): Body<MailConnectionInput>,
) -> Result<Response> {
    let pid = path_pid(&pid)?;
    let fields = connection_fields(&ctx, &input)?;
    let keys = keys(&ctx)?;
    step_up(&ctx, &current, &input.code).await?;

    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    MailState::lock(&txn).await?;
    let stored = mail_connections::Model::lock_by_pid(&txn, pid)
        .await?
        .ok_or_else(removed)?;
    let moves = fields.moves(&stored);
    if moves && fields.password.is_none() {
        return Err(password_required());
    }
    let now = Utc::now().into();
    let mut row = stored.into_active_model();
    row.name = Set(fields.name.clone());
    row.host = Set(fields.host);
    row.port = Set(fields.port);
    row.encryption = Set(fields.encryption.as_str().to_owned());
    row.username = Set(fields.username);
    if let Some(password) = &fields.password {
        row.password_secret = Set(keys.encrypt(
            password.as_bytes(),
            &mail_connections::password_context(pid),
        ));
        row.password_updated_at = Set(now);
    }
    if moves || fields.password.is_some() {
        // The last result was about the old login.
        row.last_send_at = Set(None);
        row.last_send_ok = Set(None);
    }
    row.updated_at = Set(now);
    row.update(&txn).await?;
    record(
        &txn,
        &current,
        &format!("connection {} updated", fields.name),
    )
    .await?;
    txn.commit().await?;
    format::json(json!({}))
}

#[debug_handler]
async fn remove_connection(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    Body(input): Body<CodeInput>,
) -> Result<Response> {
    let pid = path_pid(&pid)?;
    precheck(&ctx, |state| {
        let connection = state
            .connections
            .iter()
            .find(|row| row.pid == pid)
            .ok_or_else(removed)?;
        if state.connection_in_use(connection) {
            Err(conflict("connection_in_use"))
        } else {
            Ok(())
        }
    })
    .await?;
    step_up(&ctx, &current, &input.code).await?;

    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let state = MailState::lock(&txn).await?;
    let connection = state
        .connections
        .iter()
        .find(|row| row.pid == pid)
        .ok_or_else(removed)?;
    if state.connection_in_use(connection) {
        return Err(conflict("connection_in_use"));
    }
    mail_connections::Entity::delete_by_id(connection.id)
        .exec(&txn)
        .await?;
    record(
        &txn,
        &current,
        &format!("connection {} removed", connection.name),
    )
    .await?;
    txn.commit().await?;
    format::json(json!({}))
}

fn assignments(state: &MailState, input: &BTreeMap<String, String>) -> Result<Vec<(Purpose, i64)>> {
    input
        .iter()
        .map(|(purpose, pid)| {
            let purpose = Purpose::parse(purpose).ok_or_else(invalid_request)?;
            let pid = Uuid::parse_str(pid).map_err(|_| invalid_request())?;
            let sender = state
                .senders
                .iter()
                .find(|row| row.pid == pid)
                .ok_or_else(invalid_request)?;
            Ok((purpose, sender.id))
        })
        .collect()
}

#[debug_handler]
async fn save_purposes(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Body(input): Body<MailPurposesInput>,
) -> Result<Response> {
    if input
        .purposes
        .keys()
        .any(|key| Purpose::parse(key).is_none())
    {
        return Err(invalid_request());
    }
    step_up(&ctx, &current, &input.code).await?;

    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let state = MailState::lock(&txn).await?;
    let chosen = assignments(&state, &input.purposes)?;
    mail_purposes::Entity::delete_many().exec(&txn).await?;
    let now = Utc::now().into();
    for (purpose, sender_id) in chosen {
        mail_purposes::ActiveModel {
            purpose: Set(purpose.as_str().to_owned()),
            sender_id: Set(sender_id),
            created_at: Set(now),
            updated_at: Set(now),
        }
        .insert(&txn)
        .await?;
    }
    enforce_rules(&txn).await?;
    record(&txn, &current, "what is sent from where updated").await?;
    txn.commit().await?;
    format::json(json!({}))
}

/// Sends a test through a sender, on or off, to the signed-in staff member's own
/// address, which comes from the session and never from the request.
#[debug_handler(state = AppContext)]
async fn test_sender(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let pid = path_pid(&pid)?;
    let since = Utc::now() - Duration::minutes(TEST_WINDOW_MINUTES);
    if audit_logs::Model::count_staff_since(&ctx.db, current.staff.id, "test_email_sent", since)
        .await?
        >= TEST_LIMIT
    {
        return Err(refused(StatusCode::TOO_MANY_REQUESTS, "too_many_attempts"));
    }
    let sender = mail_senders::Model::find_by_pid(&ctx.db, pid)
        .await?
        .ok_or_else(removed)?;
    let connection = mail_connections::Entity::find_by_id(sender.connection_id)
        .one(&ctx.db)
        .await?
        .ok_or_else(removed)?;
    let to = current.staff.email.clone();
    let args = Args {
        to: to.clone(),
        locals: json!({ "fromAddress": sender.from_address, "connection": connection.name }),
        ..Default::default()
    };
    if email::send_through(&ctx, &sender, &connection, test_template(), args)
        .await
        .is_err()
    {
        return Err(refused(StatusCode::BAD_GATEWAY, "send_failed"));
    }
    let mut event = actor(&current).event("test_email_sent", None);
    event.target = Some(to);
    audit_logs::Model::record_staff(&ctx.db, event).await?;
    format::json(json!({}))
}

/// The test send opens a connection to a mail server, so it is limited per client.
#[must_use]
pub fn test_routes(ctx: &AppContext) -> Routes {
    let settings = |route| gate(ctx, Gate::Allowed(Permission::ManageSettings), route);
    rate_limit::apply_coded(
        ctx,
        Routes::new()
            .prefix("/api/v1/admin/settings/email")
            .add("/senders/{pid}/test", settings(post(test_sender))),
    )
}

#[must_use]
pub fn routes(ctx: &AppContext) -> Routes {
    let settings = |route| gate(ctx, Gate::Allowed(Permission::ManageSettings), route);
    Routes::new()
        .prefix("/api/v1/admin/settings/email")
        .add("", settings(get(show)))
        .add("/senders", settings(post(add_sender)))
        .add("/senders/{pid}", settings(patch(update_sender)))
        .add("/senders/{pid}/default", settings(post(make_default)))
        .add("/senders/{pid}/delete", settings(post(remove_sender)))
        .add("/connections", settings(post(add_connection)))
        .add("/connections/{pid}", settings(patch(update_connection)))
        .add(
            "/connections/{pid}/delete",
            settings(post(remove_connection)),
        )
        .add("/purposes", settings(put(save_purposes)))
}
