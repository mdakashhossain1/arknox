//! Per-client rate limit for the password and mail endpoints.

use std::result::Result as StdResult;
use std::{
    future::{ready, Future},
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr},
    sync::Arc,
    time::Duration,
};

use axum::{
    body::Body,
    extract::{ConnectInfo, FromRequestParts},
    http::{
        header::{AUTHORIZATION, COOKIE, RETRY_AFTER},
        request::Parts,
        Extensions, HeaderMap, HeaderValue, Request, StatusCode,
    },
    response::{IntoResponse, Response},
};
use governor::middleware::NoOpMiddleware;
use loco_rs::prelude::*;
use serde::Deserialize;
use tokio::time::sleep;
use tower_governor::{
    governor::{GovernorConfig, GovernorConfigBuilder},
    key_extractor::KeyExtractor,
    GovernorError, GovernorLayer,
};

use crate::{controllers::coded_error, identity::token_hash, settings::Settings};

/// How often the counters of clients that went quiet are dropped.
const FORGET_EVERY: Duration = Duration::from_mins(5);

/// Headers with a list of addresses. They never read as one address, so every client would
/// share the proxy's counter, and a client can put its own entry first.
const LIST_HEADERS: [&str; 2] = ["x-forwarded-for", "forwarded"];

#[derive(Debug, Clone, Deserialize)]
pub struct RateLimit {
    /// One more request is allowed every this many seconds.
    pub per_seconds: u64,
    pub burst: u32,
    /// Header set by a trusted proxy, e.g. `cf-connecting-ip`. Leave unset when
    /// clients reach the app directly, or they could pick their own address.
    pub client_ip_header: Option<String>,
    /// Declares that no proxy sits in front; production needs this or the header.
    #[serde(default)]
    pub direct_clients: bool,
}

impl RateLimit {
    #[must_use]
    pub fn client_ip_header(&self) -> Option<&str> {
        self.client_ip_header
            .as_deref()
            .filter(|name| !name.is_empty())
    }

    /// Whether the configured header holds a list instead of one address.
    #[must_use]
    pub fn names_a_list(&self) -> bool {
        self.client_ip_header().is_some_and(|name| {
            LIST_HEADERS
                .iter()
                .any(|list| name.trim().eq_ignore_ascii_case(list))
        })
    }
}

type Refusal = fn(GovernorError) -> Response<Body>;

#[derive(Debug, Clone)]
struct ClientIp {
    header: Option<String>,
}

impl KeyExtractor for ClientIp {
    type Key = IpAddr;

    fn extract<T>(&self, request: &Request<T>) -> StdResult<IpAddr, GovernorError> {
        Ok(bucket(
            client_address(
                self.header.as_deref(),
                request.headers(),
                request.extensions(),
            )
            .unwrap_or(IpAddr::V4(Ipv4Addr::UNSPECIFIED)),
        ))
    }
}

/// The address the trusted proxy names in `header`, or else the peer's.
#[must_use]
pub fn client_address(
    header: Option<&str>,
    headers: &HeaderMap,
    extensions: &Extensions,
) -> Option<IpAddr> {
    let forwarded = header
        .and_then(|name| headers.get(name))
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse().ok());
    forwarded.or_else(|| {
        extensions
            .get::<ConnectInfo<SocketAddr>>()
            .map(|info| info.0.ip())
    })
}

/// The client's address as the audit log records it.
pub struct ClientAddress(pub Option<String>);

impl FromRequestParts<AppContext> for ClientAddress {
    type Rejection = Error;

    fn from_request_parts(
        parts: &mut Parts,
        ctx: &AppContext,
    ) -> impl Future<Output = Result<Self, Self::Rejection>> + Send {
        ready(recorded_address(ctx, parts).map(Self))
    }
}

