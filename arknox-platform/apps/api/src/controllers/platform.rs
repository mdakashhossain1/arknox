//! `GET /api/v1/platform`: what the panel and the website need before anyone signs in.
//! Everything in it is public.

use axum::http::HeaderMap;
use loco_rs::prelude::*;
use serde::Deserialize;

use crate::{http_cache, pdf::labels::Language, platform};

#[derive(Debug, Deserialize)]
pub struct StatusQuery {
    /// The language of the maintenance text; English when missing or unknown.
    #[serde(default)]
    pub lang: Option<String>,
}

#[debug_handler]
async fn status(
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    Query(query): Query<StatusQuery>,
) -> Result<Response> {
    let language = query
        .lang
        .as_deref()
        .and_then(Language::from_code)
        .unwrap_or(Language::En);
    let status = platform::cached_status(&ctx, language).await?;
    http_cache::json(&headers, &status, "public, max-age=30")
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/platform")
        .add("/", get(status))
}
