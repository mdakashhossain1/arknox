//! Refuses input no route can use, before any route sees it.
//!
//! A NUL character in the path, the query or a JSON text (the database cannot store one, so it would answer 500), and a JSON
//! body past the limit, answered `413` instead of the framework's `400`.

use axum::{
    body::{to_bytes, Body},
    extract::Request,
    http::{
        header::{CONTENT_LENGTH, CONTENT_TYPE},
        StatusCode,
    },
    middleware::Next,
    response::{IntoResponse, Response},
};

use crate::controllers::coded_error;

/// Staff routes set their own larger limits and answer their own 413 to admitted sessions.
const STAFF_PREFIX: &str = "/api/v1/admin/";
/// The MCP endpoint takes base64 images, so it has its own, larger limit.
const MCP_PATH: &str = "/api/v1/mcp";

/// The largest JSON body; the same as `limit_payload` in the configuration.
pub const JSON_BODY_LIMIT: usize = 1024 * 1024;

fn refuse(status: StatusCode, code: &str) -> Response {
    coded_error(status, code, code).into_response()
}

fn percent_encoded_nul(text: &str) -> bool {
    text.contains('\0') || text.to_ascii_lowercase().contains("%00")
}

/// Whether a JSON text holds a NUL byte, or the escape `\u0000` that is not itself escaped.
#[must_use]
pub fn json_has_nul(bytes: &[u8]) -> bool {
    let mut at = 0;
    while at < bytes.len() {
        match bytes[at] {
            0 => return true,
            b'\\' => {
                let escape = bytes.get(at + 1..at + 6);
                if escape.is_some_and(|escape| {
                    escape[0] == b'u' && escape[1..].eq_ignore_ascii_case(b"0000")
                }) {
                    return true;
                }
                at += 2;
            }
            _ => at += 1,
        }
    }
    false
}

pub async fn guard(request: Request, next: Next) -> Response {
    let uri = request.uri();
    if percent_encoded_nul(uri.path()) || uri.query().is_some_and(percent_encoded_nul) {
        return refuse(StatusCode::BAD_REQUEST, "invalid_request");
    }
    let is_json = request
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.to_ascii_lowercase().starts_with("application/json"));
    if !is_json {
        return next.run(request).await;
    }
    let declared = request
        .headers()
        .get(CONTENT_LENGTH)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse::<usize>().ok());
    let staff = request.uri().path().starts_with(STAFF_PREFIX) || request.uri().path() == MCP_PATH;
    let oversize = declared.is_some_and(|length| length > JSON_BODY_LIMIT);
    if staff && oversize {
        return next.run(request).await;
    }
    if oversize {
        return refuse(StatusCode::PAYLOAD_TOO_LARGE, "payload_too_large");
    }
    let (parts, body) = request.into_parts();
    let Ok(bytes) = to_bytes(body, JSON_BODY_LIMIT).await else {
        return refuse(StatusCode::PAYLOAD_TOO_LARGE, "payload_too_large");
    };
    if json_has_nul(&bytes) {
        return refuse(StatusCode::BAD_REQUEST, "invalid_request");
    }
    next.run(Request::from_parts(parts, Body::from(bytes)))
        .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_nul_in_a_json_text_is_found_but_a_typed_backslash_is_not() {
        assert!(json_has_nul(br#"{"email":"a\u0000b"}"#));
        assert!(json_has_nul(b"{\"a\":\"b\0\"}"));
        assert!(!json_has_nul(br#"{"note":"type \\u0000 to end"}"#));
        assert!(!json_has_nul(br#"{"note":"line\nbreak \u00e9"}"#));
    }

    #[test]
    fn an_encoded_nul_in_an_address_is_found() {
        assert!(percent_encoded_nul("/content/posts/%00"));
        assert!(percent_encoded_nul("/a%2500/%00x"));
        assert!(!percent_encoded_nul("/content/posts/100"));
        assert!(!percent_encoded_nul("/a%2500"));
    }
}
