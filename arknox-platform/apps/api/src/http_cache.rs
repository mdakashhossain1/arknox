//! Conditional answers for public pages: an `ETag`, and `304 Not Modified` when the caller
//! already holds the same bytes, so a revalidation costs neither a body nor a storage read.

use axum::{
    body::Body,
    extract::Request,
    http::{
        header::{CACHE_CONTROL, CONTENT_TYPE, ETAG, IF_NONE_MATCH, VARY},
        HeaderMap, HeaderValue, StatusCode,
    },
    middleware::Next,
    response::Response,
};
use loco_rs::{Error, Result};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::fmt::Write;

/// A strong validator for these bytes.
#[must_use]
pub fn etag(bytes: &[u8]) -> String {
    format!("\"{}\"", short_hex(&Sha256::digest(bytes)))
}

/// The first 16 bytes of a digest as lower-case hex.
#[must_use]
pub fn short_hex(digest: &[u8]) -> String {
    digest
        .iter()
        .take(16)
        .fold(String::new(), |mut text, byte| {
            let _ = write!(text, "{byte:02x}");
            text
        })
}

/// Whether the caller's `If-None-Match` names `etag` (or is `*`).
#[must_use]
pub fn is_current(request: &HeaderMap, etag: &str) -> bool {
    request
        .get_all(IF_NONE_MATCH)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(','))
        .map(str::trim)
        .any(|candidate| {
            candidate == "*" || candidate.strip_prefix("W/").unwrap_or(candidate) == etag
        })
}

/// `304` with the validator and the caching rule, no body.
///
/// # Errors
///
/// When the response cannot be built.
pub fn not_modified(etag: &str, cache_control: &'static str) -> Result<Response> {
    Response::builder()
        .status(StatusCode::NOT_MODIFIED)
        .header(ETAG, etag)
        .header(CACHE_CONTROL, HeaderValue::from_static(cache_control))
        .body(Body::empty())
        .map_err(|err| Error::Message(err.to_string()))
}

/// The value as JSON, answered `304` when the caller holds this exact answer.
///
/// # Errors
///
/// When the value cannot be written as JSON.
pub fn json<T: Serialize>(
    request: &HeaderMap,
    value: &T,
    cache_control: &'static str,
) -> Result<Response> {
    let bytes = serde_json::to_vec(value)?;
    let etag = etag(&bytes);
    if is_current(request, &etag) {
        return not_modified(&etag, cache_control);
    }
    Response::builder()
        .header(CONTENT_TYPE, "application/json")
        .header(ETAG, etag)
        .header(CACHE_CONTROL, HeaderValue::from_static(cache_control))
        .body(Body::from(bytes))
        .map_err(|err| Error::Message(err.to_string()))
}

/// Gives every `/api/v1` answer that sets no `Cache-Control` of its own `private, no-store`,
/// so no browser or edge keeps one person's data for the next. Public routes name their own.
pub async fn no_store_by_default(request: Request, next: Next) -> Response {
    let api = request.uri().path().starts_with("/api/v1");
    let mut response = next.run(request).await;
    if api && !response.headers().contains_key(CACHE_CONTROL) {
        let headers = response.headers_mut();
        headers.insert(CACHE_CONTROL, HeaderValue::from_static("private, no-store"));
        headers.append(VARY, HeaderValue::from_static("Cookie"));
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_matching_validator_is_current() {
        let tag = etag(b"hello");
        let mut headers = HeaderMap::new();
        assert!(!is_current(&headers, &tag));
        headers.insert(IF_NONE_MATCH, HeaderValue::from_str(&tag).unwrap());
        assert!(is_current(&headers, &tag));
        headers.insert(
            IF_NONE_MATCH,
            HeaderValue::from_str(&format!("\"other\", W/{tag}")).unwrap(),
        );
        assert!(is_current(&headers, &tag));
        headers.insert(IF_NONE_MATCH, HeaderValue::from_static("\"other\""));
        assert!(!is_current(&headers, &tag));
        assert_ne!(etag(b"a"), etag(b"b"));
    }
}
