use std::result::Result as StdResult;

use axum::{
    extract::{rejection::QueryRejection, Query},
    http::StatusCode,
};
use loco_rs::prelude::*;
use sea_orm::TransactionTrait;
use serde_json::{json, Value};

use super::{actor, invalid_request, path_pid, Body};
use crate::{
    activity,
    clients::{self, ListQuery, Match, Profile},
    controllers::coded_error,
    dtos::sales::{ClientInput, ClientQuery, CreatedResponse, EmailQuery},
    models::organizations,
    staff_access::{allows, gate, not_found, CurrentStaff, Gate, Permission},
    views::billing as billing_views,
};

const PAGE_SIZE: u32 = 20;
const LARGEST_PAGE: u32 = 100;
const SEARCH_LIMIT: usize = 200;

#[debug_handler(state = AppContext)]
async fn list(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    query: StdResult<Query<ClientQuery>, QueryRejection>,
) -> Result<Response> {
    let Query(params) = query.map_err(|_| invalid_request())?;
    let account = match params.account.as_deref() {
        None | Some("all") => None,
        Some("yes") => Some(true),
        Some("no") => Some(false),
        Some(_) => return Err(invalid_request()),
    };
    let suspended = match params.status.as_deref() {
        None | Some("all") => None,
        Some("active") => Some(false),
        Some("suspended") => Some(true),
        Some(_) => return Err(invalid_request()),
    };
    let attention = params.attention.as_deref();
    let by_name = match params.sort.as_deref() {
        None | Some("createdAt") => false,
        Some("name") => true,
        Some(_) => return Err(invalid_request()),
    };
    let search = params.q.as_deref().unwrap_or_default();
    let page = params.page.unwrap_or(1);
    let size = params.page_size.unwrap_or(PAGE_SIZE);
    let usable = attention.is_none_or(|value| matches!(value, "unverified" | "failed_sign_ins"))
        && page > 0
        && (1..=LARGEST_PAGE).contains(&size)
        && search.chars().count() <= SEARCH_LIMIT
        && matches!(params.dir.as_deref(), None | Some("asc" | "desc"));
    if !usable {
        return Err(invalid_request());
    }
    let query = ListQuery {
        account,
        suspended,
        attention,
        search,
        by_name,
        descending: params.dir.as_deref() == Some("desc"),
        page,
        size,
    };
    let mut page = clients::list(&ctx.db, query).await?;
    // Support sees who the client is, not what they owe.
    let billing = current
        .staff
        .role()
        .is_some_and(|role| allows(role, Permission::Billing));
    if !billing {
        for item in &mut page.items {
            item.projects = 0;
            item.owed.clear();
        }
    }
    format::json(page)
}

#[debug_handler(state = AppContext)]
async fn find(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    query: StdResult<Query<EmailQuery>, QueryRejection>,
) -> Result<Response> {
    let Query(params) = query.map_err(|_| invalid_request())?;
    match clients::match_email(&ctx.db, &params.email).await? {
        Match::Client(organization) => {
            let client = clients::show(&ctx.db, organization.pid).await?;
            activity::client_viewed(&ctx, &current, organization.pid).await?;
            format::json(client)
        }
        Match::Unverified => Err(coded_error(
            StatusCode::CONFLICT,
            "email_unverified",
            "email_unverified",
        )),
        Match::None => format::json(Value::Null),
    }
}

#[debug_handler(state = AppContext)]
async fn show(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let pid = path_pid(&pid)?;
    let client = clients::show(&ctx.db, pid).await?;
    activity::client_viewed(&ctx, &current, pid).await?;
    format::json(client)
}

/// The client's projects for the client page; the projects list pages and filters by status.
#[debug_handler(state = AppContext)]
async fn projects(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let client = organizations::Model::find_by_pid(&ctx.db, path_pid(&pid)?)
        .await?
        .ok_or_else(not_found)?;
    activity::client_viewed(&ctx, &current, client.pid).await?;
    format::json(billing_views::client_projects(&ctx.db, client.id).await?)
}

#[debug_handler]
async fn create(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Body(input): Body<ClientInput>,
) -> Result<Response> {
    let profile = Profile::new(&input)?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let pid = clients::create(&txn, actor(&current), &profile).await?;
    txn.commit().await?;
    format::json(CreatedResponse {
        pid: pid.to_string(),
    })
}

#[debug_handler]
async fn update(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    Body(input): Body<ClientInput>,
) -> Result<Response> {
    let pid = path_pid(&pid)?;
    let profile = Profile::new(&input)?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    clients::update(&txn, actor(&current), pid, &profile).await?;
    txn.commit().await?;
    format::json(json!({}))
}

#[must_use]
pub fn routes(ctx: &AppContext) -> Routes {
    let billing = |route| gate(ctx, Gate::Allowed(Permission::Billing), route);
    let view = |route| gate(ctx, Gate::Allowed(Permission::ViewCustomers), route);
    Routes::new()
        .prefix("/api/v1/admin/clients")
        // `GET /clients` is billing's client picker; the paged list has its own path.
        .add("/", billing(post(create)))
        // Every role sees clients (approved 2026-12-19); only billing edits them.
        .add("/list", view(get(list)))
        .add("/match", billing(get(find)))
        .add("/{pid}", view(get(show)))
        .add("/{pid}", billing(put(update)))
        .add("/{pid}/projects", billing(get(projects)))
}
