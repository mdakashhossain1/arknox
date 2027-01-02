pub mod admin;
pub mod api_key_auth;
pub mod attention;
pub mod auth;
pub mod billing;
pub mod contact;
pub mod content;
pub mod hosting;
pub mod internal;
pub mod kyc;
pub mod mcp;
pub mod members;
pub mod oauth;
pub mod organizations;
pub mod platform;
pub mod quotation_link;
pub mod receipt_check;
pub mod store;
pub mod tour;
pub mod webhooks;

use axum::http::{header, HeaderValue, StatusCode};
use loco_rs::{controller::ErrorDetail, prelude::Response, Error};

/// An answer that holds one person's data: no cache keeps it.
pub(crate) fn private(mut response: Response) -> Response {
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("private, no-store"),
    );
    response
}

pub(crate) fn coded_error(status: StatusCode, code: &str, description: &str) -> Error {
    Error::CustomError(status, ErrorDetail::new(code, description))
}

/// An `ILIKE` pattern for text that contains `part` literally.
pub(crate) fn contains_pattern(part: &str) -> String {
    // Backslash is PostgreSQL's default LIKE escape.
    let literal = part
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");
    format!("%{literal}%")
}
