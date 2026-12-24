//! Google sign-in for clients, under `/api/v1/auth/google`. See `crate::google_sign_in`.
//!
//! `start` and `callback` are page visits, so they answer with redirects to the panel; a
//! problem lands on the sign-in or sign-up page with `google_error=<code>`.

use axum::{
    http::StatusCode,
    response::{IntoResponse, Redirect},
};
use loco_rs::{auth::session::Session, prelude::*};
use serde::Deserialize;
use serde_json::json;

use super::coded_error;
use crate::{
    account_deletion::masked,
    activity::{sign_ins, Origin},
    google_sign_in::{self, Flow, Intent, LinkRefusal, Outcome, PendingLink, FLOW_KEY, LINK_KEY},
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
pub struct LinkParams {
    pub password: String,
}

fn back(intent: Intent, code: &str) -> Redirect {
    Redirect::to(&format!("{}?google_error={code}", intent.page()))
}

#[debug_handler]
async fn start(
    State(ctx): State<AppContext>,
    session: Session,
    Query(query): Query<StartQuery>,
) -> Result<Response> {
    let intent = if query.intent.as_deref() == Some("sign_up") {
        Intent::SignUp
    } else {
        Intent::SignIn
    };
    let Some(client) = google_sign_in::client(&ctx).await? else {
        return Ok(back(intent, "unavailable").into_response());
    };
    let language = query
        .lang
        .as_deref()
        .and_then(Language::from_code)
        .unwrap_or(Language::En);
    let settings = Settings::load(&ctx.config)?;
    let (flow, url) = google_sign_in::start(&settings, &client, intent, language);
    let session = session.remove(LINK_KEY).insert(FLOW_KEY, &flow)?;
    Ok((session, Redirect::to(&url)).into_response())
}

#[debug_handler]
async fn callback(
    State(ctx): State<AppContext>,
    origin: Origin,
    session: Session,
    Query(query): Query<CallbackQuery>,
) -> Result<Response> {
    let flow = session.get::<Flow>(FLOW_KEY);
    // The attempt is used up whatever happens next.
    let session = session.remove(FLOW_KEY);
    let Some(flow) = flow else {
        return Ok((session, back(Intent::SignIn, "failed")).into_response());
    };
    let intent = flow.intent;
    if !query
        .state
        .as_deref()
        .is_some_and(|state| flow.matches(state))
    {
        return Ok((session, back(intent, "failed")).into_response());
    }
    if query.error.is_some() {
        return Ok((session, back(intent, "cancelled")).into_response());
    }
    let Some(code) = query
        .code
        .as_deref()
        .filter(|code| !code.is_empty() && code.len() <= 2048)
    else {
        return Ok((session, back(intent, "failed")).into_response());
    };
    let answer = match google_sign_in::finish(&ctx, &flow, code, origin.ip.as_deref()).await? {
        Outcome::SignedIn(user) => {
            let device = sign_ins::customer(&ctx, &user, &origin).await;
            let session = session.renew().set_user_id(user.session_id());
            device.remember((session, Redirect::to("/")).into_response())
        }
        Outcome::NeedsLink(pending) => {
            let session = session.insert(LINK_KEY, &pending)?;
            (session, Redirect::to("/login/google")).into_response()
        }
        Outcome::NoAccount => {
            (session, Redirect::to("/register?google=no_account")).into_response()
        }
        Outcome::Refused(code) => (session, back(intent, code)).into_response(),
    };
    Ok(answer)
}

fn no_link() -> Error {
    coded_error(StatusCode::NOT_FOUND, "not_found", "not_found")
}

fn waiting(session: &Session) -> Result<PendingLink> {
    session
        .get::<PendingLink>(LINK_KEY)
        .filter(PendingLink::is_live)
        .ok_or_else(no_link)
}

/// The Google account waiting to be linked: the masked address it shares with an account.
#[debug_handler(state = AppContext)]
async fn pending(session: Session) -> Result<Response> {
    let pending = waiting(&session)?;
    format::json(json!({ "email": masked(&pending.email) }))
}

/// Links the waiting Google account with the account's password and signs in.
#[debug_handler]
async fn link(
    State(ctx): State<AppContext>,
    origin: Origin,
    session: Session,
    Json(params): Json<LinkParams>,
) -> Result<Response> {
    let pending = waiting(&session)?;
    match google_sign_in::link(&ctx, &pending, &params.password, &origin).await? {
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

/// The visits to Google and back, and reading the waiting link.
pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/auth/google")
        .add("/start", get(start))
        .add("/callback", get(callback))
        .add("/link", get(pending))
}

/// The password step; rate limited with the other password routes.
pub fn guarded_routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/auth/google")
        .add("/link", post(link))
}
