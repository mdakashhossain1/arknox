use std::{future::Future, ops::RangeInclusive, time::Duration};

use axum::{
    extract::{multipart::MultipartRejection, DefaultBodyLimit, Multipart},
    http::{HeaderMap, StatusCode},
};
use loco_rs::{
    auth::{
        session::{CurrentUser, Session},
        session_store,
    },
    environment::Environment,
    prelude::*,
};
use sea_orm::TransactionTrait;
use serde::{Deserialize, Serialize};
use tokio::time::{sleep_until, Instant};

use super::coded_error;
use crate::{
    account::{self, ProfileChange},
    account_deletion,
    activity::{self, sign_ins, Event, Origin, Person},
    birthdays::{self, Birthday},
    clients,
    controllers::admin::read_form,
    files::{self, Kind, AVATAR_UPLOAD_LIMIT},
    identity::{check_password, clean_name, is_guessable, normalize_email, refusal},
    initializers::rate_limit::{self, ClientAddress},
    jobs::{self, NewJob},
    kyc::service as kyc_service,
    mail_caps,
    models::{
        audit_logs,
        staff::is_email,
        users::{self, LoginParams, PasswordCheck, RegisterParams},
    },
    pdf::labels::Language,
    phone, phone_verification, platform,
    views::auth::{CurrentResponse, SignInResponse},
};

const PASSWORD_LENGTH: RangeInclusive<usize> = 10..=128;
/// No answer that depends on whether an address has an account comes sooner, so its timing
/// does not tell.
const ANSWER_FLOOR: Duration = Duration::from_millis(500);

