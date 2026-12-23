use std::ops::RangeInclusive;

use axum::{
    extract::{multipart::MultipartRejection, DefaultBodyLimit, Multipart},
    http::{HeaderMap, StatusCode},
};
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
    account::{self, ProfileChange},
    account_deletion,
    birthdays::{self, Birthday},
    clients,
    controllers::admin::read_form,
    files::{self, Kind, AVATAR_UPLOAD_LIMIT},
    identity::{clean_name, normalize_email, verify_password_or_waste},
    initializers::rate_limit::{self, ClientAddress},
    jobs::{self, NewJob},
    models::{
        audit_logs,
        users::{self, LoginParams, PasswordCheck, RegisterParams},
    },
    pdf::labels::Language,
    phone, phone_verification, platform,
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
    /// Left out, the number stays as it is; empty, it is cleared.
    #[serde(default)]
    pub phone: Option<String>,
    #[serde(default, alias = "phoneCountry")]
    pub phone_country: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct BirthdayParams {
    /// `null` removes the birthday.
    pub birthday: Option<Birthday>,
    #[serde(default = "yes")]
    pub birthday_mail: bool,
}

const fn yes() -> bool {
    true
}

#[derive(Debug, Deserialize, Serialize)]
pub struct CodeParams {
    pub code: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct DeleteAccountParams {
    pub password: String,
    pub code: String,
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
    ClientAddress(ip): ClientAddress,
    headers: HeaderMap,
    Json(mut params): Json<RegisterParams>,
) -> Result<Response> {
    platform::verify_bot(&ctx, &headers, ip.as_deref()).await?;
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
    ClientAddress(ip): ClientAddress,
    headers: HeaderMap,
    Json(params): Json<EmailParams>,
) -> Result<Response> {
    platform::verify_bot(&ctx, &headers, ip.as_deref()).await?;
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
    headers: HeaderMap,
    session: Session,
    Json(params): Json<LoginParams>,
) -> Result<Response> {
    platform::verify_bot(&ctx, &headers, ip.as_deref()).await?;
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
    let phone = params
        .phone
        .as_deref()
        .map(|number| phone::normalize(number, params.phone_country.as_deref()))
        .transpose()
        .map_err(|refusal| coded_error(StatusCode::BAD_REQUEST, refusal.code(), refusal.code()))?;
    let user = account::update_profile(&ctx.db, user, ProfileChange { name, phone }).await?;
    format::json(CurrentResponse::new(&user))
}

fn no_avatar() -> Error {
    coded_error(StatusCode::NOT_FOUND, "not_found", "not_found")
}

/// The signed-in person's profile photo, shown in the page. Nobody else can read it.
#[debug_handler]
async fn avatar(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    let file = account::avatar(&ctx.db, &user)
        .await?
        .ok_or_else(no_avatar)?;
    files::inline_if_stored(&ctx, &file)
        .await?
        .ok_or_else(no_avatar)
}

/// Replaces the profile photo with the one uploaded as `file`. Its metadata (camera, place,
/// time) is removed before it is stored.
#[debug_handler]
async fn save_avatar(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    form: Result<Multipart, MultipartRejection>,
) -> Result<Response> {
    let form = read_form(form).await?;
    let Some((name, bytes)) = form.file else {
        return Err(coded_error(
            StatusCode::BAD_REQUEST,
            "invalid_request",
            "invalid_request",
        ));
    };
    let checked = files::check(Kind::Avatar, &name, bytes)?;
    let user = account::set_avatar(&ctx, &user, Some(checked)).await?;
    format::json(CurrentResponse::new(&user))
}

#[debug_handler]
async fn remove_avatar(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    let user = account::set_avatar(&ctx, &user, None).await?;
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

/// Saves or removes the person's birthday, and whether a wish is mailed on it.
#[debug_handler]
async fn save_birthday(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    Json(params): Json<BirthdayParams>,
) -> Result<Response> {
    let user = birthdays::save(&ctx.db, user, params.birthday, params.birthday_mail).await?;
    format::json(CurrentResponse::new(&user))
}

/// Texts a code that checks the profile phone number. Hidden while SMS is off.
#[debug_handler]
async fn phone_code(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    let phone = phone_verification::request_code(&ctx, &user).await?;
    format::json(serde_json::json!({ "phone": phone }))
}

/// Checks the texted code and marks the number checked.
#[debug_handler]
async fn verify_phone(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    ClientAddress(ip): ClientAddress,
    Json(params): Json<CodeParams>,
) -> Result<Response> {
    let user = phone_verification::verify(&ctx, user, &params.code, ip.as_deref()).await?;
    format::json(CurrentResponse::new(&user))
}

/// What deleting the account would need: the organizations that keep it now, if any.
#[debug_handler]
async fn deletion(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    let blockers = account_deletion::blockers(&ctx.db, &user).await?;
    format::json(serde_json::json!({
        "blockers": blockers,
        "email": account_deletion::masked(&user.email),
    }))
}

/// Mails the code that confirms deleting the account.
#[debug_handler]
async fn deletion_code(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    let email = account_deletion::request_code(&ctx, &user).await?;
    format::json(serde_json::json!({ "email": email }))
}

/// Deletes the account with the password and the mailed code, and ends every session.
#[debug_handler]
async fn delete_account(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    ClientAddress(ip): ClientAddress,
    session: Session,
    Json(params): Json<DeleteAccountParams>,
) -> Result<Response> {
    account_deletion::delete(&ctx, user, &params.password, &params.code, ip.as_deref()).await?;
    Ok((session.clear(), format::json(())?).into_response())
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

/// Changes to the person's own profile; rate limited, answering `too_many_attempts`.
///
/// The profile details and the photo keep separate counters, so trying a few photos does not
/// block saving a name or phone, and the other way round.
#[must_use]
pub fn account_routes(ctx: &AppContext) -> Vec<Routes> {
    vec![
        rate_limit::apply_coded(
            ctx,
            Routes::new()
                .prefix("/api/v1/auth")
                .add("/current", patch(update_current))
                .add("/current/birthday", put(save_birthday)),
        ),
        rate_limit::apply_coded(
            ctx,
            Routes::new()
                .prefix("/api/v1/auth/current/phone")
                .add("/code", post(phone_code))
                .add("/verify", post(verify_phone)),
        ),
        rate_limit::apply_coded(
            ctx,
            Routes::new()
                .prefix("/api/v1/auth/account/deletion")
                .add("/code", post(deletion_code))
                .add("/confirm", post(delete_account)),
        ),
        rate_limit::apply_coded(
            ctx,
            Routes::new().prefix("/api/v1/auth").add(
                "/current/avatar",
                put(save_avatar)
                    .delete(remove_avatar)
                    .layer(DefaultBodyLimit::max(AVATAR_UPLOAD_LIMIT)),
            ),
        ),
    ]
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/auth")
        .add("/verify/{token}", get(verify))
        .add("/current", get(current))
        .add("/current/avatar", get(avatar))
        .add("/account/deletion", get(deletion))
        .add("/language", put(update_language))
        .add("/logout", post(logout))
        .add("/logout-all", post(logout_all))
}
