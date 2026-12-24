//! A client's account on the client page: members, API keys, activity, and the support and
//! suspend actions. Every action needs a reason and is written to the audit log.

use std::collections::HashMap;
use std::result::Result as StdResult;

use axum::{
    extract::{rejection::QueryRejection, Query},
    http::StatusCode,
};
use loco_rs::prelude::*;
use sea_orm::{QueryOrder, QuerySelect, TransactionTrait};
use serde::Deserialize;

use super::{
    audit::{events, sees_money},
    invalid_request, path_pid, reason, refused, Body,
};
use crate::{
    clients,
    dtos::staff::{
        timestamp, ClientAccountResponse, ClientKeyResponse, MemberResponse, OwnerResponse,
        ReasonInput, SuspensionResponse,
    },
    jobs::{self, NewJob},
    models::{
        _entities::{memberships, users},
        api_keys,
        audit_logs::{self, StaffEvent},
        organizations, staff,
    },
    staff_access::{gate, not_found, CurrentStaff, Gate, Permission},
};

/// How many events the activity tab shows.
const ACTIVITY: u64 = 50;

/// The organization, if it has an account; staff-added clients without one have none.
async fn account_of<C: ConnectionTrait>(
    db: &C,
    pid: &str,
    lock: bool,
) -> Result<organizations::Model> {
    let pid = path_pid(pid)?;
    let organization = if lock {
        organizations::Model::lock_by_pid(db, pid).await?
    } else {
        organizations::Model::find_by_pid(db, pid).await?
    }
    .ok_or_else(not_found)?;
    let has_members = memberships::Entity::find()
        .filter(memberships::Column::OrganizationId.eq(organization.id))
        .one(db)
        .await?
        .is_some();
    if has_members {
        Ok(organization)
    } else {
        Err(not_found())
    }
}

async fn members<C: ConnectionTrait>(
    db: &C,
    organization_id: i64,
) -> Result<Vec<(memberships::Model, users::Model)>> {
    let rows = memberships::Entity::find()
        .filter(memberships::Column::OrganizationId.eq(organization_id))
        .order_by_asc(memberships::Column::Id)
        .find_also_related(users::Entity)
        .all(db)
        .await?;
    Ok(rows
        .into_iter()
        .filter_map(|(membership, user)| user.map(|user| (membership, user)))
        .collect())
}

#[derive(sea_orm::FromQueryResult)]
struct LastSignIn {
    user_id: i64,
    at: DateTimeWithTimeZone,
}

#[debug_handler]
async fn show(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let organization = account_of(&ctx.db, &pid, false).await?;
    crate::activity::client_viewed(&ctx, &current, organization.pid).await?;
    let client = clients::show(&ctx.db, organization.pid).await?;
    let people = members(&ctx.db, organization.id).await?;
    let user_ids: Vec<i64> = people.iter().map(|(_, user)| user.id).collect();
    let last_sign_ins: HashMap<i64, DateTimeWithTimeZone> = audit_logs::Entity::find()
        .select_only()
        .column(audit_logs::Column::UserId)
        .column_as(audit_logs::Column::CreatedAt.max(), "at")
        .filter(audit_logs::Column::Action.eq("auth.login"))
        .filter(audit_logs::Column::UserId.is_in(user_ids))
        .group_by(audit_logs::Column::UserId)
        .into_model::<LastSignIn>()
        .all(&ctx.db)
        .await?
        .into_iter()
        .map(|row| (row.user_id, row.at))
        .collect();
    let keys = api_keys::Entity::find()
        .filter(api_keys::Column::OrganizationId.eq(organization.id))
        .order_by_desc(api_keys::Column::Id)
        .all(&ctx.db)
        .await?;
    let suspension = match (
        organization.suspended_at,
        organization.suspension_reason.clone(),
        organization.suspended_by,
    ) {
        (Some(at), Some(reason), Some(by)) => Some(SuspensionResponse {
            reason,
            by: staff::Entity::find_by_id(by)
                .one(&ctx.db)
                .await?
                .map(|person| person.name)
                .unwrap_or_default(),
            at: timestamp(at),
        }),
        _ => None,
    };
    let owner = people
        .iter()
        .find(|(membership, _)| membership.role == "owner")
        .or_else(|| people.first())
        .map(|(_, user)| OwnerResponse {
            name: user.name.clone(),
            email: user.email.clone(),
        })
        .ok_or_else(not_found)?;
    format::json(ClientAccountResponse {
        pid: organization.pid.to_string(),
        name: client.legal_name,
        owner,
        members: people.len() as u64,
        active_keys: keys.iter().filter(|key| key.revoked_at.is_none()).count() as u64,
        created_at: timestamp(organization.created_at),
        status: if organization.is_suspended() {
            "suspended"
        } else {
            "active"
        }
        .to_owned(),
        suspension,
        people: people
            .iter()
            .map(|(membership, user)| MemberResponse {
                pid: user.pid.to_string(),
                name: user.name.clone(),
                email: user.email.clone(),
                role: organizations::Role::parse(&membership.role)
                    .as_str()
                    .to_owned(),
                verified: user.email_verified_at.is_some(),
                last_sign_in_at: last_sign_ins.get(&user.id).copied().map(timestamp),
            })
            .collect(),
        keys: keys
            .iter()
            .map(|key| ClientKeyResponse {
                pid: key.pid.to_string(),
                name: key.name.clone(),
                prefix: key.prefix.clone(),
                created_at: timestamp(key.created_at),
                last_used_at: key.last_used_at.map(timestamp),
                revoked_at: key.revoked_at.map(timestamp),
            })
            .collect(),
    })
}

