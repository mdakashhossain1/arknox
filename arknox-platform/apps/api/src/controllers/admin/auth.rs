use std::time::Duration;

use axum::http::StatusCode;
use chrono::Utc;
use loco_rs::{auth::session::Session, prelude::*};
use sea_orm::TransactionTrait;
use serde::Deserialize;
use serde_json::json;
use tokio::time::{sleep_until, Instant};

use super::{refused, staff_name, weak_password, Body};
use crate::{
    activity::{self, sign_ins, Event, Origin, Person},
    dtos::staff::{
        AuthenticatorResponse, BackupCodesResponse, InviteResponse, SessionResponse, VerifyResponse,
    },
    identity::{check_password, hash_new_password, normalize_email},
    initializers::rate_limit::{self, ClientAddress},
    models::{
        audit_logs::{self, StaffEvent},
        staff::{self, is_weak_password, ATTEMPT_LIMIT, PASSWORD_LENGTH},
        staff_backup_codes,
        staff_sessions::{self, Step},
    },
    staff_access::{
        authenticator_code, claim_code, gate, keys, not_found, refuse_code, resolve, CurrentStaff,
        Gate, SESSION_KEY,
    },
};

const PREFIX: &str = "/api/v1/admin/auth";
/// No answer to a password comes sooner, so its timing tells nothing about the account.
const SIGN_IN_FLOOR: Duration = Duration::from_millis(500);

#[derive(Deserialize)]
struct TokenParams {
    token: String,
}

#[derive(Deserialize)]
struct AcceptParams {
    token: String,
    name: String,
    password: String,
}

#[derive(Deserialize)]
struct CodeParams {
    code: String,
}

#[derive(Deserialize)]
struct Credentials {
    email: String,
    password: String,
}

async fn open_session<C: ConnectionTrait>(
    db: &C,
    session: Session,
    person: &staff::Model,
    step: Step,
) -> Result<(Session, staff_sessions::Model)> {
    let row = staff_sessions::Model::open(db, person.id, step).await?;
    let session = session
        .renew()
        .set_user_id(person.pid.to_string())
        .insert(SESSION_KEY, &row.pid)?;
    Ok((session, row))
}

#[debug_handler]
async fn current(State(ctx): State<AppContext>, session: Session) -> Result<Response> {
    let response = resolve(&ctx, &session)
        .await?
        .map_or_else(SessionResponse::anonymous, |(person, row)| {
            SessionResponse::new(&person, &row)
        });
    format::json(response)
}

fn invalid_credentials() -> Error {
    refused(StatusCode::UNAUTHORIZED, "invalid_credentials")
}

#[debug_handler]
async fn sign_in(
    State(ctx): State<AppContext>,
    origin: Origin,
    session: Session,
    Body(params): Body<Credentials>,
) -> Result<Response> {
    let earliest = Instant::now() + SIGN_IN_FLOOR;
    let answer = check_credentials(&ctx, origin, session, params).await;
    sleep_until(earliest).await;
    answer
}

async fn check_credentials(
    ctx: &AppContext,
    Origin { ip, place, .. }: Origin,
    session: Session,
    params: Credentials,
) -> Result<Response> {
    let found = staff::Model::find_by_email(&ctx.db, &normalize_email(&params.email)).await?;
    let usable = found
        .as_ref()
        .filter(|person| person.disabled_at.is_none() && person.password_hash.is_some())
        .filter(|_| params.password.chars().count() <= *PASSWORD_LENGTH.end());
    let attempt = match usable {
        Some(person) => person.claim_password_attempt(&ctx.db).await?,
        None => None,
    };
    let stored = attempt
        .and(usable)
        .and_then(|person| person.password_hash.clone());
    let correct = check_password(params.password, stored).await?;

    let Some(person) = usable.filter(|_| correct) else {
        let counted = usable.is_none() || attempt.is_some();
        let locked = |person: &&staff::Model| {
            person
                .password_locked_until
                .is_some_and(|until| until.to_utc() > Utc::now())
        };
        if let Some(person) = found.as_ref().filter(|person| counted && !locked(person)) {
            let mut actions = vec!["sign_in_failed"];
            if attempt == Some(ATTEMPT_LIMIT) {
                actions.push("account_locked");
            }
            for action in actions {
                let event = StaffEvent {
                    actor: Some(person),
                    action,
                    ip: ip.clone(),
                    ..Default::default()
                };
                audit_logs::Model::record_staff(&ctx.db, event).await?;
            }
        }
        if let Some(person) = &found {
            let person = Person::staff(person, &place);
            activity::refused(ctx, Event::SignInFailedRepeated, person).await;
        }
        return Err(invalid_credentials());
    };

    person.clear_password_attempts(&ctx.db).await?;
    staff_sessions::Model::delete_ended(&ctx.db, person.id).await?;
    // A reset or disable may have landed while the password was being checked.
    let txn = ctx.db.begin().await?;
    let person = staff::Model::lock_shared(&txn, person.id)
        .await?
        .filter(|now| now.disabled_at.is_none() && now.password_hash == person.password_hash)
        .ok_or_else(invalid_credentials)?;
    let step = if person.two_factor() {
        Step::Code
    } else {
        Step::Setup
    };
    let (session, row) = open_session(&txn, session, &person, step).await?;
    txn.commit().await?;
    Ok((session, format::json(SessionResponse::new(&person, &row))?).into_response())
}