/// # Errors
///
/// When the settings are malformed.
pub fn recorded_address(ctx: &AppContext, parts: &Parts) -> Result<Option<String>> {
    let settings = Settings::load(&ctx.config)?;
    let header = settings
        .auth_rate_limit
        .as_ref()
        .and_then(RateLimit::client_ip_header);
    Ok(client_address(header, &parts.headers, &parts.extensions)
        .map(|address| address.to_canonical().to_string()))
}

/// One IPv6 subscriber usually holds a whole /64, so that is counted as one client.
#[must_use]
pub const fn bucket(address: IpAddr) -> IpAddr {
    match address.to_canonical() {
        IpAddr::V6(v6) => IpAddr::V6(Ipv6Addr::from_bits(v6.to_bits() & (u128::MAX << 64))),
        v4 @ IpAddr::V4(_) => v4,
    }
}

/// Applies the `settings.auth_rate_limit` config, answering a refusal as `too_many_attempts`;
/// without the config the routes are unlimited.
///
/// # Panics
///
/// At startup, when the setting is present but malformed: running unprotected would be worse.
#[must_use]
pub fn apply(ctx: &AppContext, routes: Routes) -> Routes {
    limit(ctx, routes, refusal)
}

/// Like [`apply`], with its own counters, answering a refusal as `too_many_attempts`.
///
/// # Panics
///
/// As [`apply`].
#[must_use]
pub fn apply_coded(ctx: &AppContext, routes: Routes) -> Routes {
    limit(ctx, routes, refusal)
}

fn refusal(error: GovernorError) -> Response<Body> {
    let mut response = coded_error(
        StatusCode::TOO_MANY_REQUESTS,
        "too_many_attempts",
        "too_many_attempts",
    )
    .into_response();
    if let GovernorError::TooManyRequests { wait_time, headers } = error {
        response.headers_mut().extend(headers.unwrap_or_default());
        response
            .headers_mut()
            .insert(RETRY_AFTER, HeaderValue::from(wait_time));
    }
    response
}

fn limit(ctx: &AppContext, routes: Routes, on_refusal: Refusal) -> Routes {
    let Some(limit) = Settings::load(&ctx.config)
        .expect("settings are malformed")
        .auth_rate_limit
    else {
        return routes;
    };
    let config = GovernorConfigBuilder::default()
        .per_second(limit.per_seconds)
        .burst_size(limit.burst)
        .key_extractor(ClientIp {
            header: limit.client_ip_header().map(str::to_owned),
        })
        .finish()
        .expect("auth_rate_limit needs a positive per_seconds and burst");
    layered(routes, config, on_refusal)
}

/// Adds the limiter to `routes`.
fn layered<K>(
    routes: Routes,
    config: GovernorConfig<K, NoOpMiddleware>,
    on_refusal: Refusal,
) -> Routes
where
    K: KeyExtractor + Send + Sync + 'static,
    K::Key: Send + Sync + 'static,
{
    // The limiter keeps every client it ever saw, so counters that are full again are
    // dropped now and then. Ends when the routes are gone.
    let counters = Arc::downgrade(config.limiter());
    tokio::spawn(async move {
        loop {
            sleep(FORGET_EVERY).await;
            let Some(counters) = counters.upgrade() else {
                return;
            };
            counters.retain_recent();
            counters.shrink_to_fit();
        }
    });
    let layer = GovernorLayer::new(config);
    routes.layer(layer.error_handler(on_refusal))
}

/// The limit on what a signed-in person can read; the `read_rate_limit` block of the settings.
#[derive(Debug, Clone, Deserialize)]
pub struct ReadLimit {
    /// One more request is allowed every this many milliseconds for one session.
    #[serde(default = "default_session_replenish_ms")]
    pub session_replenish_ms: u64,
    #[serde(default = "default_session_burst")]
    pub session_burst: u32,
    /// The same for one client address, whatever sessions it shows. Far looser, as the one
    /// address may be an office; it only stops a script that sends a new session every time.
    #[serde(default = "default_ip_replenish_ms")]
    pub ip_replenish_ms: u64,
    #[serde(default = "default_ip_burst")]
    pub ip_burst: u32,
}

