use axum::http::StatusCode;
use loco_rs::{auth::session_store, prelude::*};
use sea_orm::TransactionTrait;
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use super::{invalid_request, refused, Body};
use crate::{
    dtos::staff::StaffResponse,
    identity::normalize_email,
    jobs::{self, NewJob},
    models::{
        audit_logs::{self, StaffEvent},
        staff::{self, is_email, Status},
        staff_sessions,
    },
    staff_access::{gate, not_found, step_up, CurrentStaff, Gate, Permission, Role},
};

#[derive(Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Kind {
    Role,
    ResetTwoFactor,
    Disable,
    Enable,
    ResendInvite,
    CancelInvite,
}

impl Kind {
    const fn action(self) -> &'static str {
        match self {
            Self::Role => "staff_role_changed",
            Self::ResetTwoFactor => "staff_two_factor_reset",
            Self::Disable => "staff_disabled",
            Self::Enable => "staff_enabled",
            Self::ResendInvite => "invite_resent",
            Self::CancelInvite => "invite_cancelled",
        }
    }

    fn applies_to(self, status: Status) -> bool {
        match self {
            Self::Role => true,
            Self::ResetTwoFactor | Self::Disable => status == Status::Active,
            Self::Enable => status == Status::Disabled,
            Self::ResendInvite | Self::CancelInvite => status == Status::Invited,
        }
    }
}

#[derive(Deserialize)]
struct ChangeParams {
    kind: Kind,
    role: Option<String>,
    reason: String,
    code: String,
}

#[derive(Deserialize)]
struct InviteParams {
    email: String,
    role: String,
    code: String,
}

fn already_invited() -> Error {
    refused(StatusCode::CONFLICT, "already_invited")
}

/// Hands over a committed link mail job. The job stays queued when this fails, but
/// the person is told now so they can resend it.
async fn mail_link(ctx: &AppContext, job: Uuid) -> Result<()> {
    jobs::dispatch(ctx, job).await.map_err(|err| {
        tracing::error!(error = %err, job = %job, "could not send a staff link");
        refused(StatusCode::BAD_GATEWAY, "email_failed")
    })
}

#[debug_handler]
async fn invite(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Body(params): Body<InviteParams>,
) -> Result<Response> {
    let email = normalize_email(&params.email);
    let Some(role) = Role::parse(&params.role).filter(|_| is_email(&email)) else {
        return Err(invalid_request());
    };
    step_up(&ctx, &current, &params.code).await?;

    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let person = match staff::Model::invite(&txn, &email, role).await {
        Ok(person) => person,
        Err(ModelError::EntityAlreadyExists) => return Err(already_invited()),
        Err(err) => return Err(err.into()),
    };
    let event = StaffEvent {
        actor: Some(&current.staff),
        action: "staff_invited",
        target: Some(email.clone()),
        ip: current.ip.clone(),
        ..Default::default()
    };
    audit_logs::Model::record_staff(&txn, event).await?;
    let job = jobs::enqueue_replacing(&txn, NewJob::staff_link(person.pid)).await?;
    txn.commit().await?;
    mail_link(&ctx, job).await?;
    format::json(json!({}))
}

#[debug_handler(state = AppContext)]
async fn list(_current: CurrentStaff, State(ctx): State<AppContext>) -> Result<Response> {
    let people = staff::Model::list(&ctx.db).await?;
    format::json(people.iter().map(StaffResponse::new).collect::<Vec<_>>())
}

#[debug_handler]
async fn change(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    Body(params): Body<ChangeParams>,
) -> Result<Response> {
    let pid = Uuid::parse_str(&pid).map_err(|_| not_found())?;
    let kind = params.kind;
    let reason = params.reason.trim();
    let role = params.role.as_deref().and_then(Role::parse);
    if !(3..=500).contains(&reason.chars().count()) || (kind == Kind::Role && role.is_none()) {
        return Err(invalid_request());
    }
    step_up(&ctx, &current, &params.code).await?;

    let txn = ctx.db.begin().await?;
    let owners = staff::Model::lock_working_owners(&txn).await?;
    let current = current.lock(&txn).await?;
    let person = staff::Model::lock_by_pid(&txn, pid)
        .await?
        .ok_or_else(not_found)?;
    let myself = person.id == current.staff.id;
    if myself && matches!(kind, Kind::Disable | Kind::ResetTwoFactor) {
        return Err(refused(StatusCode::CONFLICT, "not_yourself"));
    }
    let stays_owner = match kind {
        Kind::Role => role == Some(Role::Owner),
        Kind::Disable | Kind::ResetTwoFactor => false,
        Kind::Enable | Kind::ResendInvite | Kind::CancelInvite => true,
    };
    if !stays_owner && owners == [person.id] {
        return Err(refused(StatusCode::CONFLICT, "last_owner"));
    }
    if !kind.applies_to(person.status()) {
        return Err(invalid_request());
    }

    let (email, person_pid) = (person.email.clone(), person.pid);
    let mut send_link = false;
    match kind {
        Kind::Role => {
            let role = role.ok_or_else(invalid_request)?;
            person.set_role(&txn, role).await?;
            staff_sessions::Model::revoke_all(&txn, person.id, None).await?;
        }
        Kind::Disable => {
            person.set_disabled(&txn, true).await?;
            staff_sessions::Model::revoke_all(&txn, person.id, None).await?;
        }
        Kind::Enable => person.set_disabled(&txn, false).await?,
        Kind::ResetTwoFactor | Kind::ResendInvite => {
            person.reset_sign_in(&txn).await?;
            send_link = true;
        }
        Kind::CancelInvite => person.remove(&txn).await?,
    }
    let event = StaffEvent {
        actor: Some(&current.staff),
        action: kind.action(),
        target: Some(email.clone()),
        reason: Some(reason.to_owned()),
        ip: current.ip.clone(),
        ..Default::default()
    };
    audit_logs::Model::record_staff(&txn, event).await?;
    let link_job = if send_link {
        Some(jobs::enqueue_replacing(&txn, NewJob::staff_link(person_pid)).await?)
    } else {
        None
    };
    txn.commit().await?;

    if kind != Kind::Enable {
        session_store::sign_out_everywhere(&ctx, &person_pid.to_string()).await?;
    }
    if let Some(job) = link_job {
        mail_link(&ctx, job).await?;
    }
    format::json(json!({}))
}

#[must_use]
pub fn routes(ctx: &AppContext) -> Routes {
    let manage = |route| gate(ctx, Gate::Allowed(Permission::ManageStaff), route);
    Routes::new()
        .prefix("/api/v1/admin/staff")
        .add("", manage(get(list)))
        .add("/invites", manage(post(invite)))
        .add("/{pid}/changes", manage(post(change)))
}
