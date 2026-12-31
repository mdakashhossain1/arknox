//! The staff inbox for website contact messages.

use std::result::Result as StdResult;

use axum::extract::{rejection::QueryRejection, Query};
use loco_rs::prelude::*;
use serde::Deserialize;

use super::{invalid_request, path_pid};
use crate::{
    contact::{self, ListQuery, STATUSES},
    staff_access::{gate, CurrentStaff, Gate, Permission},
};

const PAGE_SIZE: u64 = 20;
const LARGEST_PAGE: u64 = 100;

#[derive(Debug, Deserialize)]
struct Params {
    status: Option<String>,
    page: Option<u64>,
    #[serde(rename = "pageSize")]
    page_size: Option<u64>,
}

#[debug_handler(state = AppContext)]
async fn list(
    _current: CurrentStaff,
    State(ctx): State<AppContext>,
    query: StdResult<Query<Params>, QueryRejection>,
) -> Result<Response> {
    let Query(params) = query.map_err(|_| invalid_request())?;
    let status = params.status.as_deref().filter(|status| !status.is_empty());
    let page = params.page.unwrap_or(1);
    let size = params.page_size.unwrap_or(PAGE_SIZE);
    let usable = status.is_none_or(|status| STATUSES.contains(&status))
        && page > 0
        && (1..=LARGEST_PAGE).contains(&size);
    if !usable {
        return Err(invalid_request());
    }
    format::json(contact::list(&ctx, ListQuery { status, page, size }).await?)
}

#[debug_handler(state = AppContext)]
async fn show(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    format::json(contact::show(&ctx, &current, path_pid(&pid)?).await?)
}

#[debug_handler(state = AppContext)]
async fn handle(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    format::json(contact::mark_handled(&ctx, &current, path_pid(&pid)?).await?)
}

#[must_use]
pub fn routes(ctx: &AppContext) -> Routes {
    let support = |route| gate(ctx, Gate::Allowed(Permission::SupportActions), route);
    Routes::new()
        .prefix("/api/v1/admin/contact-messages")
        .add("/", support(get(list)))
        .add("/{pid}", support(get(show)))
        .add("/{pid}/handle", support(post(handle)))
}
