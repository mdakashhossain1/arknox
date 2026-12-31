//! Platform settings: maintenance mode, the public social links and the bot check
//! (Cloudflare Turnstile). See `docs/specs/account-extras.md`.
//!
//! Staff change them in the admin (owner only); clients, the panel and the website read
//! them through `GET /api/v1/platform`.

use std::{
    collections::BTreeMap,
    future::Future,
    sync::Mutex,
    time::{Duration, Instant},
};

use axum::{
    extract::{Request, State},
    http::{HeaderMap, Method, StatusCode},
    middleware::{from_fn_with_state, Next},
    response::Response,
};
use loco_rs::{environment::Environment, prelude::*};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::{
    controllers::coded_error,
    jobs::google::{self, Body},
    models::{
        platform_settings::{self, BOT_CHECK_SECRET_CONTEXT},
        social_links,
    },
    oauth_sign_in::{self, Provider},
    pdf::labels::Language,
    settings::Settings,
    staff_access,
};

/// Platforms a social link may point to; the website draws each one's icon.
pub const PLATFORMS: [&str; 7] = [
    "facebook",
    "instagram",
    "x",
    "linkedin",
    "youtube",
    "github",
    "whatsapp",
];
/// The longest maintenance heading and message, in characters.
pub const TITLE_LIMIT: usize = 120;
pub const MESSAGE_LIMIT: usize = 500;
/// The longest Turnstile token Cloudflare issues.
const TOKEN_LIMIT: usize = 2048;
/// The header that carries the Turnstile token, named as Cloudflare names its form field.
pub const BOT_CHECK_HEADER: &str = "cf-turnstile-response";
/// How long a server instance trusts the maintenance switch it last read.
const MAINTENANCE_TTL: Duration = Duration::from_secs(5);

/// The maintenance text in one language.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
pub struct Text {
    pub title: String,
    pub message: String,
}

/// The maintenance text by language code. English is required; Hindi and Arabic fall back
/// to it when left empty.
pub type Texts = BTreeMap<String, Text>;

/// The single settings row.
///
/// # Errors
///
/// On a database error.
pub async fn row<C: ConnectionTrait>(db: &C) -> Result<platform_settings::Model> {
    platform_settings::Entity::find_by_id(1_i16)
        .one(db)
        .await?
        .ok_or_else(|| Error::Message("platform_settings has no row".to_owned()))
}

/// The stored texts, with anything malformed left out.
#[must_use]
pub fn texts(row: &platform_settings::Model) -> Texts {
    serde_json::from_value(row.maintenance_text.clone()).unwrap_or_default()
}

/// Cleans texts from the admin: English needs both parts; another language is kept only
/// when both parts are given. Answers `None` when the texts are not acceptable.
#[must_use]
pub fn clean_texts(input: &Texts) -> Option<Texts> {
    let mut clean = Texts::new();
    for language in [Language::En, Language::Hi, Language::Ar] {
        let Some(text) = input.get(language.code()) else {
            if language == Language::En {
                return None;
            }
            continue;
        };
        let title = text.title.trim();
        let message = text.message.trim();
        if title.is_empty() && message.is_empty() && language != Language::En {
            continue;
        }
        let fits = |value: &str, limit: usize| {
            !value.is_empty() && value.chars().count() <= limit && !value.contains(['<', '>'])
        };
        if !fits(title, TITLE_LIMIT) || !fits(message, MESSAGE_LIMIT) {
            return None;
        }
        clean.insert(
            language.code().to_owned(),
            Text {
                title: title.to_owned(),
                message: message.to_owned(),
            },
        );
    }
    (input.keys().all(|key| Language::from_code(key).is_some())).then_some(clean)
}

/// The text to show in `language`, or the English one.
#[must_use]
pub fn text_in(texts: &Texts, language: Language) -> Text {
    texts
        .get(language.code())
        .or_else(|| texts.get(Language::En.code()))
        .cloned()
        .unwrap_or_default()
}

static MAINTENANCE: Mutex<Option<(bool, Instant)>> = Mutex::new(None);

/// Drops the remembered maintenance switch, after staff change it.
pub fn forget_maintenance() {
    forget_status();
    if let Ok(mut cached) = MAINTENANCE.lock() {
        *cached = None;
    }
}

/// Whether maintenance mode is on. Each instance remembers the answer for a few seconds,
/// except in tests, where every request reads the row.
///
/// # Errors
///
/// On a database error.
pub async fn maintenance_on(ctx: &AppContext) -> Result<bool> {
    let cache = ctx.environment != Environment::Test;
    if cache {
        if let Ok(cached) = MAINTENANCE.lock() {
            if let Some((on, at)) = *cached {
                if at.elapsed() < MAINTENANCE_TTL {
                    return Ok(on);
                }
            }
        }
    }
    let on = row(&ctx.db).await?.maintenance_on;
    if cache {
        if let Ok(mut cached) = MAINTENANCE.lock() {
            *cached = Some((on, Instant::now()));
        }
    }
    Ok(on)
}

fn in_maintenance() -> Error {
    coded_error(
        StatusCode::SERVICE_UNAVAILABLE,
        "maintenance",
        "maintenance",
    )
}

