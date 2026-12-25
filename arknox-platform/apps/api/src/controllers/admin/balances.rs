use std::result::Result as StdResult;

use axum::extract::{rejection::QueryRejection, Query};
use loco_rs::prelude::*;
use sea_orm::TransactionTrait;
use serde::Deserialize;
use serde_json::json;

use super::{actor, invalid_request, path_pid, reason, Body, IdempotencyKey};
use crate::{
    billing::{change_balance, notices, BalanceChange},
    dtos::billing::BalanceChangeInput,
    models::organizations,
    range::{Input, Range, Rules},
    staff_access::{gate, not_found, step_up, CurrentStaff, Gate, Permission},
    views::billing as views,
};

async fn client(ctx: &AppContext, pid: &str) -> Result<organizations::Model> {
    organizations::Model::find_by_pid(&ctx.db, path_pid(pid)?)
        .await?
        .ok_or_else(not_found)
}

#[debug_handler(state = AppContext)]
async fn clients(_current: CurrentStaff, State(ctx): State<AppContext>) -> Result<Response> {
    format::json(views::clients(&ctx.db).await?)
}

#[debug_handler(state = AppContext)]
async fn list(_current: CurrentStaff, State(ctx): State<AppContext>) -> Result<Response> {
    format::json(views::balance_summaries(&ctx.db).await?)
}

#[debug_handler(state = AppContext)]
async fn show(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    query: StdResult<Query<RangeParams>, QueryRejection>,
) -> Result<Response> {
    let client = client(&ctx, &pid).await?;
    let Query(params) = query.map_err(|_| invalid_request())?;
    let range = Range::resolve(
        &ctx.db,
        Input::new(
            params.range.as_ref(),
            params.from.as_ref(),
            params.to.as_ref(),
        ),
        Rules::LIST,
    )
    .await?;
    let bounds = range.bounds(&ctx.db).await?;
    crate::activity::client_viewed(&ctx, &current, client.pid).await?;
    format::json(views::client_balance(&ctx.db, client.id, &range, &bounds).await?)
}

#[derive(Deserialize)]
struct RangeParams {
    range: Option<String>,
    from: Option<String>,
    to: Option<String>,
}

#[debug_handler]
async fn change(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    IdempotencyKey(key): IdempotencyKey,
    Body(input): Body<BalanceChangeInput>,
) -> Result<Response> {
    notices::sending(&ctx, async {
        let client = client(&ctx, &pid).await?;
        let refund = match input.kind.as_str() {
            "refund" => true,
            "adjustment" => false,
            _ => return Err(invalid_request()),
        };
        let reason = reason(&input.reason)?;
        step_up(&ctx, &current, &input.code).await?;

        let txn = ctx.db.begin().await?;
        let current = current.lock(&txn).await?;
        let change = BalanceChange {
            refund,
            currency: &input.currency,
            amount: input.amount,
            reason,
        };
        change_balance(&txn, actor(&current), client.id, change, key).await?;
        txn.commit().await?;
        format::json(json!({}))
    })
    .await
}

#[must_use]
pub fn routes(ctx: &AppContext) -> Routes {
    let view = |route| gate(ctx, Gate::Allowed(Permission::Billing), route);
    let adjust = |route| gate(ctx, Gate::Allowed(Permission::AdjustBalance), route);
    Routes::new()
        .prefix("/api/v1/admin")
        .add("/clients", view(get(clients)))
        .add("/balances", view(get(list)))
        .add("/balances/{client}", view(get(show)))
        .add("/balances/{client}/changes", adjust(post(change)))
}
