pub mod api_key_auth;
pub mod auth;
pub mod organizations;

use axum::http::StatusCode;
use loco_rs::{controller::ErrorDetail, Error};

fn coded_error(status: StatusCode, code: &str, description: &str) -> Error {
    Error::CustomError(status, ErrorDetail::new(code, description))
}
