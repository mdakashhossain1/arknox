//! Per-client rate limit for the password and mail endpoints.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

use axum::{extract::ConnectInfo, http::Request};
use loco_rs::prelude::*;
use serde::Deserialize;
use tower_governor::{
    governor::GovernorConfigBuilder, key_extractor::KeyExtractor, GovernorError, GovernorLayer,
};

use crate::settings::Settings;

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
        Ok(bucket(
            forwarded
                .or(peer)
                .unwrap_or(IpAddr::V4(Ipv4Addr::UNSPECIFIED)),
        ))
    }
}

/// One IPv6 subscriber usually holds a whole /64, so that is counted as one client.
const fn bucket(address: IpAddr) -> IpAddr {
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
    routes.layer(GovernorLayer::new(config))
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
