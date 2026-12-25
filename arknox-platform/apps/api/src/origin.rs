//! Refuses requests that did not come through our own edge, when `ORIGIN_SECRET` is set.
//!
//! The Cloudflare Workers add the secret in `x-origin-secret`. Without the check the service's
//! own address would skip the edge limits and let anyone name their client address. With no
//! secret configured nothing changes, so development and tests stay open.

use std::sync::Arc;

use axum::{
    extract::{Request, State},
    http::{header::HeaderName, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
};
use sha2::{Digest, Sha256};

use crate::{controllers::coded_error, initializers::rate_limit::RateLimit, settings::Settings};

pub const HEADER: &str = "x-origin-secret";
pub const REFUSAL: &str = "origin_not_allowed";

/// Google calls the internal routes itself and proves who it is with its own token; the
/// platform's health pings come with nothing.
const OPEN_PREFIXES: [&str; 1] = ["/internal/"];
const OPEN_PATHS: [&str; 3] = ["/_ping", "/_health", "/_readiness"];

#[derive(Debug, Clone)]
pub struct OriginGuard {
    digest: Option<[u8; 32]>,
    forwarded: Vec<HeaderName>,
}

impl OriginGuard {
    /// `forwarded` are the headers a trusted proxy sets (client address, country); they are
    /// believed only on requests that carried the secret.
    #[must_use]
    pub fn new(secret: Option<&str>, forwarded: &[&str]) -> Self {
        Self {
            digest: secret.map(|secret| Sha256::digest(secret.as_bytes()).into()),
            forwarded: forwarded
                .iter()
                .filter_map(|name| HeaderName::try_from(*name).ok())
                .collect(),
        }
    }

    #[must_use]
    pub fn from_settings(settings: &Settings) -> Self {
        let address = settings
            .auth_rate_limit
            .as_ref()
            .and_then(RateLimit::client_ip_header);
        let forwarded: Vec<&str> = address
            .into_iter()
            .chain(settings.client_country_header())
            .collect();
        Self::new(settings.origin_secret(), &forwarded)
    }

    fn matches(&self, given: &[u8]) -> bool {
        let Some(expected) = self.digest else {
            return true;
        };
        let given: [u8; 32] = Sha256::digest(given).into();
        expected
            .iter()
            .zip(given)
            .fold(0_u8, |difference, (left, right)| {
                difference | (left ^ right)
            })
            == 0
    }
}

fn is_open(path: &str) -> bool {
    OPEN_PATHS.contains(&path) || OPEN_PREFIXES.iter().any(|prefix| path.starts_with(prefix))
}

pub async fn guard(
    State(origin): State<Arc<OriginGuard>>,
    mut request: Request,
    next: Next,
) -> Response {
    if origin.digest.is_none() {
        return next.run(request).await;
    }
    if is_open(request.uri().path()) {
        for name in &origin.forwarded {
            request.headers_mut().remove(name);
        }
        return next.run(request).await;
    }
    let passed = request
        .headers()
        .get(HEADER)
        .is_some_and(|value| origin.matches(value.as_bytes()));
    if !passed {
        return coded_error(StatusCode::FORBIDDEN, REFUSAL, REFUSAL).into_response();
    }
    request.headers_mut().remove(HEADER);
    next.run(request).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_exact_secret_matches() {
        let origin = OriginGuard::new(Some("a-long-origin-secret"), &[]);
        assert!(origin.matches(b"a-long-origin-secret"));
        assert!(!origin.matches(b"a-long-origin-secreT"));
        assert!(!origin.matches(b""));
        assert!(OriginGuard::new(None, &[]).matches(b"anything"));
    }

    #[test]
    fn google_and_health_routes_are_open() {
        for path in ["/internal/jobs/x", "/internal/schedules/daily", "/_health"] {
            assert!(is_open(path), "{path}");
        }
        for path in ["/api/v1/auth/login", "/internalx", "/_health/x", "/"] {
            assert!(!is_open(path), "{path}");
        }
    }
}
