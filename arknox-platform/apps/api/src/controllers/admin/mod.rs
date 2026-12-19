//! Routes of the staff app, all under `/api/v1/admin`.

pub mod account;
pub mod audit;
pub mod auth;
pub mod balances;
pub mod billing;
pub mod email;
pub mod projects;
pub mod staff;

use std::future::{ready, Future};

use axum::{
    extract::{FromRequest, FromRequestParts, Request},
    http::{request::Parts, StatusCode},
};
use loco_rs::prelude::*;
use serde::de::DeserializeOwned;
use uuid::Uuid;

use super::coded_error;
use crate::{
    billing::Actor,
    identity::clean_name,
    staff_access::{behind_proxy, not_found, CurrentStaff},
};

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

/// The key that lets a repeated money request be recognised.
pub struct IdempotencyKey(pub Uuid);

impl<S: Send + Sync> FromRequestParts<S> for IdempotencyKey {
    type Rejection = Error;

    fn from_request_parts(
        parts: &mut Parts,
        _state: &S,
    ) -> impl Future<Output = Result<Self, Self::Rejection>> + Send {
        ready(
            parts
                .headers
                .get("idempotency-key")
                .and_then(|value| value.to_str().ok())
                .and_then(|value| Uuid::parse_str(value).ok())
                .map(Self)
                .ok_or_else(invalid_request),
        )
    }
}

pub(super) fn path_pid(value: &str) -> Result<Uuid> {
    Uuid::parse_str(value).map_err(|_| not_found())
}

fn actor(current: &CurrentStaff) -> Actor<'_> {
    Actor {
        staff: Some(&current.staff),
        ip: current.ip.as_deref(),
    }
}

fn reason(value: &str) -> Result<&str> {
    let value = value.trim();
    if (3..=500).contains(&value.chars().count()) {
        Ok(value)
    } else {
        Err(invalid_request())
    }
}

fn refused(status: StatusCode, code: &str) -> Error {
    coded_error(status, code, code)
}

pub(super) fn invalid_request() -> Error {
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
        .chain([
            staff::routes(ctx),
            audit::routes(ctx),
            account::routes(ctx),
            billing::routes(ctx),
            email::routes(ctx),
            email::test_routes(ctx),
            balances::routes(ctx),
            projects::routes(ctx),
        ])
        .map(|routes| behind_proxy(ctx, routes))
        .collect()
}