const fn default_session_replenish_ms() -> u64 {
    100
}

const fn default_session_burst() -> u32 {
    30
}

const fn default_ip_replenish_ms() -> u64 {
    20
}

const fn default_ip_burst() -> u32 {
    150
}

#[must_use]
pub const fn default_order_limit() -> ReadLimit {
    ReadLimit {
        session_replenish_ms: 6_000,
        session_burst: 5,
        ip_replenish_ms: 3_000,
        ip_burst: 20,
    }
}

impl Default for ReadLimit {
    fn default() -> Self {
        Self {
            session_replenish_ms: default_session_replenish_ms(),
            session_burst: default_session_burst(),
            ip_replenish_ms: default_ip_replenish_ms(),
            ip_burst: default_ip_burst(),
        }
    }
}

/// The limit on one API key; the `api_key_rate_limit` block of the settings.
#[derive(Debug, Clone, Deserialize)]
pub struct KeyLimit {
    /// One more call is allowed every this many milliseconds for one key.
    #[serde(default = "default_key_replenish_ms")]
    pub replenish_ms: u64,
    #[serde(default = "default_key_burst")]
    pub burst: u32,
}

const fn default_key_replenish_ms() -> u64 {
    50
}

const fn default_key_burst() -> u32 {
    60
}

impl Default for KeyLimit {
    fn default() -> Self {
        Self {
            replenish_ms: default_key_replenish_ms(),
            burst: default_key_burst(),
        }
    }
}

/// Counts a call by the API key it carries, and one without a key by address.
#[derive(Debug, Clone)]
struct KeyOrIp {
    header: Option<String>,
}

impl KeyExtractor for KeyOrIp {
    type Key = String;

    fn extract<T>(&self, request: &Request<T>) -> StdResult<String, GovernorError> {
        let token = request
            .headers()
            .get(AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.strip_prefix("Bearer "))
            .map(str::trim)
            .filter(|token| !token.is_empty());
        Ok(token.map_or_else(
            || {
                let address = client_address(
                    self.header.as_deref(),
                    request.headers(),
                    request.extensions(),
                )
                .unwrap_or(IpAddr::V4(Ipv4Addr::UNSPECIFIED));
                format!("ip:{}", bucket(address))
            },
            |token| format!("key:{}", token_hash(token)),
        ))
    }
}

/// Limits the routes an API key calls, per key and (looser) per address, answering
/// `too_many_attempts`. Applies when `settings.auth_rate_limit` is set.
///
/// # Panics
///
/// As [`apply`].
#[must_use]
pub fn apply_api_keys(ctx: &AppContext, routes: Routes) -> Routes {
    let settings = Settings::load(&ctx.config).expect("settings are malformed");
    let Some(limit) = settings.auth_rate_limit else {
        return routes;
    };
    let header = limit.client_ip_header().map(str::to_owned);
    let per_key = GovernorConfigBuilder::default()
        .per_millisecond(settings.api_key_rate_limit.replenish_ms)
        .burst_size(settings.api_key_rate_limit.burst)
        .key_extractor(KeyOrIp {
            header: header.clone(),
        })
        .finish()
        .expect("api_key_rate_limit needs a positive replenish_ms and burst");
    let per_address = GovernorConfigBuilder::default()
        .per_millisecond(settings.read_rate_limit.ip_replenish_ms)
        .burst_size(settings.read_rate_limit.ip_burst)
        .key_extractor(ClientIp { header })
        .finish()
        .expect("read_rate_limit needs a positive ip_replenish_ms and ip_burst");
    layered(layered(routes, per_key, refusal), per_address, refusal)
}

/// Counts a signed-in person by the session cookie, and anyone else by address.
#[derive(Debug, Clone)]
struct SessionOrIp {
    cookie: String,
    header: Option<String>,
}

