//! Per-client rate limit for the password and mail endpoints.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use axum::{extract::ConnectInfo, http::Request};
use loco_rs::prelude::*;
use serde::Deserialize;
use tower_governor::{
    governor::GovernorConfigBuilder, key_extractor::KeyExtractor, GovernorError, GovernorLayer,
};

#[derive(Debug, Clone, Deserialize)]
pub struct RateLimit {
    /// One more request is allowed every this many seconds.
    pub per_seconds: u64,
    pub burst: u32,
    /// Header set by a trusted proxy, e.g. `cf-connecting-ip`. Leave unset when
    /// clients reach the app directly, or they could pick their own address.
    pub client_ip_header: Option<String>,
}

#[derive(Debug, Clone)]
struct ClientIp {
    header: Option<String>,
}

impl KeyExtractor for ClientIp {
    type Key = IpAddr;

    fn extract<T>(&self, request: &Request<T>) -> std::result::Result<IpAddr, GovernorError> {
        let forwarded = self
            .header
            .as_ref()
            .and_then(|name| request.headers().get(name))
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.parse().ok());
        let peer = request
            .extensions()
            .get::<ConnectInfo<SocketAddr>>()
            .map(|info| info.0.ip());
        Ok(forwarded
            .or(peer)
            .unwrap_or(IpAddr::V4(Ipv4Addr::UNSPECIFIED)))
    }
}

/// Applies the `settings.auth_rate_limit` config; without it the routes are unlimited.
///
/// # Panics
///
/// At startup, when the setting is present but malformed: running unprotected would be worse.
#[must_use]
pub fn apply(ctx: &AppContext, routes: Routes) -> Routes {
    let Some(limit) = ctx
        .config
        .settings
        .as_ref()
        .and_then(|settings| settings.get("auth_rate_limit"))
        .map(|value| {
            serde_json::from_value::<RateLimit>(value.clone())
                .expect("settings.auth_rate_limit is malformed")
        })
    else {
        return routes;
    };
    let config = GovernorConfigBuilder::default()
        .per_second(limit.per_seconds)
        .burst_size(limit.burst)
        .key_extractor(ClientIp {
            header: limit.client_ip_header,
        })
        .finish()
        .expect("auth_rate_limit needs a positive per_seconds and burst");
    routes.layer(GovernorLayer::new(config))
}
