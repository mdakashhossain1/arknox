//! Exchange rates held because they moved too far from the stored rate
//! (decision 13 of `billing-backend.md`).

use std::collections::BTreeMap;

use loco_rs::prelude::*;
use sea_orm::TransactionTrait;
use serde_json::json;

use super::{actor, path_pid, reason, Body};
use crate::{
    dtos::{
        billing::{RateConfirmInput, RateHoldResponse, RateRejectInput},
        staff::timestamp,
    },
    exchange_rates::{self, change_bp},
    models::{exchange_rate_holds, exchange_rates as rates},
    staff_access::{gate, step_up, CurrentStaff, Gate, Permission},
};

fn response(hold: exchange_rate_holds::Model, stored: Option<&rates::Model>) -> RateHoldResponse {
    RateHoldResponse {
        pid: hold.pid.to_string(),
        change_bp: hold
            .previous_micros
            .map(|previous| change_bp(previous, hold.per_usd_micros)),
        stored_rate_micros: stored.map(|rate| rate.per_usd_micros),
        stored_rated_at: stored.map(|rate| timestamp(rate.rated_at)),
        currency: hold.currency,
        rate_micros: hold.per_usd_micros,
        previous_rate_micros: hold.previous_micros,
        source: hold.source,
        rated_at: timestamp(hold.rated_at),
        held_at: timestamp(hold.created_at),
        status: hold.status,
        decided_at: hold.decided_at.map(timestamp),
        reason: hold.reason,
    }
}

#[debug_handler(state = AppContext)]
async fn list(_current: CurrentStaff, State(ctx): State<AppContext>) -> Result<Response> {
    let holds = exchange_rate_holds::Model::listed(&ctx.db).await?;
    let stored: BTreeMap<String, rates::Model> = rates::Entity::find()
        .all(&ctx.db)
        .await?
        .into_iter()
        .map(|rate| (rate.currency.clone(), rate))
        .collect();
    format::json(
        holds
            .into_iter()
            .map(|hold| {
                let rate = stored.get(&hold.currency);
                response(hold, rate)
            })
            .collect::<Vec<_>>(),
    )
}

#[debug_handler]
async fn confirm(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    Body(input): Body<RateConfirmInput>,
) -> Result<Response> {
    let pid = path_pid(&pid)?;
    step_up(&ctx, &current, &input.code).await?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    exchange_rates::confirm(&txn, actor(&current), pid).await?;
    txn.commit().await?;
    format::json(json!({}))
}

#[debug_handler]
async fn reject(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    Body(input): Body<RateRejectInput>,
) -> Result<Response> {
    let pid = path_pid(&pid)?;
    let reason = reason(&input.reason)?;
    step_up(&ctx, &current, &input.code).await?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    exchange_rates::reject(&txn, actor(&current), pid, reason).await?;
    txn.commit().await?;
    format::json(json!({}))
}

#[must_use]
pub fn routes(ctx: &AppContext) -> Routes {
    let view = |route| gate(ctx, Gate::Allowed(Permission::Billing), route);
    // Either answer lets client money convert again, so both need an Owner and a code.
    let decide = |route| gate(ctx, Gate::Allowed(Permission::AdjustBalance), route);
    Routes::new()
        .prefix("/api/v1/admin")
        .add("/exchange-rates/holds", view(get(list)))
        .add("/exchange-rates/holds/{pid}/confirm", decide(post(confirm)))
        .add("/exchange-rates/holds/{pid}/reject", decide(post(reject)))
}
