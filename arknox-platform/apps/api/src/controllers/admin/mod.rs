//! Routes of the staff app, all under `/api/v1/admin`.

pub mod account;
pub mod audit;
pub mod auth;
pub mod staff;

use axum::{
    extract::{FromRequest, Request},
    http::StatusCode,
};
use loco_rs::prelude::*;
use serde::de::DeserializeOwned;

use super::coded_error;
use crate::{identity::clean_name, staff_access::behind_proxy};

pub struct Body<T>(pub T);

impl<T, S> FromRequest<S> for Body<T>
where
    T: DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = Error;

    async fn from_request(request: Request, state: &S) -> Result<Self, Self::Rejection> {
        Json::<T>::from_request(request, state)
            .await
            .map(|Json(value)| Self(value))
            .map_err(|_| invalid_request())
    }
}

fn refused(status: StatusCode, code: &str) -> Error {
    coded_error(status, code, code)
}

fn invalid_request() -> Error {
    refused(StatusCode::BAD_REQUEST, "invalid_request")
}

fn weak_password() -> Error {
    refused(StatusCode::BAD_REQUEST, "weak_password")
}

fn staff_name(name: &str) -> Result<String> {
    clean_name(name).ok_or_else(|| refused(StatusCode::BAD_REQUEST, "invalid_name"))
}

#[must_use]
pub fn routes(ctx: &AppContext) -> Vec<Routes> {
    auth::routes(ctx)
        .into_iter()
        .chain([staff::routes(ctx), audit::routes(ctx), account::routes(ctx)])
        .map(|routes| behind_proxy(ctx, routes))
        .collect()
}