#[derive(Deserialize)]
struct ActivityParams {
    scope: Option<String>,
}

/// Every role sees a client's own activity, whatever their audit log scope, but money only
/// with the billing permission.
#[debug_handler]
async fn activity(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    query: StdResult<Query<ActivityParams>, QueryRejection>,
) -> Result<Response> {
    let Query(params) = query.map_err(|_| invalid_request())?;
    let organization = account_of(&ctx.db, &pid, false).await?;
    crate::activity::client_viewed(&ctx, &current, organization.pid).await?;
    let mut find = audit_logs::Entity::find();
    find = match params.scope.as_deref() {
        None | Some("organization") => {
            find.filter(audit_logs::Column::OrganizationId.eq(organization.id))
        }
        // Sign-ins belong to the person, so they are listed apart.
        Some("sign_ins") => {
            let user_ids: Vec<i64> = members(&ctx.db, organization.id)
                .await?
                .into_iter()
                .map(|(_, user)| user.id)
                .collect();
            find.filter(audit_logs::Column::ActorPid.is_null())
                .filter(audit_logs::Column::UserId.is_in(user_ids))
                .filter(audit_logs::Column::Action.is_in(["auth.login", "auth.login_failed"]))
        }
        Some(_) => return Err(invalid_request()),
    };
    if !sees_money(&current) {
        find = find.filter(audit_logs::not_billing());
    }
    let rows = find
        .order_by_desc(audit_logs::Column::CreatedAt)
        .order_by_desc(audit_logs::Column::Pid)
        .limit(ACTIVITY)
        .all(&ctx.db)
        .await?;
    format::json(events(&ctx, rows).await?)
}

async fn set_suspension(
    current: &CurrentStaff,
    ctx: &AppContext,
    pid: &str,
    input: &ReasonInput,
    suspend: bool,
) -> Result<Response> {
    let reason = reason(&input.reason)?;
    let txn = ctx.db.begin().await?;
    let organization = account_of(&txn, pid, true).await?;
    let organization_id = organization.id;
    let by = suspend.then_some((current.staff.id, reason));
    if organization.set_suspension(&txn, by).await?.is_none() {
        return Err(refused(StatusCode::CONFLICT, "stale"));
    }
    audit_logs::Model::record_staff(
        &txn,
        StaffEvent {
            actor: Some(&current.staff),
            action: if suspend {
                "organization_suspended"
            } else {
                "organization_unsuspended"
            },
            reason: Some(reason.to_owned()),
            ip: current.ip.clone(),
            organization_id: Some(organization_id),
            ..StaffEvent::default()
        },
    )
    .await?;
    txn.commit().await?;
    format::json(())
}

#[debug_handler]
async fn suspend(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    Body(input): Body<ReasonInput>,
) -> Result<Response> {
    set_suspension(&current, &ctx, &pid, &input, true).await
}

#[debug_handler]
async fn unsuspend(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    Body(input): Body<ReasonInput>,
) -> Result<Response> {
    set_suspension(&current, &ctx, &pid, &input, false).await
}

