//! The client's quotation page: public routes, no sign-in.
//!
//! All are `POST` with the token in the body so it stays out of addresses and logs (`docs/specs/sales-backend.md`, "Public view
//! and accept"). The app wraps these routes in the coded rate limit.

use axum::{
    body::Body as ResponseBody,
    http::{header, HeaderValue},
    middleware::map_response,
};
use loco_rs::prelude::*;
use serde_json::json;
use std::net::IpAddr;

use super::admin::Body;
use crate::{
    dtos::sales::{QuotationLinkAccept, QuotationLinkToken},
    initializers::rate_limit::{bucket, ClientAddress},
    jobs,
    sales::link::{self, AcceptInput},
};

/// Every answer from these routes, errors included, keeps the page's address out of other sites' logs.
async fn private(mut response: Response) -> Response {
    let headers = response.headers_mut();
    headers.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    headers.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("private, no-store"),
    );
    headers.insert("x-robots-tag", HeaderValue::from_static("noindex"));
    response
}

#[debug_handler]
async fn view(
    State(ctx): State<AppContext>,
    Body(input): Body<QuotationLinkToken>,
) -> Result<Response> {
    format::json(link::view(&ctx, &input.token).await?)
}

#[debug_handler]
async fn pdf(
    State(ctx): State<AppContext>,
    Body(input): Body<QuotationLinkToken>,
) -> Result<Response> {
    let (name, bytes) = link::pdf(&ctx, &input.token).await?;
    let name: String = name
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        .collect();
    let response = Response::builder()
        .header(header::CONTENT_TYPE, "application/pdf")
        .header(
            header::CONTENT_DISPOSITION,
            format!("attachment; filename=\"{name}\""),
        )
        .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
        .header(
            header::CONTENT_SECURITY_POLICY,
            "default-src 'none'; sandbox",
        )
        .body(ResponseBody::from(bytes))
        .map_err(|err| Error::Message(err.to_string()))?;
    Ok(response)
}

#[debug_handler]
async fn code(
    State(ctx): State<AppContext>,
    ClientAddress(ip): ClientAddress,
    Body(input): Body<QuotationLinkToken>,
) -> Result<Response> {
    // Counted per IPv4 address or IPv6 /64, as the rate limit counts clients.
    let from = ip
        .as_deref()
        .and_then(|ip| ip.parse::<IpAddr>().ok())
        .map(|ip| bucket(ip).to_string());
    let txn = ctx.db.begin().await?;
    let asked = link::ask_code(&txn, &input.token, from.as_deref()).await?;
    txn.commit().await?;
    jobs::dispatch_or_log(&ctx, asked.job).await;
    format::json(json!({ "email": asked.email, "ticket": asked.ticket }))
}

#[debug_handler]
async fn accept(
    State(ctx): State<AppContext>,
    ClientAddress(ip): ClientAddress,
    Body(input): Body<QuotationLinkAccept>,
) -> Result<Response> {
    link::accept(
        &ctx,
        AcceptInput {
            token: &input.token,
            version: input.version,
            code: &input.code,
            ticket: &input.ticket,
            name: &input.name,
            designation: &input.designation,
            agreed: input.agreed,
            ip: ip.as_deref(),
        },
    )
    .await?;
    format::json(json!({}))
}

#[must_use]
pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/sales/quotation-link")
        .add("/view", post(view))
        .add("/pdf", post(pdf))
        .add("/code", post(code))
        .add("/accept", post(accept))
        .layer(map_response(private))
}