#[derive(Debug, Deserialize, Serialize)]
pub struct EmailParams {
    pub email: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct VerifyParams {
    pub token: String,
    /// The account's password, when the browser is not signed in to it.
    #[serde(default)]
    pub password: Option<String>,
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

fn check_length(password: &str) -> Result<()> {
    if PASSWORD_LENGTH.contains(&password.chars().count()) {
        Ok(())
    } else {
        Err(coded_error(
            StatusCode::BAD_REQUEST,
            "invalid_password",
            "the password length is not allowed",
        ))
    }
}

/// Long enough, and like staff passwords not easy to guess from common passwords, the
/// person's name or address.
pub(super) async fn check_strength(password: &str, name: &str, email: &str) -> Result<()> {
    check_length(password)?;
    if is_guessable(password, name, email).await? {
        return Err(coded_error(
            StatusCode::BAD_REQUEST,
            "weak_password",
            "this password is too easy to guess",
        ));
    }
    Ok(())
}

pub(super) fn check_name(name: &str) -> Result<String> {
    clean_name(name).ok_or_else(|| {
        coded_error(
            StatusCode::BAD_REQUEST,
            "invalid_name",
            "the name is not allowed",
        )
    })
}

/// Holds the answer of `work` back until [`ANSWER_FLOOR`] has passed. Tests do not wait.
async fn unhurried(
    ctx: &AppContext,
    work: impl Future<Output = Result<Response>> + Send,
) -> Result<Response> {
    let earliest = Instant::now() + ANSWER_FLOOR;
    let answer = work.await;
    if ctx.environment != Environment::Test {
        sleep_until(earliest).await;
    }
    answer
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
    if !is_email(&params.email) {
        return Err(coded_error(
            StatusCode::BAD_REQUEST,
            "invalid_email",
            "the email address is not valid",
        ));
    }
    params.name = check_name(&params.name)?;
    check_strength(&params.password, &params.name, &params.email).await?;
    mail_caps::take(&ctx, ip.as_deref(), &params.email).await?;

    unhurried(&ctx, async {
        match users::Model::create_with_password(&ctx.db, &params).await {
            Ok(user) => send_account_mail(&ctx, user.id, AccountMail::Verification).await?,
            // Same answer as success, so the form cannot be used to find accounts.
            Err(ModelError::EntityAlreadyExists) => {}
            Err(err) => return Err(refusal(err)),
        }
        format::json(())
    })
    .await
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum AccountMail {
    Verification,
    Reset,
}

/// Asks for a mail with a new link, unless one went out just now or too many did this hour:
/// then nothing changes and the last link keeps working. The answer is the same either way,
/// so the forms cannot be used to find accounts. A mail that cannot be handed over now is
/// sent by the sweep.
async fn send_account_mail(ctx: &AppContext, user_id: i64, mail: AccountMail) -> Result<()> {
    let txn = ctx.db.begin().await?;
    let Some(user) = users::Model::lock(&txn, user_id).await? else {
        return Ok(());
    };
    let job = match mail {
        AccountMail::Verification if user.email_verified_at.is_some() => return Ok(()),
        AccountMail::Verification => NewJob::account_verify(user.pid),
        AccountMail::Reset => NewJob::account_reset(user.pid),
    };
    // An email check link works for days, so the last one of this hour always does.
    let link_works = mail == AccountMail::Verification || user.reset_link_works();
    if !jobs::may_mail(&txn, &job, link_works).await? {
        return Ok(());
    }
    let user = user.into_active_model();
    match mail {
        AccountMail::Verification => user.set_email_verification_sent(&txn).await?,
        AccountMail::Reset => user.set_forgot_password_sent(&txn).await?,
    };
    let job = jobs::enqueue_replacing(&txn, job).await?;
    txn.commit().await?;
    jobs::dispatch_soon(ctx, job).await;
    Ok(())
}

/// Marks the address checked. The link alone is not enough: whoever opens it must also be the
/// person who opened the account, by a session or the password. Otherwise the owner of the
/// mailbox would confirm an account that someone else opened with their address.
#[debug_handler]
async fn verify(
    signed_in: Option<CurrentUser<users::Model>>,
    State(ctx): State<AppContext>,
    origin: Origin,
    Json(params): Json<VerifyParams>,
) -> Result<Response> {
    let Some(user) = users::Model::find_by_verification_token(&ctx.db, &params.token).await? else {
        return Err(coded_error(
            StatusCode::BAD_REQUEST,
            "invalid_verification_token",
            "the verification link is not valid or has expired",
        ));
    };
    if user.email_verified_at.is_some() {
        return format::json(());
    }
    let own_session = signed_in.is_some_and(|CurrentUser(person)| person.id == user.id);
    if !own_session {
        let Some(password) = params.password.filter(|password| !password.is_empty()) else {
            return Err(coded_error(
                StatusCode::CONFLICT,
                "sign_in_needed",
                "sign in or send the account's password",
            ));
        };
        if !user
            .check_sign_in(&ctx.db, &password, origin.ip.as_deref())
            .await
            .map_err(refusal)?
        {
            let person = Person::customer(&user, &origin.place);
            activity::refused(&ctx, Event::SignInFailedRepeated, person).await;
            return Err(coded_error(
                StatusCode::BAD_REQUEST,
                "wrong_password",
                "the password is wrong",
            ));
        }
    }
    let txn = ctx.db.begin().await?;
    let user = user.into_active_model().verified(&txn).await?;
    clients::claim(&txn, &user).await?;
    txn.commit().await?;
    format::json(())
}

#[debug_handler]
async fn resend_verification(
    State(ctx): State<AppContext>,
    ClientAddress(ip): ClientAddress,
    headers: HeaderMap,
    Json(params): Json<EmailParams>,
) -> Result<Response> {
    platform::verify_bot(&ctx, &headers, ip.as_deref()).await?;
    mail_if_known(
        &ctx,
        ip.as_deref(),
        &params.email,
        AccountMail::Verification,
    )
    .await
}

async fn mail_if_known(
    ctx: &AppContext,
    ip: Option<&str>,
    email: &str,
    mail: AccountMail,
) -> Result<Response> {
    mail_caps::take(ctx, ip, &normalize_email(email)).await?;
    unhurried(ctx, async {
        match users::Model::find_by_email(&ctx.db, &normalize_email(email)).await {
            Ok(user) => send_account_mail(ctx, user.id, mail).await?,
            Err(ModelError::EntityNotFound) => {}
            Err(err) => return Err(err.into()),
        }
        format::json(())
    })
    .await
}

#[debug_handler]
async fn send_verification(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    send_account_mail(&ctx, user.id, AccountMail::Verification).await?;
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
    mail_if_known(&ctx, ip.as_deref(), &params.email, AccountMail::Reset).await
}

#[debug_handler]
async fn reset(
    State(ctx): State<AppContext>,
    ClientAddress(ip): ClientAddress,
    Json(params): Json<ResetParams>,
) -> Result<Response> {
    let invalid = || {
        coded_error(
            StatusCode::BAD_REQUEST,
            "invalid_reset_token",
            "the reset link is not valid or has expired",
        )
    };
    let before = users::Model::find_by_reset_token(&ctx.db, &params.token)
        .await?
        .ok_or_else(invalid)?;
    check_strength(&params.password, &before.name, &before.email).await?;
    let user = users::Model::reset_password_with_token(
        &ctx.db,
        &params.token,
        &params.password,
        ip.as_deref(),
    )
    .await
    .map_err(refusal)?
    .ok_or_else(invalid)?;
    session_store::sign_out_everywhere(&ctx, &before.session_id()).await?;
    // A reset proves the address too, so it claims a client staff added with it.
    clients::claim(&ctx.db, &user).await?;
    format::json(())
}

#[debug_handler]
async fn login(
    State(ctx): State<AppContext>,
    origin: Origin,
    headers: HeaderMap,
    session: Session,
    Json(params): Json<LoginParams>,
) -> Result<Response> {
    let ip = origin.ip.as_deref();
    platform::verify_bot(&ctx, &headers, ip).await?;
    unhurried(&ctx, async {
        let user = match users::Model::find_by_email(&ctx.db, &normalize_email(&params.email)).await
        {
            Ok(user) => user,
            Err(ModelError::EntityNotFound) => {
                check_password(params.password, None).await?;
                return unauthorized("invalid credentials");
            }
            Err(err) => return Err(err.into()),
        };
        if !user
            .check_sign_in(&ctx.db, &params.password, ip)
            .await
            .map_err(refusal)?
        {
            let person = Person::customer(&user, &origin.place);
            activity::refused(&ctx, Event::SignInFailedRepeated, person).await;
            return unauthorized("invalid credentials");
        }
        audit_logs::Model::record(&ctx.db, None, Some(user.id), "auth.login", ip).await?;
        let device = sign_ins::customer(&ctx, &user, &origin).await;
        let session = session.renew().set_user_id(user.session_id());
        let answer = (session, format::json(CurrentResponse::new(&user))?).into_response();
        Ok(device.remember(answer))
    })
    .await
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
    session_store::sign_out_everywhere(&ctx, &user.session_id()).await?;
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
    if kyc_service::identity_locked(&ctx.db, user.id).await?
        && (name != user.name
            || (user.phone_verified_at.is_some()
                && params
                    .phone
                    .as_deref()
                    .is_some_and(|number| user.phone.as_deref() != Some(number.trim()))))
    {
        return Err(coded_error(
            StatusCode::CONFLICT,
            "identity_locked",
            "identity_locked",
        ));
    }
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

/// The person's own latest sign-ins. Nobody else can read them here.
#[debug_handler]
async fn recent_sign_ins(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    format::json(
        sign_ins::recent(&ctx.db, &user)
            .await?
            .into_iter()
            .map(SignInResponse::from)
            .collect::<Vec<_>>(),
    )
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
    let wrong = || {
        coded_error(
            StatusCode::BAD_REQUEST,
            "invalid_current_password",
            "the current password is wrong",
        )
    };
    match user
        .check_current_password(&ctx.db, &params.current_password, ip.as_deref())
        .await
        .map_err(refusal)?
    {
        PasswordCheck::Correct => {}
        PasswordCheck::Wrong => return Err(wrong()),
        PasswordCheck::TooManyAttempts => {
            return Err(coded_error(
                StatusCode::TOO_MANY_REQUESTS,
                "too_many_attempts",
                "too many attempts, try again later",
            ));
        }
    }
    check_strength(&params.password, &user.name, &user.email).await?;
    let old_sessions = user.session_id();
    let txn = ctx.db.begin().await?;
    // A reset may have landed while the old password was being checked; it wins.
    let user = users::Model::lock(&txn, user.id)
        .await?
        .filter(|now| now.password == user.password)
        .ok_or_else(wrong)?
        .into_active_model()
        .reset_password(&txn, &params.password)
        .await
        .map_err(refusal)?;
    audit_logs::Model::record(
        &txn,
        None,
        Some(user.id),
        "auth.password_changed",
        ip.as_deref(),
    )
    .await?;
    txn.commit().await?;
    session_store::sign_out_everywhere(&ctx, &old_sessions).await?;
    // The change also ended this session, so it gets a fresh one.
    let session = session.renew().set_user_id(user.session_id());
    Ok((session, format::json(())?).into_response())
}

/// Saves or removes the person's birthday, and whether a wish is mailed on it.
#[debug_handler]
async fn save_birthday(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    Json(params): Json<BirthdayParams>,
) -> Result<Response> {
    if kyc_service::identity_locked(&ctx.db, user.id).await? && user.birth_month.is_some() {
        return Err(coded_error(
            StatusCode::CONFLICT,
            "identity_locked",
            "identity_locked",
        ));
    }
    let user = birthdays::save(&ctx.db, user, params.birthday, params.birthday_mail).await?;
    format::json(CurrentResponse::new(&user))
}

/// Texts a code that checks the profile phone number. Hidden while SMS is off.
#[debug_handler]
async fn phone_code(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    ClientAddress(ip): ClientAddress,
    headers: HeaderMap,
) -> Result<Response> {
    let phone = phone_verification::request_code(&ctx, &user, &headers, ip.as_deref()).await?;
    format::json(serde_json::json!({ "phone": phone }))
}

/// Checks the texted code and marks the number checked.
#[debug_handler]
async fn verify_phone(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    origin: Origin,
    Json(params): Json<CodeParams>,
) -> Result<Response> {
    let user = phone_verification::verify(&ctx, user, &params.code, &origin).await?;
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
    origin: Origin,
    session: Session,
    Json(params): Json<DeleteAccountParams>,
) -> Result<Response> {
    account_deletion::delete(&ctx, user, &params.password, &params.code, &origin).await?;
    Ok((session.clear(), format::json(())?).into_response())
}

/// Endpoints that accept a password or send mail; these are rate limited.
pub fn guarded_routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/auth")
        .add("/register", post(register))
        .add("/verify", post(verify))
        .add("/forgot", post(forgot))
        .add("/reset", post(reset))
        .add("/password", post(change_password))
        .add("/resend-verification-mail", post(resend_verification))
        .add("/verification", post(send_verification))
}

/// Sign-in, with a counter of its own so the mail routes cannot use up a person's sign-ins
/// from the same address.
pub fn login_routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/auth")
        .add("/login", post(login))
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
        .add("/current", get(current))
        .add("/current/avatar", get(avatar))
        .add("/sign-ins", get(recent_sign_ins))
        .add("/account/deletion", get(deletion))
        .add("/language", put(update_language))
        .add("/logout", post(logout))
        .add("/logout-all", post(logout_all))
}