async fn guard(State(ctx): State<AppContext>, request: Request, next: Next) -> Result<Response> {
    if maintenance_on(&ctx).await? {
        return Err(in_maintenance());
    }
    Ok(next.run(request).await)
}

/// Client routes answer `503 maintenance` while maintenance mode is on. Sign-in and the
/// account routes, the status itself, staff routes and webhooks are not wrapped.
#[must_use]
pub fn during_maintenance(ctx: &AppContext, routes: Routes) -> Routes {
    routes.layer(from_fn_with_state(ctx.clone(), guard))
}

/// The bot check's keys when it is required and both keys are set; otherwise `None` and
/// the forms take no token.
///
/// # Errors
///
/// On a database error.
pub async fn bot_check_keys(ctx: &AppContext) -> Result<Option<(String, String)>> {
    let settings = row(&ctx.db).await?;
    Ok(settings
        .bot_check_required
        .then(|| stored_keys(ctx, &settings))
        .flatten())
}

/// The same keys when staff sign-in has its own switch on and both keys are set.
///
/// # Errors
///
/// On a database error.
pub async fn staff_bot_check_keys(ctx: &AppContext) -> Result<Option<(String, String)>> {
    let settings = row(&ctx.db).await?;
    Ok(settings
        .bot_check_staff_required
        .then(|| stored_keys(ctx, &settings))
        .flatten())
}

/// Whether both keys are stored and readable, whichever switches are on.
///
/// # Errors
///
/// On a database error.
pub async fn bot_check_configured(ctx: &AppContext) -> Result<bool> {
    let settings = row(&ctx.db).await?;
    Ok(stored_keys(ctx, &settings).is_some())
}

fn stored_keys(ctx: &AppContext, settings: &platform_settings::Model) -> Option<(String, String)> {
    if settings.bot_check_site_key.is_empty() {
        return None;
    }
    let sealed = settings.bot_check_secret.as_deref()?;
    let Some(secret) = staff_access::keys(ctx)
        .ok()
        .and_then(|keys| keys.decrypt(sealed, BOT_CHECK_SECRET_CONTEXT))
        .and_then(|plain| String::from_utf8(plain).ok())
    else {
        tracing::error!("the stored Turnstile secret cannot be read with the staff keys");
        return None;
    };
    Some((settings.bot_check_site_key.clone(), secret))
}

fn bot_check_failed() -> Error {
    coded_error(
        StatusCode::BAD_REQUEST,
        "bot_check_failed",
        "bot_check_failed",
    )
}

#[derive(Deserialize)]
struct Verdict {
    success: bool,
}

/// Asks Cloudflare whether the form's Turnstile token is good. Does nothing while the bot
/// check is off.
///
/// # Errors
///
/// `bot_check_failed` for a missing, malformed or refused token, or when Cloudflare cannot
/// be reached (the form is refused rather than let through unchecked).
pub async fn verify_bot(ctx: &AppContext, headers: &HeaderMap, ip: Option<&str>) -> Result<()> {
    match bot_check_keys(ctx).await? {
        Some((_, secret)) => check_token(ctx, &secret, headers, ip).await,
        None => Ok(()),
    }
}

/// [`verify_bot`] for staff sign-in, which has its own switch.
///
/// # Errors
///
/// As [`verify_bot`].
pub async fn verify_staff_bot(
    ctx: &AppContext,
    headers: &HeaderMap,
    ip: Option<&str>,
) -> Result<()> {
    match staff_bot_check_keys(ctx).await? {
        Some((_, secret)) => check_token(ctx, &secret, headers, ip).await,
        None => Ok(()),
    }
}

async fn check_token(
    ctx: &AppContext,
    secret: &str,
    headers: &HeaderMap,
    ip: Option<&str>,
) -> Result<()> {
    let token = headers
        .get(BOT_CHECK_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|token| !token.is_empty() && token.len() <= TOKEN_LIMIT)
        .ok_or_else(bot_check_failed)?;
    let url = Settings::load(&ctx.config)?.turnstile_verify_url;
    let mut body = json!({ "secret": secret, "response": token });
    if let Some(ip) = ip {
        body["remoteip"] = Value::from(ip);
    }
    let verdict = match google::call(Method::POST, &url, &[], Body::Json(body)).await {
        Ok((status, bytes)) if status.is_success() => {
            serde_json::from_slice::<Verdict>(&bytes).is_ok_and(|verdict| verdict.success)
        }
        Ok((status, _)) => {
            tracing::warn!(%status, "Turnstile refused the verification call");
            false
        }
        Err(err) => {
            tracing::warn!(error = %err, "could not reach Turnstile");
            false
        }
    };
    if verdict {
        Ok(())
    } else {
        Err(bot_check_failed())
    }
}

/// The links staff turned on, oldest first.
///
/// # Errors
///
/// On a database error.
pub async fn links<C: ConnectionTrait>(
    db: &C,
    shown_only: bool,
) -> Result<Vec<social_links::Model>> {
    let mut query = social_links::Entity::find();
    if shown_only {
        query = query.filter(social_links::Column::Active.eq(true));
    }
    Ok(query
        .order_by_asc(social_links::Column::CreatedAt)
        .order_by_asc(social_links::Column::Id)
        .all(db)
        .await?)
}

