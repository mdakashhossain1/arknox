//! Payments Razorpay took that no balance shows, and money it took back that one still shows.
//!
//! Staff with Billing add an uncredited payment to the balance or mark it refunded. Only an
//! Owner takes a refund or a lost dispute back from the balance, or closes it. Both ask for
//! an authenticator code (`docs/specs/payments-razorpay.md`).

use std::result::Result as StdResult;

use loco_rs::prelude::*;
use sea_orm::{ConnectionTrait, TransactionTrait};
use serde_json::json;

use super::{actor, invalid_request, path_pid, reason, Body};
use crate::{
    billing::{
        self, notices,
        reversals::{self, Seen},
        uncredited,
    },
    dtos::billing::{CloseReversalInput, CreditPaymentInput, RefundedPaymentInput, TakeBackInput},
    staff_access::{gate, step_up, CurrentStaff, Gate, Permission},
    views::gateway_payments as views,
};

const MOST_NOTE: usize = 500;

#[debug_handler(state = AppContext)]
async fn list(_current: CurrentStaff, State(ctx): State<AppContext>) -> Result<Response> {
    format::json(views::uncredited(&ctx.db).await?)
}

/// What staff wrote, trimmed; `None` when that is nothing.
fn written(note: Option<&str>) -> Result<Option<&str>> {
    let note = note.map(str::trim).filter(|note| !note.is_empty());
    if note.is_some_and(|note| note.chars().count() > MOST_NOTE) {
        return Err(invalid_request());
    }
    Ok(note)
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
        let note = written(input.note.as_deref())?;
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

#[debug_handler(state = AppContext)]
async fn reversal_list(_current: CurrentStaff, State(ctx): State<AppContext>) -> Result<Response> {
    format::json(views::reversals(&ctx.db).await?)
}

/// What taking the money back would do now: it is done and rolled back, so it is always what
/// the press does.
#[debug_handler]
async fn preview(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let pid = path_pid(&pid)?;
    let txn = ctx.db.begin().await?;
    // It holds the client's money lock and the payment counter until the rollback.
    txn.execute_unprepared("SET LOCAL lock_timeout = '5s'; SET LOCAL statement_timeout = '10s'")
        .await?;
    let would = reversals::take_back(&txn, actor(&current), pid, None).await?;
    txn.rollback().await?;
    format::json(views::preview(&ctx.db, would).await?)
}

#[debug_handler]
async fn take_back(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    Body(input): Body<TakeBackInput>,
) -> Result<Response> {
    notices::sending(&ctx, async {
        let pid = path_pid(&pid)?;
        let note = written(input.note.as_deref())?;
        let bills = input.bills.iter().map(|pid| Uuid::parse_str(pid));
        let bills = bills
            .collect::<StdResult<Vec<_>, _>>()
            .map_err(|_| invalid_request())?;
        step_up(&ctx, &current, &input.code).await?;
        let txn = ctx.db.begin().await?;
        let current = current.lock(&txn).await?;
        let seen = Seen {
            take: input.take,
            balance: input.balance,
            bills: &bills,
        };
        reversals::take_back_as_seen(&txn, actor(&current), pid, note, &seen).await?;
        txn.commit().await?;
        format::json(json!({}))
    })
    .await
}

#[debug_handler]
async fn close(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    Body(input): Body<CloseReversalInput>,
) -> Result<Response> {
    let pid = path_pid(&pid)?;
    let reason = reason(&input.reason)?;
    step_up(&ctx, &current, &input.code).await?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    reversals::close(&txn, actor(&current), pid, reason).await?;
    txn.commit().await?;
    format::json(json!({}))
}

#[must_use]
pub fn routes(ctx: &AppContext) -> Routes {
    let billing = |route| gate(ctx, Gate::Allowed(Permission::Billing), route);
    let owner = |route| gate(ctx, Gate::Allowed(Permission::AdjustBalance), route);
    Routes::new()
        .prefix("/api/v1/admin/gateway-payments")
        .add("/uncredited", billing(get(list)))
        .add("/{pid}/credit", billing(post(credit)))
        .add("/{pid}/refunded", billing(post(refunded)))
        .add("/reversals", billing(get(reversal_list)))
        .add("/reversals/{pid}/preview", owner(get(preview)))
        .add("/reversals/{pid}/take-back", owner(post(take_back)))
        .add("/reversals/{pid}/close", owner(post(close)))
}
