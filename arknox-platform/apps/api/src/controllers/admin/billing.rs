use loco_rs::prelude::*;
use sea_orm::TransactionTrait;
use serde_json::json;

use super::{actor, Body};
use crate::{
    billing::invalid,
    dtos::billing::{TaxInput, TaxResponse},
    models::{audit_logs, billing_settings},
    staff_access::{allows, gate, CurrentStaff, Gate, Permission},
    views::billing as views,
};

#[debug_handler(state = AppContext)]
async fn overview(current: CurrentStaff, State(ctx): State<AppContext>) -> Result<Response> {
    let full_bank = current
        .staff
        .role()
        .is_some_and(|role| allows(role, Permission::ManageSettings));
    format::json(views::overview(&ctx.db, full_bank).await?)
}

#[debug_handler(state = AppContext)]
async fn tax(_current: CurrentStaff, State(ctx): State<AppContext>) -> Result<Response> {
    let settings = billing_settings::Model::get(&ctx.db).await?;
    format::json(TaxResponse {
        tax_rate: settings.tax_rate_bp,
    })
}

#[debug_handler]
async fn save_tax(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Body(input): Body<TaxInput>,
) -> Result<Response> {
    let rate = i32::try_from(input.rate)
        .ok()
        .filter(|rate| (0..=10_000).contains(rate))
        .ok_or_else(|| invalid("invalid_amount"))?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let settings = billing_settings::Model::get(&txn).await?;
    let was = settings.tax_rate_bp;
    settings.set_tax_rate(&txn, rate).await?;
    let mut event = actor(&current).event("settings_updated", None);
    event.target = Some(format!("tax {was}>{rate}"));
    audit_logs::Model::record_staff(&txn, event).await?;
    txn.commit().await?;
    format::json(json!({}))
}

#[must_use]
pub fn routes(ctx: &AppContext) -> Routes {
    let view = |route| gate(ctx, Gate::Allowed(Permission::Billing), route);
    let settings = |route| gate(ctx, Gate::Allowed(Permission::ManageSettings), route);
    Routes::new()
        .prefix("/api/v1/admin")
        .add("/billing", view(get(overview)))
        .add("/settings/tax", settings(get(tax).put(save_tax)))
}