#[debug_handler]
async fn revoke_key(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path((pid, key_pid)): Path<(String, String)>,
    Body(input): Body<ReasonInput>,
) -> Result<Response> {
    let reason = reason(&input.reason)?;
    let key_pid = path_pid(&key_pid)?;
    let txn = ctx.db.begin().await?;
    let organization = account_of(&txn, &pid, true).await?;
    let key = api_keys::Entity::find()
        .filter(api_keys::Column::OrganizationId.eq(organization.id))
        .filter(api_keys::Column::Pid.eq(key_pid))
        .one(&txn)
        .await?
        .ok_or_else(not_found)?;
    if key.revoked_at.is_some() {
        return Err(refused(StatusCode::CONFLICT, "already_revoked"));
    }
    api_keys::Model::revoke(&txn, organization.id, key.pid).await?;
    audit_logs::Model::record_staff(
        &txn,
        StaffEvent {
            actor: Some(&current.staff),
            action: "key_revoked",
            target: Some(key.prefix.clone()),
            reason: Some(reason.to_owned()),
            ip: current.ip.clone(),
            organization_id: Some(organization.id),
            ..StaffEvent::default()
        },
    )
    .await?;
    txn.commit().await?;
    format::json(())
}

/// Which customer mail staff send again.
#[derive(Clone, Copy)]
enum Mail {
    Verification,
    PasswordReset,
}

async fn send_member_mail(
    current: &CurrentStaff,
    ctx: &AppContext,
    pid: &str,
    member: &str,
    input: &ReasonInput,
    mail: Mail,
) -> Result<Response> {
    let reason = reason(&input.reason)?;
    let member = path_pid(member)?;
    let txn = ctx.db.begin().await?;
    let organization = account_of(&txn, pid, true).await?;
    let user = members(&txn, organization.id)
        .await?
        .into_iter()
        .map(|(_, user)| user)
        .find(|user| user.pid == member)
        .ok_or_else(not_found)?;
    let (job, action) = match mail {
        Mail::Verification => {
            if user.email_verified_at.is_some() {
                return Err(refused(StatusCode::CONFLICT, "stale"));
            }
            let user = user
                .into_active_model()
                .set_email_verification_sent(&txn)
                .await?;
            (NewJob::account_verify(user.pid), "verification_resent")
        }
        Mail::PasswordReset => {
            let user = user
                .into_active_model()
                .set_forgot_password_sent(&txn)
                .await?;
            (NewJob::account_reset(user.pid), "password_reset_sent")
        }
    };
    let job = jobs::enqueue_replacing(&txn, job).await?;
    audit_logs::Model::record_staff(
        &txn,
        StaffEvent {
            actor: Some(&current.staff),
            action,
            // The public id, not the address: this log outlives the account.
            target: Some(member.to_string()),
            reason: Some(reason.to_owned()),
            ip: current.ip.clone(),
            organization_id: Some(organization.id),
            ..StaffEvent::default()
        },
    )
    .await?;
    txn.commit().await?;
    jobs::dispatch_soon(ctx, job).await;
    format::json(())
}

#[debug_handler]
async fn resend_verification(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path((pid, member)): Path<(String, String)>,
    Body(input): Body<ReasonInput>,
) -> Result<Response> {
    send_member_mail(&current, &ctx, &pid, &member, &input, Mail::Verification).await
}

#[debug_handler]
async fn send_password_reset(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path((pid, member)): Path<(String, String)>,
    Body(input): Body<ReasonInput>,
) -> Result<Response> {
    send_member_mail(&current, &ctx, &pid, &member, &input, Mail::PasswordReset).await
}

#[must_use]
pub fn routes(ctx: &AppContext) -> Routes {
    let view = |route| gate(ctx, Gate::Allowed(Permission::ViewCustomers), route);
    let support = |route| gate(ctx, Gate::Allowed(Permission::SupportActions), route);
    let owner = |route| gate(ctx, Gate::Allowed(Permission::Suspend), route);
    Routes::new()
        .prefix("/api/v1/admin/clients")
        .add("/{pid}/account", view(get(show)))
        .add("/{pid}/activity", view(get(activity)))
        .add("/{pid}/suspend", owner(post(suspend)))
        .add("/{pid}/unsuspend", owner(post(unsuspend)))
        .add("/{pid}/keys/{key}/revoke", support(post(revoke_key)))
        .add(
            "/{pid}/members/{member}/verification",
            support(post(resend_verification)),
        )
        .add(
            "/{pid}/members/{member}/password-reset",
            support(post(send_password_reset)),
        )
}
