//! Monthly services, such as the SEO service (`seo-service.md`).

use std::result::Result as StdResult;

use axum::extract::{rejection::QueryRejection, Query};
use chrono::NaiveDate;
use loco_rs::prelude::*;
use sea_orm::TransactionTrait;
use serde_json::json;

use super::{actor, invalid_request, path_pid, Body, IdempotencyKey};
use crate::{
    billing::{
        invalid, notices,
        services::{self as commands, Edit, NewService, STATUSES},
    },
    dtos::billing::{
        CreatedResponse, NewServiceInput, ServiceEditInput, ServiceQuery, StatusInput,
    },
    models::organizations,
    staff_access::{gate, not_found, CurrentStaff, Gate, Permission},
    views::services::{self as views, Filter},
};

fn day(value: &str) -> Result<NaiveDate> {
    NaiveDate::parse_from_str(value, "%Y-%m-%d").map_err(|_| invalid("invalid_date"))
}

#[debug_handler(state = AppContext)]
async fn list(
    _current: CurrentStaff,
    State(ctx): State<AppContext>,
    query: StdResult<Query<ServiceQuery>, QueryRejection>,
) -> Result<Response> {
    let Query(params) = query.map_err(|_| invalid_request())?;
    let status = params.status.as_deref().filter(|status| !status.is_empty());
    if status.is_some_and(|status| !STATUSES.contains(&status)) {
        return Err(invalid_request());
    }
    let organization_id = match params.client.as_deref().filter(|pid| !pid.is_empty()) {
        Some(pid) => Some(
            organizations::Model::find_by_pid(&ctx.db, path_pid(pid)?)
                .await?
                .ok_or_else(not_found)?
                .id,
        ),
        None => None,
    };
    let filter = Filter {
        organization_id,
        status,
        staff: true,
        ..Filter::default()
    };
    format::json(views::services(&ctx.db, filter).await?)
}

#[debug_handler(state = AppContext)]
async fn show(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let filter = Filter {
        pid: Some(path_pid(&pid)?),
        staff: true,
        ..Filter::default()
    };
    let service = views::services(&ctx.db, filter)
        .await?
        .pop()
        .ok_or_else(not_found)?;
    crate::activity::client_viewed(&ctx, &current, path_pid(&service.client.pid)?).await?;
    format::json(service)
}

#[debug_handler]
async fn create(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    IdempotencyKey(key): IdempotencyKey,
    Body(input): Body<NewServiceInput>,
) -> Result<Response> {
    notices::sending(&ctx, async {
        let new = NewService {
            client: path_pid(&input.client_pid)?,
            name: &input.name,
            currency: &input.currency,
            monthly_amount: input.monthly_amount,
            starts_on: day(&input.starts_on)?,
            billing_day: input.billing_day,
        };
        let txn = ctx.db.begin().await?;
        let current = current.lock(&txn).await?;
        let pid = commands::create(&txn, actor(&current), new, key).await?;
        // A service starting today, or a little earlier, gets its first bill now.
        let service = commands::locked(&txn, pid).await?;
        let today = crate::models::billing_settings::Model::today(&txn).await?;
        commands::bill_due(&txn, &service, today).await?;
        txn.commit().await?;
        format::json(CreatedResponse {
            pid: pid.to_string(),
        })
    })
    .await
}

#[debug_handler]
async fn update(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    Body(input): Body<ServiceEditInput>,
) -> Result<Response> {
    notices::sending(&ctx, async {
        let pid = path_pid(&pid)?;
        let txn = ctx.db.begin().await?;
        let current = current.lock(&txn).await?;
        let service = commands::locked(&txn, pid).await?;
        let edit = Edit {
            name: &input.name,
            monthly_amount: input.monthly_amount,
            billing_day: input.billing_day,
            apply_to_open_bill: input.apply_to_open_bill,
        };
        commands::update(&txn, actor(&current), service, edit).await?;
        txn.commit().await?;
        format::json(json!({}))
    })
    .await
}

#[debug_handler]
async fn status(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    Body(input): Body<StatusInput>,
) -> Result<Response> {
    notices::sending(&ctx, async {
        let pid = path_pid(&pid)?;
        let txn = ctx.db.begin().await?;
        let current = current.lock(&txn).await?;
        let service = commands::locked(&txn, pid).await?;
        commands::set_status(&txn, actor(&current), service, &input.status).await?;
        txn.commit().await?;
        format::json(json!({}))
    })
    .await
}

#[debug_handler]
async fn remove(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let pid = path_pid(&pid)?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let service = commands::locked(&txn, pid).await?;
    commands::delete(&txn, actor(&current), service).await?;
    txn.commit().await?;
    format::json(json!({}))
}

#[must_use]
pub fn routes(ctx: &AppContext) -> Routes {
    let billing = |route| gate(ctx, Gate::Allowed(Permission::Billing), route);
    Routes::new()
        .prefix("/api/v1/admin/services")
        .add("/", billing(get(list).post(create)))
        .add("/{pid}", billing(get(show).patch(update).delete(remove)))
        .add("/{pid}/status", billing(post(status)))
}
