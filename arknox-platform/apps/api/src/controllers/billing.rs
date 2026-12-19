use loco_rs::{auth::session::CurrentUser, prelude::*};
use sea_orm::TransactionTrait;
use serde_json::json;

use super::{
    admin::{invalid_request, path_pid, Body},
    organizations::manageable,
};
use crate::{
    billing,
    dtos::billing::{AutoPay, ReadInput},
    initializers::rate_limit::ClientAddress,
    models::{organizations, users},
    views::billing as views,
};

const MOST_READ_AT_ONCE: usize = 1_000;

async fn organization(
    ctx: &AppContext,
    pid: &str,
    user: &users::Model,
) -> Result<organizations::Model> {
    Ok(manageable(ctx, path_pid(pid)?, user).await?.0)
}

#[debug_handler]
async fn projects(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let organization = organization(&ctx, &pid, &user).await?;
    format::json(views::panel_projects(&ctx.db, organization.id).await?)
}

#[debug_handler]
async fn balance(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let organization = organization(&ctx, &pid, &user).await?;
    format::json(views::wallet(&ctx.db, organization.id).await?)
}

#[debug_handler]
async fn auto_pay(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    ClientAddress(ip): ClientAddress,
    Path(pid): Path<String>,
    Body(switches): Body<AutoPay>,
) -> Result<Response> {
    let organization = organization(&ctx, &pid, &user).await?;
    let txn = ctx.db.begin().await?;
    billing::set_auto_pay(
        &txn,
        organization.id,
        user.id,
        ip.as_deref(),
        switches.hosting,
        switches.projects,
    )
    .await?;
    txn.commit().await?;
    format::json(views::wallet(&ctx.db, organization.id).await?)
}

#[debug_handler]
async fn notifications(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let organization = organization(&ctx, &pid, &user).await?;
    format::json(views::notifications(&ctx.db, organization.id).await?)
}

#[debug_handler]
async fn read(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    Body(input): Body<ReadInput>,
) -> Result<Response> {
    let organization = organization(&ctx, &pid, &user).await?;
    if input.pids.len() > MOST_READ_AT_ONCE {
        return Err(invalid_request());
    }
    let pids = input
        .pids
        .iter()
        .map(|pid| path_pid(pid))
        .collect::<Result<Vec<_>>>()?;
    let txn = ctx.db.begin().await?;
    billing::mark_read(&txn, organization.id, pids).await?;
    txn.commit().await?;
    format::json(json!({}))
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/organizations")
        .add("/{pid}/projects", get(projects))
        .add("/{pid}/balance", get(balance))
        .add("/{pid}/notifications", get(notifications))
}

pub fn guarded_routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/organizations")
        .add("/{pid}/balance/auto-pay", put(auto_pay))
        .add("/{pid}/notifications/read", post(read))
}
