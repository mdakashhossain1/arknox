//! Sign-in with Google, `GitHub`, Claude and `ChatGPT` for clients, under
//! `/api/v1/auth/{provider}`. See `crate::oauth_sign_in`.
//!
//! `start` and `callback` are page visits, so they answer with redirects to the panel; a
//! problem lands on the sign-in or sign-up page with `<provider>_error=<code>`.

use axum::{
    http::{header, HeaderValue, StatusCode},
    response::{IntoResponse, Redirect},
};
use loco_rs::{
    auth::session::{CurrentUser, Session},
    prelude::*,
};
use serde::Deserialize;
use serde_json::json;

use super::coded_error;
use crate::{
    account_deletion::masked,
    activity::{sign_ins, Origin},
    initializers::rate_limit,
    models::users,
    oauth_sign_in::{
        self, Flow, Intent, LinkRefusal, OneTapNonce, Outcome, PendingLink, Provider,
        UnlinkRefusal, FLOW_KEY, LINK_KEY, ONE_TAP_KEY,
    },
    pdf::labels::Language,
    settings::Settings,
    views::auth::CurrentResponse,
};

#[derive(Debug, Deserialize)]
pub struct StartQuery {
    #[serde(default)]
    pub intent: Option<String>,
    #[serde(default)]
    pub lang: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CallbackQuery {
    #[serde(default)]
    pub code: Option<String>,
    #[serde(default)]
    pub state: Option<String>,
    #[serde(default)]
    pub error: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct OneTapParams {
    pub credential: String,
    #[serde(default)]
    pub intent: Option<String>,
    #[serde(default)]
    pub lang: Option<String>,
}

const CREDENTIAL_LIMIT: usize = 4096;

#[derive(Debug, Deserialize)]
pub struct LinkParams {
    pub password: String,
}

fn no_link() -> Error {
    coded_error(StatusCode::NOT_FOUND, "not_found", "not_found")
}

fn provider_of(slug: &str) -> Result<Provider> {
    Provider::from_slug(slug).ok_or_else(no_link)
}

fn back(provider: Provider, intent: Intent, code: &str) -> Redirect {
    Redirect::to(&format!(
        "{}?{}_error={code}",
        intent.page(),
        provider.slug()
    ))
}

#[debug_handler]
async fn start(
    State(ctx): State<AppContext>,
    session: Session,
    Path(slug): Path<String>,
    Query(query): Query<StartQuery>,
) -> Result<Response> {
    let provider = provider_of(&slug)?;
    let intent = if query.intent.as_deref() == Some("sign_up") {
        Intent::SignUp
    } else {
        Intent::SignIn
    };
    let Some(client) = oauth_sign_in::client(&ctx, provider).await? else {
        return Ok(back(provider, intent, "unavailable").into_response());
    };
    let language = query
        .lang
        .as_deref()
        .and_then(Language::from_code)
        .unwrap_or(Language::En);
    let settings = Settings::load(&ctx.config)?;
    let (flow, url) = oauth_sign_in::start(&settings, provider, &client, intent, language);
    let session = session.remove(LINK_KEY).insert(FLOW_KEY, &flow)?;
    Ok((session, Redirect::to(&url)).into_response())
}

#[debug_handler]
async fn callback(
    State(ctx): State<AppContext>,
    origin: Origin,
    session: Session,
    Path(slug): Path<String>,
    Query(query): Query<CallbackQuery>,
) -> Result<Response> {
    let provider = provider_of(&slug)?;
    let flow = session.get::<Flow>(FLOW_KEY);
    // The attempt is used up whatever happens next.
    let session = session.remove(FLOW_KEY);
    let Some(flow) = flow.filter(|flow| flow.provider == provider) else {
        return Ok((session, back(provider, Intent::SignIn, "failed")).into_response());
    };
    let intent = flow.intent;
    if !query
        .state
        .as_deref()
        .is_some_and(|state| flow.matches(state))
    {
        return Ok((session, back(provider, intent, "failed")).into_response());
    }
    if query.error.is_some() {
        return Ok((session, back(provider, intent, "cancelled")).into_response());
    }
    let Some(code) = query
        .code
        .as_deref()
        .filter(|code| !code.is_empty() && code.len() <= 2048)
    else {
        return Ok((session, back(provider, intent, "failed")).into_response());
    };
    let answer = match oauth_sign_in::finish(&ctx, &flow, code, origin.ip.as_deref()).await? {
        Outcome::SignedIn(user) => {
            let device = sign_ins::customer(&ctx, &user, &origin).await;
            let session = session.renew().set_user_id(user.session_id());
            device.remember((session, Redirect::to("/")).into_response())
        }
        Outcome::NeedsLink(pending) => {
            let session = session.insert(LINK_KEY, &pending)?;
            (
                session,
                Redirect::to(&format!("/login/{}", provider.slug())),
            )
                .into_response()
        }
        Outcome::NoAccount => (
            session,
            Redirect::to(&format!("/register?{}=no_account", provider.slug())),
        )
            .into_response(),
        Outcome::Refused(code) => (session, back(provider, intent, code)).into_response(),
    };
    Ok(answer)
}

/// A nonce for one One Tap attempt, bound to this browser's session. It is used up by the
/// next sign-in call, whatever that answers.
#[debug_handler]
async fn one_tap_nonce(State(ctx): State<AppContext>, session: Session) -> Result<Response> {
    if oauth_sign_in::client(&ctx, Provider::Google)
        .await?
        .is_none()
    {
        return Err(coded_error(
            StatusCode::NOT_FOUND,
            "unavailable",
            "unavailable",
        ));
    }
    let nonce = OneTapNonce::issue();
    let session = session.insert(ONE_TAP_KEY, &nonce)?;
    let mut answer = (session, format::json(json!({ "nonce": nonce.value() }))?).into_response();
    answer
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    Ok(answer)
}

/// Signs in or up with the ID token Google One Tap handed the browser. No bot check: the
/// token is signed by Google for this browser's nonce, and the redirect callback has none
/// either; the route is rate limited like it.
#[debug_handler]
async fn one_tap(
    State(ctx): State<AppContext>,
    origin: Origin,
    session: Session,
    Json(params): Json<OneTapParams>,
) -> Result<Response> {
    let nonce = session.get::<OneTapNonce>(ONE_TAP_KEY);
    let session = session.remove(ONE_TAP_KEY).remove(LINK_KEY);
    let failed = |session: Session| {
        (
            session,
            coded_error(StatusCode::BAD_REQUEST, "failed", "failed"),
        )
            .into_response()
    };
    let credential = params.credential.trim();
    let reason = match &nonce {
        None => Some("no_nonce"),
        Some(held) if !held.is_live() => Some("nonce_expired"),
        _ if credential.is_empty() || credential.len() > CREDENTIAL_LIMIT => Some("bad_credential"),
        _ => None,
    };
    let (Some(nonce), None) = (nonce, reason) else {
        tracing::warn!(reason, "One Tap sign-in refused");
        return Ok(failed(session));
    };
    let intent = if params.intent.as_deref() == Some("sign_up") {
        Intent::SignUp
    } else {
        Intent::SignIn
    };
    let language = params
        .lang
        .as_deref()
        .and_then(Language::from_code)
        .unwrap_or(Language::En);
    let outcome = oauth_sign_in::finish_one_tap(
        &ctx,
        &nonce,
        credential,
        intent,
        language,
        origin.ip.as_deref(),
    )
    .await?;
    let answer = match outcome {
        Outcome::SignedIn(user) => {
            let device = sign_ins::customer(&ctx, &user, &origin).await;
            let session = session.renew().set_user_id(user.session_id());
            let body = json!({ "result": "signed_in", "user": CurrentResponse::new(&user) });
            device.remember((session, format::json(body)?).into_response())
        }
        Outcome::NeedsLink(pending) => {
            let session = session.insert(LINK_KEY, &pending)?;
            (session, format::json(json!({ "result": "link_required" }))?).into_response()
        }
        Outcome::NoAccount => {
            (session, format::json(json!({ "result": "no_account" }))?).into_response()
        }
        Outcome::Refused(code) => {
            (session, coded_error(StatusCode::BAD_REQUEST, code, code)).into_response()
        }
    };
    Ok(answer)
}

fn waiting(session: &Session, provider: Provider) -> Result<PendingLink> {
    session
        .get::<PendingLink>(LINK_KEY)
        .filter(|pending| pending.provider == provider && pending.is_live())
        .ok_or_else(no_link)
}

/// The provider account waiting to be linked: the masked address it shares with an account.
#[debug_handler(state = AppContext)]
async fn pending(session: Session, Path(slug): Path<String>) -> Result<Response> {
    let pending = waiting(&session, provider_of(&slug)?)?;
    format::json(json!({ "email": masked(&pending.email) }))
}

/// Links the waiting provider account with the account's password and signs in.
#[debug_handler]
async fn link(
    State(ctx): State<AppContext>,
    origin: Origin,
    session: Session,
    Path(slug): Path<String>,
    Json(params): Json<LinkParams>,
) -> Result<Response> {
    let pending = waiting(&session, provider_of(&slug)?)?;
    match oauth_sign_in::link(&ctx, &pending, &params.password, &origin).await? {
        Ok(user) => {
            let device = sign_ins::customer(&ctx, &user, &origin).await;
            let session = session
                .remove(LINK_KEY)
                .renew()
                .set_user_id(user.session_id());
            let answer = (session, format::json(CurrentResponse::new(&user))?).into_response();
            Ok(device.remember(answer))
        }
        Err(LinkRefusal::WrongPassword) => Err(coded_error(
            StatusCode::BAD_REQUEST,
            "invalid_current_password",
            "invalid_current_password",
        )),
        Err(LinkRefusal::TooManyAttempts) => Err(coded_error(
            StatusCode::TOO_MANY_REQUESTS,
            "too_many_attempts",
            "too_many_attempts",
        )),
        Err(LinkRefusal::Unavailable) => {
            let session = session.remove(LINK_KEY);
            Ok((
                session,
                coded_error(StatusCode::CONFLICT, "link_unavailable", "link_unavailable"),
            )
                .into_response())
        }
    }
}

/// The providers linked to the signed-in account.
#[debug_handler]
async fn identities(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    let linked: Vec<_> = oauth_sign_in::linked(&ctx.db, &user)
        .await?
        .into_iter()
        .map(|entry| {
            json!({
                "provider": entry.provider.slug(),
                "linked_at": entry.linked_at.to_rfc3339(),
                "can_unlink": entry.can_unlink,
            })
        })
        .collect();
    format::json(json!({ "identities": linked }))
}

/// Unlinks a provider, unless it is the account's last way to sign in.
#[debug_handler]
async fn unlink(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    origin: Origin,
    Path(slug): Path<String>,
) -> Result<Response> {
    let provider = provider_of(&slug)?;
    match oauth_sign_in::unlink(&ctx, &user, provider, origin.ip.as_deref()).await? {
        Ok(()) => format::json(json!({})),
        Err(UnlinkRefusal::NotLinked) => Err(no_link()),
        Err(UnlinkRefusal::LastMethod) => Err(coded_error(
            StatusCode::CONFLICT,
            "last_sign_in_method",
            "last_sign_in_method",
        )),
    }
}

/// The visits to the provider and back, and reading the waiting link.
pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/auth")
        .add("/{provider}/start", get(start))
        .add("/{provider}/callback", get(callback))
        .add("/{provider}/link", get(pending))
}

/// Google One Tap: the nonce and the sign-in call; rate limited like the other OAuth routes.
pub fn one_tap_routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/auth/google")
        .add("/one-tap/nonce", get(one_tap_nonce).post(one_tap_nonce))
        .add("/one-tap", post(one_tap))
}

/// The password step; rate limited with the other password routes.
pub fn guarded_routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/auth")
        .add("/{provider}/link", post(link))
}

/// The signed-in account's linked providers.
#[must_use]
pub fn account_routes(ctx: &AppContext) -> Vec<Routes> {
    vec![
        rate_limit::apply_reads(
            ctx,
            Routes::new()
                .prefix("/api/v1/auth")
                .add("/identities", get(identities)),
        ),
        rate_limit::apply_coded(
            ctx,
            Routes::new()
                .prefix("/api/v1/auth")
                .add("/identities/{provider}", delete(unlink)),
        ),
    ]
}
