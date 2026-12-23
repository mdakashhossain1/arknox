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
        header::RETRY_AFTER, request::Parts, Extensions, HeaderMap, HeaderValue, Request,
        StatusCode,
    },
    response::{IntoResponse, Response},
};
use loco_rs::prelude::*;
use serde::Deserialize;
use tokio::time::sleep;
use tower_governor::{
    governor::GovernorConfigBuilder, key_extractor::KeyExtractor, GovernorError, GovernorLayer,
};

use crate::{controllers::coded_error, settings::Settings};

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

/// Applies the `settings.auth_rate_limit` config; without it the routes are unlimited.
///
/// # Panics
///
/// At startup, when the setting is present but malformed: running unprotected would be worse.
#[must_use]
pub fn apply(ctx: &AppContext, routes: Routes) -> Routes {
    limit(ctx, routes, None)
}

/// Like [`apply`], with its own counters, answering a refusal as `too_many_attempts`.
///
/// # Panics
///
/// As [`apply`].
#[must_use]
pub fn apply_coded(ctx: &AppContext, routes: Routes) -> Routes {
    limit(ctx, routes, Some(refusal))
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

fn limit(ctx: &AppContext, routes: Routes, on_refusal: Option<Refusal>) -> Routes {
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
    // The limiter keeps every address it ever saw, so counters that are full again are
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
    match on_refusal {
        Some(handler) => routes.layer(layer.error_handler(handler)),
        None => routes.layer(layer),
    }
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
