use std::ops::RangeInclusive;

use axum::http::StatusCode;
use loco_rs::{
    auth::{
        session::{CurrentUser, Session},
        session_store,
    },
    prelude::*,
};
use sea_orm::TransactionTrait;
use serde::{Deserialize, Serialize};

use super::coded_error;
use crate::{
    clients,
    identity::{clean_name, normalize_email, verify_password_or_waste},
    initializers::rate_limit::ClientAddress,
    jobs::{self, NewJob},
    models::{
        audit_logs,
        users::{self, LoginParams, PasswordCheck, RegisterParams},
    },
    pdf::labels::Language,
    views::auth::CurrentResponse,
};

const PASSWORD_LENGTH: RangeInclusive<usize> = 10..=128;

#[derive(Debug, Deserialize, Serialize)]
pub struct EmailParams {
    pub email: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ResetParams {
    pub token: String,
    pub password: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ProfileParams {
    pub name: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct LanguageParams {
    pub language: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct PasswordParams {
    pub current_password: String,
    pub password: String,
}

fn check_password(password: &str) -> Result<()> {
    if PASSWORD_LENGTH.contains(&password.chars().count()) {
        Ok(())
    } else {
        bad_request("password must be 10 to 128 characters")
    }
}

/// The same strength rule staff passwords follow: long enough and not easy to guess from
/// common passwords, the person's name or address.
async fn check_strength(password: &str, name: &str, email: &str) -> Result<()> {
    check_password(password)?;
    if crate::models::staff::is_weak_password(password, name, email).await? {
        return Err(coded_error(
            StatusCode::BAD_REQUEST,
            "weak_password",
            "this password is too easy to guess",
        ));
    }
    Ok(())
}

fn check_name(name: &str) -> Result<String> {
    clean_name(name).map_or_else(
        || bad_request("name must be 2 to 100 characters without < or >"),
        Ok,
    )
}

#[debug_handler]
async fn register(
    State(ctx): State<AppContext>,
    Json(mut params): Json<RegisterParams>,
) -> Result<Response> {
    params.email = normalize_email(&params.email);
    params.name = check_name(&params.name)?;
    check_strength(&params.password, &params.name, &params.email).await?;

    let user = match users::Model::create_with_password(&ctx.db, &params).await {
        Ok(user) => user,
        Err(err) => {
            // Same answer as success, so the form cannot be used to find accounts.
            tracing::info!(error = err.to_string(), "could not register user");
            return format::json(());
        }
    };
    send_verification_mail(&ctx, user).await?;
    format::json(())
}

/// Sets a new email check link and queues its mail in the same transaction. A mail
/// that cannot be handed over now is sent by the sweep, and the answer stays the same,
/// so the forms cannot be used to find accounts.
async fn send_verification_mail(ctx: &AppContext, user: users::Model) -> Result<()> {
    let txn = ctx.db.begin().await?;
    let user = user
        .into_active_model()
        .set_email_verification_sent(&txn)
        .await?;
    let job = jobs::enqueue(&txn, NewJob::account_verify(user.pid)).await?;
    txn.commit().await?;
    jobs::dispatch_soon(ctx, job).await;
    Ok(())
}

#[debug_handler]
async fn verify(State(ctx): State<AppContext>, Path(token): Path<String>) -> Result<Response> {
    let user = match users::Model::find_by_verification_token(&ctx.db, &token).await {
        Ok(user) => user,
        Err(ModelError::EntityNotFound) => {
            return Err(coded_error(
                StatusCode::BAD_REQUEST,
                "invalid_verification_token",
                "the verification link is not valid",
            ));
        }
        Err(err) => return Err(err.into()),
    };
    let user = if user.email_verified_at.is_none() {
        user.into_active_model().verified(&ctx.db).await?
    } else {
        user
    };
    clients::claim(&ctx.db, &user).await?;
    format::json(())
}

#[debug_handler]
async fn resend_verification(
    State(ctx): State<AppContext>,
    Json(params): Json<EmailParams>,
) -> Result<Response> {
    let email = normalize_email(&params.email);
    let Ok(user) = users::Model::find_by_email(&ctx.db, &email).await else {
        return format::json(());
    };
    if user.email_verified_at.is_none() {
        send_verification_mail(&ctx, user).await?;
    }
    format::json(())
}

#[debug_handler]
async fn send_verification(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    if user.email_verified_at.is_none() {
        send_verification_mail(&ctx, user).await?;
    }
    format::json(())
}

#[debug_handler]
async fn forgot(
    State(ctx): State<AppContext>,
    Json(params): Json<EmailParams>,
) -> Result<Response> {
    let email = normalize_email(&params.email);
    let Ok(user) = users::Model::find_by_email(&ctx.db, &email).await else {
        return format::json(());
    };
    let txn = ctx.db.begin().await?;
    let user = user
        .into_active_model()
        .set_forgot_password_sent(&txn)
        .await?;
    let job = jobs::enqueue(&txn, NewJob::account_reset(user.pid)).await?;
    txn.commit().await?;
    jobs::dispatch_soon(&ctx, job).await;
    format::json(())
}

#[debug_handler]
async fn reset(
    State(ctx): State<AppContext>,
    ClientAddress(ip): ClientAddress,
    Json(params): Json<ResetParams>,
) -> Result<Response> {
    // The person is known only from the token, so common passwords are what is checked here.
    check_strength(&params.password, "", "").await?;
    let Some(user) = users::Model::reset_password_with_token(
        &ctx.db,
        &params.token,
        &params.password,
        ip.as_deref(),
    )
    .await?
    else {
        return Err(coded_error(
            StatusCode::BAD_REQUEST,
            "invalid_reset_token",
            "the reset link is not valid or has expired",
        ));
    };
    session_store::sign_out_everywhere(&ctx, &user.pid.to_string()).await?;
    // A reset proves the address too, so it claims a client staff added with it.
    let user = users::Model::find_by_pid(&ctx.db, &user.pid.to_string()).await?;
    clients::claim(&ctx.db, &user).await?;
    format::json(())
}

#[debug_handler]
async fn login(
    State(ctx): State<AppContext>,
    ClientAddress(ip): ClientAddress,
    session: Session,
    Json(params): Json<LoginParams>,
) -> Result<Response> {
    let email = normalize_email(&params.email);
    let Ok(user) = users::Model::find_by_email(&ctx.db, &email).await else {
        let _ = verify_password_or_waste(&params.password, None);
        return unauthorized("invalid credentials");
    };
    if !user.verify_password(&params.password) {
        audit_logs::Model::record(
            &ctx.db,
            None,
            Some(user.id),
            "auth.login_failed",
            ip.as_deref(),
        )
        .await?;
        return unauthorized("invalid credentials");
    }
    audit_logs::Model::record(&ctx.db, None, Some(user.id), "auth.login", ip.as_deref()).await?;
    let session = session.renew().set_user_id(user.pid.to_string());
    Ok((session, format::json(CurrentResponse::new(&user))?).into_response())
}

#[debug_handler(state = AppContext)]
async fn logout(session: Session) -> Result<Response> {
    Ok((session.clear(), format::json(())?).into_response())
}

#[debug_handler]
async fn logout_all(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    session: Session,
) -> Result<Response> {
    session_store::sign_out_everywhere(&ctx, &user.pid.to_string()).await?;
    Ok((session.clear(), format::json(())?).into_response())
}

#[debug_handler(state = AppContext)]
async fn current(CurrentUser(user): CurrentUser<users::Model>) -> Result<Response> {
    format::json(CurrentResponse::new(&user))
}

#[debug_handler]
async fn update_current(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    Json(params): Json<ProfileParams>,
) -> Result<Response> {
    let name = check_name(&params.name)?;
    let user = user.into_active_model().rename(&ctx.db, name).await?;
    format::json(CurrentResponse::new(&user))
}

/// Sets the language the account's mail is written in; the panel sends it when the person
/// picks a language.
#[debug_handler]
async fn update_language(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    Json(params): Json<LanguageParams>,
) -> Result<Response> {
    let Some(language) = Language::from_code(&params.language) else {
        return Err(coded_error(
            StatusCode::BAD_REQUEST,
            "invalid_language",
            "language must be en, hi or ar",
        ));
    };
    let user = user
        .into_active_model()
        .set_language(&ctx.db, language)
        .await?;
    format::json(CurrentResponse::new(&user))
}

#[debug_handler]
async fn change_password(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    ClientAddress(ip): ClientAddress,
    session: Session,
    Json(params): Json<PasswordParams>,
) -> Result<Response> {
    match user
        .check_current_password(&ctx.db, &params.current_password, ip.as_deref())
        .await?
    {
        PasswordCheck::Correct => {}
        PasswordCheck::Wrong => {
            return Err(coded_error(
                StatusCode::BAD_REQUEST,
                "invalid_current_password",
                "the current password is wrong",
            ));
        }
        PasswordCheck::TooManyAttempts => {
            return Err(coded_error(
                StatusCode::TOO_MANY_REQUESTS,
                "too_many_attempts",
                "too many attempts, try again later",
            ));
        }
    }
    check_strength(&params.password, &user.name, &user.email).await?;
    let pid = user.pid.to_string();
    let user_id = user.id;
    user.into_active_model()
        .reset_password(&ctx.db, &params.password)
        .await?;
    session_store::sign_out_everywhere(&ctx, &pid).await?;
    audit_logs::Model::record(
        &ctx.db,
        None,
        Some(user_id),
        "auth.password_changed",
        ip.as_deref(),
    )
    .await?;
    // The line above also dropped this session, so it gets a fresh one.
    let session = session.renew().set_user_id(pid);
    Ok((session, format::json(())?).into_response())
}

/// Endpoints that accept a password or send mail; these are rate limited.
pub fn guarded_routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/auth")
        .add("/register", post(register))
        .add("/login", post(login))
        .add("/forgot", post(forgot))
        .add("/reset", post(reset))
        .add("/password", post(change_password))
        .add("/resend-verification-mail", post(resend_verification))
        .add("/verification", post(send_verification))
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/auth")
        .add("/verify/{token}", get(verify))
        .add("/current", get(current).patch(update_current))
        .add("/language", put(update_language))
        .add("/logout", post(logout))
        .add("/logout-all", post(logout_all))
}