#[debug_handler(state = AppContext)]
async fn sign_out(State(ctx): State<AppContext>, session: Session) -> Result<Response> {
    let Some(pid) = session.get(SESSION_KEY) else {
        return format::json(json!({}));
    };
    if let Some(row) = staff_sessions::Model::find_open(&ctx.db, pid).await? {
        staff_sessions::Model::revoke(&ctx.db, row.id).await?;
    }
    Ok((session.clear(), format::json(json!({}))?).into_response())
}

#[debug_handler(state = AppContext)]
async fn extend(current: CurrentStaff) -> Result<Response> {
    format::json(SessionResponse::new(&current.staff, &current.session))
}

async fn finish_sign_in<C: ConnectionTrait>(
    db: &C,
    session: Session,
    current: &CurrentStaff,
) -> Result<(Session, SessionResponse)> {
    let person = current.staff.mark_signed_in(db).await?;
    if !staff_sessions::Model::revoke(db, current.session.id).await? {
        return Err(not_found());
    }
    let (session, row) = open_session(db, session, &person, Step::Ready).await?;
    let event = StaffEvent {
        actor: Some(&person),
        action: "sign_in",
        ip: current.ip.clone(),
        ..Default::default()
    };
    audit_logs::Model::record_staff(db, event).await?;
    Ok((session, SessionResponse::new(&person, &row)))
}

#[debug_handler]
async fn verify(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    origin: Origin,
    session: Session,
    Body(params): Body<CodeParams>,
) -> Result<Response> {
    let keys = keys(&ctx)?;
    let attempt = claim_code(&ctx, &current.staff).await?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let person = &current.staff;
    let (accepted, backup) = match authenticator_code(&params.code) {
        Some(code) => (person.accept_code(&txn, &keys, &code).await?, false),
        None => (
            staff_backup_codes::Model::spend(&txn, &keys, person.id, &params.code).await?,
            true,
        ),
    };
    if !accepted {
        txn.rollback().await?;
        return Err(refuse_code(&ctx, person, current.ip.clone(), &current.place, attempt).await);
    }
    person.clear_code_attempts(&txn).await?;
    let backup_codes_left = if backup {
        let event = StaffEvent {
            actor: Some(person),
            action: "backup_code_used",
            ip: current.ip.clone(),
            ..Default::default()
        };
        audit_logs::Model::record_staff(&txn, event).await?;
        Some(staff_backup_codes::Model::count_unused(&txn, person.id).await?)
    } else {
        None
    };
    let (session, response) = finish_sign_in(&txn, session, &current).await?;
    txn.commit().await?;
    let body = VerifyResponse {
        session: response,
        backup_codes_left,
    };
    let device = sign_ins::staff(&ctx, &current.staff, &origin).await;
    Ok(device.remember((session, format::json(body)?).into_response()))
}

#[debug_handler(state = AppContext)]
async fn authenticator_secret(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let enrolment = current.staff.start_enrolment(&txn, &keys(&ctx)?).await?;
    txn.commit().await?;
    format::json(AuthenticatorResponse {
        secret: enrolment.secret,
        uri: enrolment.uri,
    })
}

