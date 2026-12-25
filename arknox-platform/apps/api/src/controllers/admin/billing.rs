use std::result::Result as StdResult;

use axum::extract::{rejection::QueryRejection, Query};
use loco_rs::prelude::*;
use sea_orm::TransactionTrait;
use serde::Deserialize;
use serde_json::json;

use super::{actor, invalid_request, Body};
use crate::{
    billing::{
        invalid,
        reminders::{self, ReminderSettings},
    },
    dtos::billing::{
        FiscalYearInput, FiscalYearResponse, ReminderSettingsDto, TaxInput, TaxResponse,
    },
    models::{audit_logs, billing_settings},
    platform,
    range::{Input, Range, Rules},
    staff_access::{allows, gate, step_up, CurrentStaff, Gate, Permission},
    views::billing as views,
};

#[debug_handler(state = AppContext)]
async fn overview(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    query: StdResult<Query<RangeParams>, QueryRejection>,
) -> Result<Response> {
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
    let full_bank = current
        .staff
        .role()
        .is_some_and(|role| allows(role, Permission::ManageSettings));
    format::json(views::overview(&ctx.db, full_bank, &range).await?)
}

#[derive(Deserialize)]
struct RangeParams {
    range: Option<String>,
    from: Option<String>,
    to: Option<String>,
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

#[debug_handler(state = AppContext)]
async fn fiscal_year(_current: CurrentStaff, State(ctx): State<AppContext>) -> Result<Response> {
    let settings = billing_settings::Model::get(&ctx.db).await?;
    format::json(FiscalYearResponse {
        month: settings.fiscal_year_start_month,
        time_zone: settings.time_zone,
    })
}

#[debug_handler]
async fn save_fiscal_year(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Body(input): Body<FiscalYearInput>,
) -> Result<Response> {
    let month = i16::try_from(input.month)
        .ok()
        .filter(|month| (1..=12).contains(month))
        .ok_or_else(|| invalid("invalid_month"))?;
    step_up(&ctx, &current, &input.code).await?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let settings = billing_settings::Model::get(&txn).await?;
    let was = settings.fiscal_year_start_month;
    settings.set_fiscal_year_start_month(&txn, month).await?;
    let mut event = actor(&current).event("settings_updated", None);
    event.target = Some(format!("fiscal year start {was}>{month}"));
    audit_logs::Model::record_staff(&txn, event).await?;
    txn.commit().await?;
    platform::forget_status();
    format::json(json!({}))
}

#[debug_handler(state = AppContext)]
async fn reminder_settings(
    _current: CurrentStaff,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    let settings = billing_settings::Model::get(&ctx.db).await?;
    format::json(ReminderSettingsDto {
        on: settings.reminders_on,
        every_days: settings.reminder_every_days,
        days_before: settings.reminder_days_before,
    })
}

#[debug_handler]
async fn save_reminder_settings(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Body(input): Body<ReminderSettingsDto>,
) -> Result<Response> {
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let wanted = ReminderSettings {
        on: input.on,
        every_days: input.every_days,
        days_before: input.days_before,
    };
    reminders::save_settings(&txn, actor(&current), &wanted).await?;
    txn.commit().await?;
    format::json(input)
}

#[must_use]
pub fn routes(ctx: &AppContext) -> Routes {
    let view = |route| gate(ctx, Gate::Allowed(Permission::Billing), route);
    let settings = |route| gate(ctx, Gate::Allowed(Permission::ManageSettings), route);
    Routes::new()
        .prefix("/api/v1/admin")
        .add("/billing", view(get(overview)))
        .add(
            "/billing/reminders",
            view(get(reminder_settings).put(save_reminder_settings)),
        )
        .add("/settings/tax", settings(get(tax).put(save_tax)))
        .add(
            "/settings/fiscal-year",
            settings(get(fiscal_year).put(save_fiscal_year)),
        )
}
