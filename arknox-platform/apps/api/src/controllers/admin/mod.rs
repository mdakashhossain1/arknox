//! Routes of the staff app, all under `/api/v1/admin`.

pub mod account;
pub mod accounts;
pub mod activity;
pub mod audit;
pub mod auth;
pub mod balances;
pub mod billing;
pub mod clients;
pub mod company;
pub mod contact_messages;
pub mod content;
pub mod content_items;
pub mod email;
pub mod exchange_rates;
pub mod gateway_payments;
pub mod hosting;
pub mod jobs;
pub mod kyc;
pub mod leads;
pub mod mcp;
pub mod overview;
pub mod payments;
pub mod platform;
pub mod projects;
pub mod quotations;
pub mod services;
pub mod staff;
pub mod store;
pub mod transfers;

use std::{
    collections::HashMap,
    future::{ready, Future},
};

use axum::{
    body::Bytes,
    extract::{multipart::MultipartRejection, FromRequest, FromRequestParts, Multipart, Request},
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

/// A multipart form: short text fields and at most one file, sent as `file`.
pub struct Form {
    fields: HashMap<String, String>,
    pub file: Option<(String, Bytes)>,
}

const FIELD_LIMIT: usize = 64 * 1024;

impl Form {
    #[must_use]
    pub fn text(&self, name: &str) -> &str {
        self.fields.get(name).map_or("", String::as_str)
    }

    #[must_use]
    pub fn optional(&self, name: &str) -> Option<&str> {
        self.fields.get(name).map(String::as_str)
    }

    #[must_use]
    pub fn flag(&self, name: &str) -> bool {
        self.text(name) == "true"
    }
}

/// # Errors
///
/// `file_too_large`, or `invalid_request` for a malformed form, a repeated part or more
/// than one file.
pub async fn read_form(form: Result<Multipart, MultipartRejection>) -> Result<Form> {
    let mut form = form.map_err(|_| invalid_request())?;
    let mut fields = HashMap::new();
    let mut file = None;
    while let Some(part) = form.next_field().await.map_err(|err| {
        if err.status() == StatusCode::PAYLOAD_TOO_LARGE {
            crate::files::too_large()
        } else {
            invalid_request()
        }
    })? {
        let name = part.name().unwrap_or_default().to_owned();
        if name == "file" {
            let file_name = part.file_name().unwrap_or_default().to_owned();
            let bytes = part.bytes().await.map_err(|_| crate::files::too_large())?;
            if file.replace((file_name, bytes)).is_some() {
                return Err(invalid_request());
            }
        } else {
            let value = part.text().await.map_err(|_| invalid_request())?;
            if value.len() > FIELD_LIMIT || fields.insert(name, value).is_some() {
                return Err(invalid_request());
            }
        }
    }
    Ok(Form { fields, file })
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
            exchange_rates::routes(ctx),
            gateway_payments::routes(ctx),
            projects::routes(ctx),
            clients::routes(ctx),
            accounts::routes(ctx),
            company::routes(ctx),
            contact_messages::routes(ctx),
            leads::routes(ctx),
            quotations::routes(ctx),
            overview::routes(ctx),
            transfers::routes(ctx),
            platform::routes(ctx),
            payments::routes(ctx),
            jobs::routes(ctx),
            content::routes(ctx),
            content_items::routes(ctx),
            mcp::routes(ctx),
            hosting::routes(ctx),
            kyc::routes(ctx),
            services::routes(ctx),
            store::routes(ctx),
            activity::routes(ctx),
        ])
        .map(|routes| behind_proxy(ctx, routes))
        .collect()
}