#[debug_handler]
async fn confirm_authenticator(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Body(params): Body<CodeParams>,
) -> Result<Response> {
    let keys = keys(&ctx)?;
    let attempt = claim_code(&ctx, &current.staff).await?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let person = &current.staff;
    let accepted = match authenticator_code(&params.code) {
        Some(code) => person.confirm_enrolment(&txn, &keys, &code).await?,
        None => false,
    };
    if !accepted {
        txn.rollback().await?;
        return Err(refuse_code(&ctx, person, current.ip.clone(), &current.place, attempt).await);
    }
    person.clear_code_attempts(&txn).await?;
    let backup_codes = staff_backup_codes::Model::replace_all(&txn, &keys, person.id).await?;
    staff_sessions::Model::revoke_all(&txn, person.id, Some(current.session.id)).await?;
    let moving = current.session.step() == Some(Step::Ready);
    if moving {
        current.session.clone().end_reauthentication(&txn).await?;
    }
    let event = StaffEvent {
        actor: Some(person),
        action: if moving {
            "authenticator_changed"
        } else {
            "two_factor_enrolled"
        },
        ip: current.ip.clone(),
        ..Default::default()
    };
    audit_logs::Model::record_staff(&txn, event).await?;
    txn.commit().await?;
    format::json(BackupCodesResponse { backup_codes })
}

#[debug_handler]
async fn finish_setup(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    origin: Origin,
    session: Session,
) -> Result<Response> {
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    if !current.staff.two_factor() {
        return Err(not_found());
    }
    let (session, response) = finish_sign_in(&txn, session, &current).await?;
    txn.commit().await?;
    let device = sign_ins::staff(&ctx, &current.staff, &origin).await;
    Ok(device.remember((session, format::json(response)?).into_response()))
}

fn invite_expired() -> Error {
    refused(StatusCode::BAD_REQUEST, "invite_expired")
}

#[debug_handler]
async fn look_up_invite(
    State(ctx): State<AppContext>,
    Body(params): Body<TokenParams>,
) -> Result<Response> {
    let person = staff::Model::find_by_link(&ctx.db, &params.token)
        .await?
        .ok_or_else(invite_expired)?;
    format::json(InviteResponse {
        email: person.email,
    })
}

#[debug_handler]
async fn accept_invite(
    State(ctx): State<AppContext>,
    ClientAddress(ip): ClientAddress,
    session: Session,
    Body(params): Body<AcceptParams>,
) -> Result<Response> {
    let person = staff::Model::find_by_link(&ctx.db, &params.token)
        .await?
        .ok_or_else(invite_expired)?;
    let name = staff_name(&params.name)?;
    if is_weak_password(&params.password, &name, &person.email).await? {
        return Err(weak_password());
    }
    let password_hash = hash_new_password(params.password).await?;

    let txn = ctx.db.begin().await?;
    if !person
        .accept_link(&txn, &params.token, &name, &password_hash)
        .await?
    {
        return Err(invite_expired());
    }
    staff_sessions::Model::revoke_all(&txn, person.id, None).await?;
    let person = staff::Model::find_by_id(&txn, person.id)
        .await?
        .ok_or_else(invite_expired)?;
    let event = StaffEvent {
        actor: Some(&person),
        action: "invite_accepted",
        ip,
        ..Default::default()
    };
    audit_logs::Model::record_staff(&txn, event).await?;
    let (session, row) = open_session(&txn, session, &person, Step::Setup).await?;
    txn.commit().await?;
    Ok((session, format::json(SessionResponse::new(&person, &row))?).into_response())
}

#[must_use]
pub fn routes(ctx: &AppContext) -> Vec<Routes> {
    let open = Routes::new()
        .prefix(PREFIX)
        .add("/session", get(current))
        .add("/sign-out", post(sign_out))
        .add("/extend", gate(ctx, Gate::SignedIn, post(extend)));
    let two_factor = |route| gate(ctx, Gate::TwoFactor, route);
    let limited = Routes::new()
        .prefix(PREFIX)
        .add("/sign-in", post(sign_in))
        .add("/invite", post(look_up_invite))
        .add("/invite/accept", post(accept_invite))
        .add("/verify", gate(ctx, Gate::Step(Step::Code), post(verify)))
        .add("/two-factor/secret", two_factor(post(authenticator_secret)))
        .add(
            "/two-factor/confirm",
            two_factor(post(confirm_authenticator)),
        )
        .add(
            "/two-factor/finish",
            gate(ctx, Gate::Step(Step::Setup), post(finish_setup)),
        );
    vec![open, rate_limit::apply_coded(ctx, limited)]
}
