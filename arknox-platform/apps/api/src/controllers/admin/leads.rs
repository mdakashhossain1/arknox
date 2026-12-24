use std::result::Result as StdResult;

use axum::extract::{multipart::MultipartRejection, rejection::QueryRejection, Multipart, Query};
use loco_rs::prelude::*;
use sea_orm::TransactionTrait;
use serde_json::json;

use super::{actor, invalid_request, path_pid, read_form, Body};
use crate::{
    activity::{self, Entry, Event},
    dtos::sales::{CreatedResponse, LeadChange, LeadInput, LeadQuery},
    files::{self, Kind, UPLOAD_LIMIT},
    models::leads as lead_rows,
    sales::leads::{self, ListQuery, SOURCES, TABS},
    staff_access::{gate, gate_with_limit, not_found, CurrentStaff, Gate, Permission},
};

const PAGE_SIZE: u32 = 20;
const LARGEST_PAGE: u32 = 100;
const SEARCH_LIMIT: usize = 200;
const SAVE_LIMIT: usize = 256 * 1024;

#[debug_handler(state = AppContext)]
async fn list(
    _current: CurrentStaff,
    State(ctx): State<AppContext>,
    query: StdResult<Query<LeadQuery>, QueryRejection>,
) -> Result<Response> {
    let Query(params) = query.map_err(|_| invalid_request())?;
    let tab = params.tab.as_deref().unwrap_or("open");
    let source = params.source.as_deref().filter(|source| !source.is_empty());
    let search = params.q.as_deref().unwrap_or_default();
    let page = params.page.unwrap_or(1);
    let size = params.page_size.unwrap_or(PAGE_SIZE);
    let usable = TABS.contains(&tab)
        && source.is_none_or(|source| SOURCES.contains(&source))
        && page > 0
        && (1..=LARGEST_PAGE).contains(&size)
        && search.chars().count() <= SEARCH_LIMIT;
    if !usable {
        return Err(invalid_request());
    }
    let query = ListQuery {
        tab,
        source,
        search,
        page,
        size,
    };
    format::json(leads::list(&ctx.db, query).await?)
}

#[debug_handler(state = AppContext)]
async fn show(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let pid = path_pid(&pid)?;
    let lead = leads::show(&ctx.db, pid).await?;
    // A lead is not a client yet, but the person behind it is as private.
    let entry = Entry::new(Event::ClientDataViewed, (&current).into()).about(pid);
    activity::record(&ctx, entry).await?;
    format::json(lead)
}

#[debug_handler]
async fn create(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Body(input): Body<LeadInput>,
) -> Result<Response> {
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let fields = leads::fields(&txn, &input).await?;
    let pid = leads::create(&txn, actor(&current), fields).await?;
    txn.commit().await?;
    format::json(CreatedResponse {
        pid: pid.to_string(),
    })
}

#[debug_handler]
async fn change(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    Body(input): Body<LeadChange>,
) -> Result<Response> {
    let pid = path_pid(&pid)?;
    let parts = [
        input.details.is_some(),
        input.status.is_some(),
        input.requirements.is_some(),
    ];
    // One kind of change at a time keeps each audit row about one thing.
    if parts.iter().filter(|part| **part).count() != 1 {
        return Err(invalid_request());
    }
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let lead = leads::locked(&txn, pid).await?;
    if let Some(details) = &input.details {
        let fields = leads::fields(&txn, details).await?;
        leads::update(&txn, actor(&current), lead, fields).await?;
    } else if let Some(status) = &input.status {
        leads::set_status(
            &txn,
            actor(&current),
            lead,
            status,
            input.lost_reason.as_deref(),
        )
        .await?;
    } else if let Some(requirements) = &input.requirements {
        leads::set_requirements(&txn, lead, requirements).await?;
    }
    txn.commit().await?;
    format::json(json!({}))
}

async fn find(ctx: &AppContext, pid: &str) -> Result<lead_rows::Model> {
    lead_rows::Entity::find()
        .filter(lead_rows::Column::Pid.eq(path_pid(pid)?))
        .one(&ctx.db)
        .await?
        .ok_or_else(not_found)
}

#[debug_handler]
async fn add_file(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    form: Result<Multipart, MultipartRejection>,
) -> Result<Response> {
    let pid = path_pid(&pid)?;
    let form = read_form(form).await?;
    let (name, bytes) = form.file.ok_or_else(invalid_request)?;
    let checked = files::check(Kind::Lead, &name, bytes)?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let lead = leads::locked(&txn, pid).await?;
    let file = leads::add_file(&ctx, &txn, actor(&current), &current.staff, &lead, checked).await?;
    txn.commit().await?;
    format::json(json!({
        "pid": file.pid.to_string(),
        "name": file.name,
        "size": file.size,
        "addedAt": file.created_at.to_utc().to_rfc3339(),
        "url": leads::file_url(lead.pid, file.pid),
    }))
}

#[debug_handler(state = AppContext)]
async fn download(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path((pid, file)): Path<(String, String)>,
) -> Result<Response> {
    let lead = find(&ctx, &pid).await?;
    let file = leads::file(&ctx.db, &lead, path_pid(&file)?).await?;
    activity::file_taken(&ctx, (&current).into(), None, file.pid).await?;
    files::download(&ctx, &file).await
}

#[debug_handler]
async fn remove_file(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path((pid, file)): Path<(String, String)>,
) -> Result<Response> {
    let (pid, file) = (path_pid(&pid)?, path_pid(&file)?);
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let lead = leads::locked(&txn, pid).await?;
    let removed = leads::remove_file(&txn, actor(&current), &lead, file).await?;
    txn.commit().await?;
    files::discard(&ctx, &removed).await;
    format::json(json!({}))
}

#[must_use]
pub fn routes(ctx: &AppContext) -> Routes {
    let billing = |route| gate(ctx, Gate::Allowed(Permission::Billing), route);
    let long =
        |limit, route| gate_with_limit(ctx, Gate::Allowed(Permission::Billing), limit, route);
    Routes::new()
        .prefix("/api/v1/admin/leads")
        .add("/", billing(get(list).post(create)))
        .add(
            "/{pid}",
            long((SAVE_LIMIT, "invalid_request"), get(show).patch(change)),
        )
        .add(
            "/{pid}/files",
            long((UPLOAD_LIMIT, "file_too_large"), post(add_file)),
        )
        .add(
            "/{pid}/files/{file}",
            billing(get(download).delete(remove_file)),
        )
}
