//! Payments Razorpay took that no balance shows.
//!
//! Staff with Billing add each to the balance
//! or mark it refunded, with an authenticator code
//! (`docs/specs/payments-razorpay.md`, "Payments that were not credited").

use loco_rs::prelude::*;
use sea_orm::TransactionTrait;
use serde_json::json;

use super::{actor, invalid_request, path_pid, Body};
use crate::{
    billing::{self, notices, uncredited},
    dtos::billing::{CreditPaymentInput, RefundedPaymentInput},
    staff_access::{gate, step_up, CurrentStaff, Gate, Permission},
    views::gateway_payments as views,
};

const MOST_NOTE: usize = 500;

#[debug_handler(state = AppContext)]
async fn list(_current: CurrentStaff, State(ctx): State<AppContext>) -> Result<Response> {
    format::json(views::uncredited(&ctx.db).await?)
}

#[debug_handler]
async fn credit(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    Body(input): Body<CreditPaymentInput>,
) -> Result<Response> {
    notices::sending(&ctx, async {
        let pid = path_pid(&pid)?;
        let note = input.note.as_deref().map(str::trim);
        let note = note.filter(|note| !note.is_empty());
        if note.is_some_and(|note| note.chars().count() > MOST_NOTE) {
            return Err(invalid_request());
        }
        step_up(&ctx, &current, &input.code).await?;
        let txn = ctx.db.begin().await?;
        let current = current.lock(&txn).await?;
        let organization = uncredited::credit(&txn, actor(&current), pid, note).await?;
        txn.commit().await?;
        // On its own, as after a webhook: the money stays credited when a bill cannot be paid.
        if let Err(err) = settle(&ctx, organization).await {
            tracing::error!(payment = %pid, error = %err, "auto-pay after a credit failed");
        }
        format::json(json!({}))
    })
    .await
}

async fn settle(ctx: &AppContext, organization_id: i64) -> Result<()> {
    let txn = ctx.db.begin().await?;
    billing::settle(&txn, organization_id).await?;
    txn.commit().await?;
    Ok(())
}

#[debug_handler]
async fn refunded(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    Body(input): Body<RefundedPaymentInput>,
) -> Result<Response> {
    let pid = path_pid(&pid)?;
    step_up(&ctx, &current, &input.code).await?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    uncredited::refunded(&txn, actor(&current), pid, &input.refund).await?;
    txn.commit().await?;
    format::json(json!({}))
}

#[must_use]
pub fn routes(ctx: &AppContext) -> Routes {
    let billing = |route| gate(ctx, Gate::Allowed(Permission::Billing), route);
    Routes::new()
        .prefix("/api/v1/admin/gateway-payments")
        .add("/uncredited", billing(get(list)))
        .add("/{pid}/credit", billing(post(credit)))
        .add("/{pid}/refunded", billing(post(refunded)))
}
