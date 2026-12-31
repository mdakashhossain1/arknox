//! The MCP endpoint, `POST /api/v1/mcp`: see `docs/specs/mcp-content.md`. A token, not a
//! session, identifies the caller.

use axum::{
    body::Bytes,
    extract::DefaultBodyLimit,
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::IntoResponse,
};
use loco_rs::prelude::*;
use serde_json::json;

use crate::{
    initializers::rate_limit::ClientAddress,
    mcp::{self, Refusal, Reply},
    models::{audit_logs, mcp_calls},
};

fn refusal(status: StatusCode, code: &str) -> Response {
    (status, Json(json!({ "error": code }))).into_response()
}

#[debug_handler]
async fn endpoint(
    State(ctx): State<AppContext>,
    ClientAddress(ip): ClientAddress,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if headers.contains_key(header::ORIGIN) {
        return refusal(StatusCode::FORBIDDEN, "origin_not_allowed");
    }
    let authorization = headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok());
    let caller = match mcp::authenticate(&ctx, authorization, ip.as_deref()).await {
        Ok(caller) => caller,
        Err(Refusal::InvalidToken) => {
            if let Err(err) = audit_logs::Model::record_request(
                &ctx.db,
                "mcp_denied",
                ip.as_deref(),
                "invalid_token",
            )
            .await
            {
                tracing::error!(error = %err, "could not record a refused MCP call");
            }
            let mut response = refusal(StatusCode::UNAUTHORIZED, "invalid_token");
            response
                .headers_mut()
                .insert(header::WWW_AUTHENTICATE, HeaderValue::from_static("Bearer"));
            return response;
        }
        Err(Refusal::IpNotAllowed(token)) => {
            if let Err(err) = mcp_calls::Model::record(
                &ctx.db,
                token.id,
                "auth",
                "ip_not_allowed",
                None,
                ip.as_deref(),
            )
            .await
            {
                tracing::error!(error = %err, "could not record a refused MCP call");
            }
            return refusal(StatusCode::FORBIDDEN, "ip_not_allowed");
        }
        Err(Refusal::Unavailable) => {
            return refusal(StatusCode::SERVICE_UNAVAILABLE, "unavailable");
        }
    };
    match mcp::handle(&ctx, &caller, &body).await {
        Reply::Accepted => StatusCode::ACCEPTED.into_response(),
        Reply::Json(status, value) => (status, Json(value)).into_response(),
        Reply::Limited => {
            let mut response = refusal(StatusCode::TOO_MANY_REQUESTS, "rate_limited");
            response
                .headers_mut()
                .insert(header::RETRY_AFTER, HeaderValue::from_static("60"));
            response
        }
    }
}

async fn not_allowed() -> Response {
    let mut response = refusal(StatusCode::METHOD_NOT_ALLOWED, "method_not_allowed");
    response
        .headers_mut()
        .insert(header::ALLOW, HeaderValue::from_static("POST"));
    response
}

#[must_use]
pub fn routes() -> Routes {
    Routes::new().prefix("/api/v1").add(
        "/mcp",
        post(endpoint)
            .get(not_allowed)
            .delete(not_allowed)
            .layer(DefaultBodyLimit::max(mcp::BODY_LIMIT)),
    )
}
