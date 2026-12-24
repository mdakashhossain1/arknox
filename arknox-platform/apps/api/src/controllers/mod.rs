pub mod admin;
pub mod api_key_auth;
pub mod auth;
pub mod billing;
pub mod content;
pub mod google;
pub mod internal;
pub mod members;
pub mod organizations;
pub mod platform;
pub mod quotation_link;
pub mod store;
pub mod webhooks;

use axum::http::StatusCode;
use loco_rs::{controller::ErrorDetail, Error};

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
