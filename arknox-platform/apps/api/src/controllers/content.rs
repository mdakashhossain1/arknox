//! `GET /api/v1/content/*`: the published website content, for the static website's build.
//!
//! Public, cached for a minute, never a row number. `?lang=` picks the language; an item
//! with no words in it comes in English, and says so in its `lang`.

use axum::http::HeaderMap;
use loco_rs::prelude::*;
use serde::Deserialize;
use uuid::Uuid;

use crate::{content::public, files, http_cache, pdf::labels::Language, staff_access::not_found};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LangQuery {
    #[serde(default)]
    pub lang: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PostsQuery {
    #[serde(default)]
    pub lang: Option<String>,
    #[serde(default)]
    pub page: Option<u64>,
    #[serde(default)]
    pub per_page: Option<u64>,
    #[serde(default)]
    pub category: Option<String>,
    /// `true` adds each post's body.
    #[serde(default)]
    pub full: Option<bool>,
}

fn language(code: Option<&str>) -> Language {
    code.and_then(Language::from_code).unwrap_or(Language::En)
}

const CACHE: &str = "public, max-age=60";

#[debug_handler]
async fn posts(
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    Query(query): Query<PostsQuery>,
) -> Result<Response> {
    // A page past the last is empty; the cap keeps the offset from overflowing.
    let page = query.page.unwrap_or(1).clamp(1, 100_000);
    let per_page = query.per_page.unwrap_or(10);
    let list = public::posts(
        &ctx.db,
        language(query.lang.as_deref()),
        query.category.as_deref(),
        (page, per_page),
        query.full.unwrap_or(false),
    )
    .await?;
    http_cache::json(&headers, &list, CACHE)
}

#[debug_handler]
async fn post(
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    Path(slug): Path<String>,
    Query(query): Query<LangQuery>,
) -> Result<Response> {
    let post = public::post_by_slug(&ctx.db, language(query.lang.as_deref()), &slug)
        .await?
        .ok_or_else(not_found)?;
    http_cache::json(&headers, &post, CACHE)
}

#[debug_handler]
async fn categories(
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    Query(query): Query<LangQuery>,
) -> Result<Response> {
    let list = public::categories(&ctx.db, language(query.lang.as_deref())).await?;
    http_cache::json(&headers, &list, CACHE)
}

#[debug_handler]
async fn faq(
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    Query(query): Query<LangQuery>,
) -> Result<Response> {
    let list = public::faq(&ctx.db, language(query.lang.as_deref())).await?;
    http_cache::json(&headers, &list, CACHE)
}

#[debug_handler]
async fn testimonials(
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    Query(query): Query<LangQuery>,
) -> Result<Response> {
    let list = public::testimonials(&ctx.db, language(query.lang.as_deref())).await?;
    http_cache::json(&headers, &list, CACHE)
}

#[debug_handler]
async fn portfolio(
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    Query(query): Query<LangQuery>,
) -> Result<Response> {
    let list = public::portfolio(&ctx.db, language(query.lang.as_deref())).await?;
    http_cache::json(&headers, &list, CACHE)
}

#[debug_handler]
async fn banners(
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    Query(query): Query<LangQuery>,
) -> Result<Response> {
    let list = public::banners(&ctx.db, language(query.lang.as_deref())).await?;
    http_cache::json(&headers, &list, CACHE)
}

#[debug_handler]
async fn image(
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    Path(pid): Path<String>,
) -> Result<Response> {
    let pid = Uuid::parse_str(&pid).map_err(|_| not_found())?;
    let file = public::image_file(&ctx.db, pid)
        .await?
        .ok_or_else(not_found)?;
    files::public_image(&ctx, &file, &headers).await
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/content")
        .add("/posts", get(posts))
        .add("/posts/{slug}", get(post))
        .add("/categories", get(categories))
        .add("/faq", get(faq))
        .add("/testimonials", get(testimonials))
        .add("/portfolio", get(portfolio))
        .add("/banners", get(banners))
        .add("/images/{pid}", get(image))
}
