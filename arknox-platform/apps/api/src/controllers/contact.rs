//! `POST /api/v1/public/contact`: the website's contact form. No sign-in; the app wraps it
//! in the coded rate limit.

use axum::http::{header::RETRY_AFTER, HeaderMap, HeaderValue, StatusCode};
use loco_rs::prelude::*;
use serde_json::json;

use super::{admin::Body, coded_error, private};
use crate::{
    activity::Origin,
    contact::{self, Input, Outcome},
    platform,
};

fn saved() -> Response {
    private((StatusCode::CREATED, Json(json!({ "ok": true }))).into_response())
}

#[debug_handler]
async fn create(
    State(ctx): State<AppContext>,
    origin: Origin,
    headers: HeaderMap,
    Body(input): Body<Input>,
) -> Result<Response> {
    if !input.website.trim().is_empty() {
        return Ok(saved());
    }
    platform::verify_bot(&ctx, &headers, origin.ip.as_deref()).await?;
    let clean = contact::clean(&input)?;
    match contact::submit(&ctx, clean, origin.ip, origin.place.country).await? {
        Outcome::Saved => Ok(saved()),
        Outcome::TooMany(seconds) => {
            let mut response = coded_error(
                StatusCode::TOO_MANY_REQUESTS,
                "too_many_attempts",
                "too_many_attempts",
            )
            .into_response();
            response
                .headers_mut()
                .insert(RETRY_AFTER, HeaderValue::from(seconds));
            Ok(private(response))
        }
    }
}

#[must_use]
pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/public/contact")
        .add("/", post(create))
}
