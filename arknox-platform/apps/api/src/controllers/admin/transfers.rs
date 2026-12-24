//! Bank transfers clients report, for staff with Billing to approve or reject, and the
//! switch that lets clients report them (Owner, with an authenticator code).

use axum::http::StatusCode;
use loco_rs::prelude::*;
use sea_orm::TransactionTrait;
use serde_json::json;

use super::{actor, path_pid, Body};
use crate::{
    activity,
    billing::{notices, transfers},
    controllers::coded_error,
    dtos::billing::{ApproveTransferInput, ClientTransfersInput, RejectTransferInput},
    files,
    models::files as file_rows,
    staff_access::{allows, gate, not_found, step_up, CurrentStaff, Gate, Permission},
    views::transfers as views,
};

#[debug_handler(state = AppContext)]
async fn deposits(_current: CurrentStaff, State(ctx): State<AppContext>) -> Result<Response> {
    format::json(views::deposit_transfers(&ctx.db).await?)
}

/// Approves with the money that arrived. Money for the balance needs an authenticator
/// code; more than the client claimed needs an Owner and a code.
#[debug_handler]
async fn approve(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    Body(input): Body<ApproveTransferInput>,
) -> Result<Response> {
    notices::sending(&ctx, async {
        let pid = path_pid(&pid)?;
        let transfer = transfers::find(&ctx.db, pid).await?;
        let pending = transfer.status == transfers::PENDING;
        let above = pending && input.received > transfer.claimed();
        let needs_code = pending && (above || transfer.project_id.is_none());
        if above {
            let owner = current
                .staff
                .role()
                .is_some_and(|role| allows(role, Permission::AdjustBalance));
            if !owner {
                return Err(coded_error(
                    StatusCode::FORBIDDEN,
                    "owner_only",
                    "owner_only",
                ));
            }
        }
        if needs_code {
            step_up(&ctx, &current, input.code.as_deref().unwrap_or_default()).await?;
        }
        let confirmed = transfers::Confirmed {
            code: needs_code,
            above_claim: above,
        };
        let txn = ctx.db.begin().await?;
        let current = current.lock(&txn).await?;
        transfers::approve(&txn, actor(&current), pid, input.received, confirmed).await?;
        txn.commit().await?;
        format::json(json!({}))
    })
    .await
}

#[debug_handler]
async fn reject(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    Body(input): Body<RejectTransferInput>,
) -> Result<Response> {
    notices::sending(&ctx, async {
        let pid = path_pid(&pid)?;
        let txn = ctx.db.begin().await?;
        let current = current.lock(&txn).await?;
        transfers::reject(&txn, actor(&current), pid, &input.reason).await?;
        txn.commit().await?;
        format::json(json!({}))
    })
    .await
}

/// The screenshot or PDF the client sent, as a download.
#[debug_handler(state = AppContext)]
async fn file(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let transfer = transfers::find(&ctx.db, path_pid(&pid)?).await?;
    let file = file_rows::Entity::find_by_id(transfer.file_id.ok_or_else(not_found)?)
        .one(&ctx.db)
        .await?
        .ok_or_else(not_found)?;
    let client = activity::organization_pid(&ctx.db, transfer.organization_id).await?;
    activity::file_taken(&ctx, (&current).into(), client, file.pid).await?;
    files::download(&ctx, &file).await
}

/// Lets clients report bank transfers, or stops new reports. Waiting ones stay for staff.
#[debug_handler]
async fn switch(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Body(input): Body<ClientTransfersInput>,
) -> Result<Response> {
    step_up(&ctx, &current, &input.code).await?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    crate::company::client_transfers(&txn, actor(&current), input.on).await?;
    txn.commit().await?;
    format::json(json!({}))
}

#[must_use]
pub fn routes(ctx: &AppContext) -> Routes {
    let billing = |route| gate(ctx, Gate::Allowed(Permission::Billing), route);
    let owner = |route| gate(ctx, Gate::Allowed(Permission::ManageSettings), route);
    Routes::new()
        .prefix("/api/v1/admin/bank-transfers")
        .add("/deposits", billing(get(deposits)))
        .add("/switch", owner(put(switch)))
        .add("/{pid}/approve", billing(post(approve)))
        .add("/{pid}/reject", billing(post(reject)))
        .add("/{pid}/file", billing(get(file)))
}