impl KeyExtractor for SessionOrIp {
    type Key = String;

    fn extract<T>(&self, request: &Request<T>) -> StdResult<String, GovernorError> {
        let session = request
            .headers()
            .get_all(COOKIE)
            .iter()
            .filter_map(|value| value.to_str().ok())
            .flat_map(|value| value.split(';'))
            .filter_map(|pair| pair.trim().split_once('='))
            .find(|(name, value)| name.ends_with(&self.cookie) && !value.is_empty())
            .map(|(_, value)| value);
        Ok(session.map_or_else(
            || {
                let address = client_address(
                    self.header.as_deref(),
                    request.headers(),
                    request.extensions(),
                )
                .unwrap_or(IpAddr::V4(Ipv4Addr::UNSPECIFIED));
                format!("ip:{}", bucket(address))
            },
            |value| format!("session:{}", &value[..value.len().min(256)]),
        ))
    }
}

/// Limits what the routes of a signed-in person may be asked, per session and per address.
///
/// Answers `too_many_attempts`. A second limit for the whole session, apart from the
/// counters of [`apply_coded`]. Applies when `settings.auth_rate_limit` is set.
///
/// # Panics
///
/// As [`apply`].
#[must_use]
pub fn apply_reads(ctx: &AppContext, routes: Routes) -> Routes {
    let reads = Settings::load(&ctx.config)
        .expect("settings are malformed")
        .read_rate_limit;
    per_session_and_address(ctx, routes, &reads)
}

/// Limits the routes that open a payment at a gateway, per session and per address, with the
/// `order_rate_limit` block of the settings, which is far tighter than the one for reads.
///
/// # Panics
///
/// As [`apply`].
#[must_use]
pub fn apply_orders(ctx: &AppContext, routes: Routes) -> Routes {
    let orders = Settings::load(&ctx.config)
        .expect("settings are malformed")
        .order_rate_limit;
    per_session_and_address(ctx, routes, &orders)
}

fn per_session_and_address(ctx: &AppContext, routes: Routes, reads: &ReadLimit) -> Routes {
    let settings = Settings::load(&ctx.config).expect("settings are malformed");
    let Some(limit) = settings.auth_rate_limit else {
        return routes;
    };
    let cookie = ctx
        .config
        .auth
        .as_ref()
        .and_then(|auth| auth.session.as_ref())
        .and_then(|session| session.cookie_name.clone())
        .unwrap_or_else(|| "loco_session".to_owned());
    let header = limit.client_ip_header().map(str::to_owned);
    let per_session = GovernorConfigBuilder::default()
        .per_millisecond(reads.session_replenish_ms)
        .burst_size(reads.session_burst)
        .key_extractor(SessionOrIp {
            cookie,
            header: header.clone(),
        })
        .finish()
        .expect("read_rate_limit needs a positive session_replenish_ms and session_burst");
    let per_address = GovernorConfigBuilder::default()
        .per_millisecond(reads.ip_replenish_ms)
        .burst_size(reads.ip_burst)
        .key_extractor(ClientIp { header })
        .finish()
        .expect("read_rate_limit needs a positive ip_replenish_ms and ip_burst");
    let routes = layered(routes, per_session, refusal);
    layered(routes, per_address, refusal)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(address: &str) -> IpAddr {
        bucket(address.parse().unwrap())
    }

    #[test]
    fn ipv6_clients_are_keyed_by_their_64_bit_prefix() {
        assert_eq!(key("2001:db8:1:2::1"), key("2001:db8:1:2:ffff::9"));
        assert_ne!(key("2001:db8:1:2::1"), key("2001:db8:1:3::1"));
    }

    #[test]
    fn ipv4_clients_are_keyed_by_their_full_address() {
        assert_ne!(key("203.0.113.1"), key("203.0.113.2"));
        assert_eq!(key("::ffff:203.0.113.1"), key("203.0.113.1"));
    }
}
