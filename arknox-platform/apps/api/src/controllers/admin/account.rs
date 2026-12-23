//! What a signed-in staff member may do with their own sign-in.

use axum::http::StatusCode;
use loco_rs::{
    auth::{session::Session, session_store},
    prelude::*,
};
use sea_orm::TransactionTrait;
use serde::Deserialize;
use serde_json::json;

use super::{refused, staff_name, weak_password, Body};
use crate::{
    dtos::staff::{timestamp, AccountResponse, BackupCodesResponse, SessionResponse},
    identity::{check_password, hash_new_password},
    models::{
        audit_logs::{self, StaffEvent},
        staff::{is_weak_password, ATTEMPT_LIMIT},
        staff_backup_codes, staff_sessions,
    },
    staff_access::{gate, keys, step_up, CurrentStaff, Gate, SESSION_KEY},
};

#[derive(Deserialize)]
struct NameParams {
    name: String,
}

#[derive(Deserialize)]
struct PasswordParams {
    current: String,
    next: String,
}

#[derive(Deserialize)]
struct CodeParams {
    code: String,
}

fn event<'a>(current: &'a CurrentStaff, action: &'a str) -> StaffEvent<'a> {
    StaffEvent {
        actor: Some(&current.staff),
        action,
        ip: current.ip.clone(),
        ..Default::default()
    }
}

#[debug_handler(state = AppContext)]
async fn account(current: CurrentStaff, State(ctx): State<AppContext>) -> Result<Response> {
    let person = &current.staff;
    format::json(AccountResponse {
        backup_codes_left: staff_backup_codes::Model::count_unused(&ctx.db, person.id).await?,
        password_changed_at: timestamp(person.password_changed_at.unwrap_or(person.invited_at)),
        authenticator_since: timestamp(person.totp_confirmed_at.unwrap_or(person.invited_at)),
    })
}

#[debug_handler]
async fn rename(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Body(params): Body<NameParams>,
) -> Result<Response> {
    let name = staff_name(&params.name)?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let person = current.staff.rename(&txn, &name).await?;
    audit_logs::Model::record_staff(&txn, event(&current, "profile_updated")).await?;
    txn.commit().await?;
    format::json(SessionResponse::new(&person, &current.session))
}

#[debug_handler]
async fn change_password(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    session: Session,
    Body(params): Body<PasswordParams>,
) -> Result<Response> {
    let person = &current.staff;
    let Some(attempt) = person.claim_password_attempt(&ctx.db).await? else {
        return Err(refused(StatusCode::TOO_MANY_REQUESTS, "too_many_attempts"));
    };
    if !check_password(params.current.clone(), person.password_hash.clone()).await? {
        if attempt == ATTEMPT_LIMIT {
            audit_logs::Model::record_staff(&ctx.db, event(&current, "account_locked")).await?;
        }
        return Err(refused(StatusCode::BAD_REQUEST, "wrong_password"));
    }
    person.clear_password_attempts(&ctx.db).await?;
    if params.next == params.current {
        return Err(refused(StatusCode::BAD_REQUEST, "same_password"));
    }
    if is_weak_password(&params.next, &person.name, &person.email).await? {
        return Err(weak_password());
    }
    let password_hash = hash_new_password(params.next).await?;

    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let person = &current.staff;
    person.change_password(&txn, password_hash).await?;
    staff_sessions::Model::revoke_all(&txn, person.id, Some(current.session.id)).await?;
    audit_logs::Model::record_staff(&txn, event(&current, "password_changed")).await?;
    txn.commit().await?;

    let pid = person.pid.to_string();
    session_store::sign_out_everywhere(&ctx, &pid).await?;
    let session = session
        .renew()
        .set_user_id(pid)
        .insert(SESSION_KEY, &current.session.pid)?;
    Ok((session, format::json(json!({}))?).into_response())
}

#[debug_handler]
async fn check_code(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Body(params): Body<CodeParams>,
) -> Result<Response> {
    step_up(&ctx, &current, &params.code).await?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    current.session.allow_reauthentication(&txn).await?;
    txn.commit().await?;
    format::json(json!({}))
}

#[debug_handler]
async fn replace_backup_codes(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Body(params): Body<CodeParams>,
) -> Result<Response> {
    step_up(&ctx, &current, &params.code).await?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let backup_codes =
        staff_backup_codes::Model::replace_all(&txn, &keys(&ctx)?, current.staff.id).await?;
    audit_logs::Model::record_staff(&txn, event(&current, "backup_codes_replaced")).await?;
    txn.commit().await?;
    format::json(BackupCodesResponse { backup_codes })
}

#[must_use]
pub fn routes(ctx: &AppContext) -> Routes {
    let own = |route| gate(ctx, Gate::SignedIn, route);
    Routes::new()
        .prefix("/api/v1/admin/account")
        .add("", own(get(account).patch(rename)))
        .add("/password", own(post(change_password)))
        .add("/check-code", own(post(check_code)))
        .add("/backup-codes", own(post(replace_backup_codes)))
}