/// A link's address when it is an https URL with a host and nothing that could break out of
/// an attribute.
#[must_use]
pub fn clean_url(url: &str) -> Option<String> {
    let url = url.trim();
    let rest = url.strip_prefix("https://")?;
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let fine = !host.is_empty()
        && host.contains('.')
        && !host.contains('@')
        && url.chars().count() <= 300
        && !url.chars().any(|c| {
            c.is_whitespace() || c.is_control() || matches!(c, '<' | '>' | '"' | '\'' | '`')
        });
    fine.then(|| url.to_owned())
}

/// How long an instance reuses the public status it last built for a language.
const STATUS_TTL: Duration = Duration::from_secs(10);

static STATUS: Mutex<BTreeMap<&'static str, (Value, Instant)>> = Mutex::new(BTreeMap::new());

/// The public status, built at most once per [`STATUS_TTL`] for each language on an instance.
///
/// A crowd of page loads costs the database one set of reads. Staff changes reach every
/// instance within that time. Tests read it fresh every time.
///
/// # Errors
///
/// On a database error.
pub async fn cached_status(ctx: &AppContext, language: Language) -> Result<Value> {
    let cache = ctx.environment != Environment::Test;
    if cache {
        if let Some(value) = STATUS
            .lock()
            .ok()
            .and_then(|kept| fresh(&kept, language.code(), STATUS_TTL, Instant::now()))
        {
            return Ok(value);
        }
    }
    let value = status(ctx, language).await?;
    if cache {
        if let Ok(mut kept) = STATUS.lock() {
            kept.insert(language.code(), (value.clone(), Instant::now()));
        }
    }
    Ok(value)
}

fn fresh(
    kept: &BTreeMap<&'static str, (Value, Instant)>,
    key: &str,
    ttl: Duration,
    now: Instant,
) -> Option<Value> {
    kept.get(key)
        .filter(|(_, at)| now.saturating_duration_since(*at) < ttl)
        .map(|(value, _)| value.clone())
}

/// Drops the remembered public status, after staff change what it shows.
pub fn forget_status() {
    if let Ok(mut kept) = STATUS.lock() {
        kept.clear();
    }
}

/// What `GET /api/v1/platform` answers: everything here is public.
///
/// # Errors
///
/// On a database error.
pub async fn status(ctx: &AppContext, language: Language) -> Result<Value> {
    let settings = row(&ctx.db).await?;
    let maintenance = if settings.maintenance_on {
        let text = text_in(&texts(&settings), language);
        json!({ "on": true, "title": text.title, "message": text.message })
    } else {
        json!({ "on": false })
    };
    let links: Vec<Value> = links(&ctx.db, true)
        .await?
        .into_iter()
        .map(|link| json!({ "platform": link.platform, "url": link.url }))
        .collect();
    let bot_check = bot_check_keys(ctx)
        .await?
        .map(|(site_key, _)| json!({ "site_key": site_key }));
    let staff_bot_check = staff_bot_check_keys(ctx)
        .await?
        .map(|(site_key, _)| json!({ "site_key": site_key }));
    let mut providers = Vec::new();
    for provider in Provider::ALL {
        let ready = oauth_sign_in::client(ctx, provider).await?.is_some();
        providers.push((provider.slug(), Value::Bool(ready)));
    }
    let google_one_tap = oauth_sign_in::client(ctx, Provider::Google)
        .await?
        .map(|client| json!({ "client_id": client.id }));
    let billing = crate::models::billing_settings::Model::get(&ctx.db).await?;
    let mut status = json!({
        "google_one_tap": google_one_tap,
        "maintenance": maintenance,
        "fiscal_year_start_month": billing.fiscal_year_start_month,
        "time_zone": billing.time_zone,
        "links": links,
        "bot_check": bot_check,
        "staff_bot_check": staff_bot_check,
        "phone_verification": crate::phone_verification::available(ctx)?,
    });
    if let Some(object) = status.as_object_mut() {
        object.extend(
            providers
                .into_iter()
                .map(|(slug, ready)| (slug.to_owned(), ready)),
        );
    }
    Ok(status)
}

/// Runs `work` and forgets the remembered maintenance switch afterwards, whatever came of it.
///
/// # Errors
///
/// Whatever `work` answers.
pub async fn changing_maintenance<T>(work: impl Future<Output = Result<T>>) -> Result<T> {
    let done = work.await;
    forget_maintenance();
    done
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_remembered_status_is_reused_until_it_expires() {
        let started = Instant::now();
        let mut kept = BTreeMap::new();
        kept.insert("en", (json!({ "links": [] }), started));
        let ttl = Duration::from_secs(10);
        assert_eq!(
            fresh(&kept, "en", ttl, started + Duration::from_secs(9)),
            Some(json!({ "links": [] }))
        );
        assert_eq!(
            fresh(&kept, "en", ttl, started + Duration::from_secs(10)),
            None
        );
        assert_eq!(fresh(&kept, "hi", ttl, started), None);
    }
}
