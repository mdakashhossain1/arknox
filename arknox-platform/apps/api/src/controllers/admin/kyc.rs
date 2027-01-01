//! Identity checks in the staff app: a client's results, checks run by hand, and the provider
//! settings (`kyc-verification.md`). Looking at an answer is recorded in the audit log.
use chrono::{Datelike, Utc};
use loco_rs::prelude::*;
use sea_orm::{QueryOrder, TransactionTrait};
use serde_json::json;

use super::{actor, path_pid, Body};
use crate::{
    billing::invalid,
    dtos::kyc::{
        EvidenceResponse, RunCheckInput, SettingsInput, SettingsResponse, StaffKycResponse,
        VerificationResponse,
    },
    kyc::{
        service::{self, SettingsEdit},
        Check, CheckInput,
    },
    models::{_entities::kyc_verifications, organizations},
    staff_access::{gate, keys, not_found, CurrentStaff, Gate, Permission},
};

const LIST_LIMIT: u64 = 100;

async fn organization_id(ctx: &AppContext, pid: &str) -> Result<i64> {
    Ok(organizations::Model::find_by_pid(&ctx.db, path_pid(pid)?)
        .await?
        .ok_or_else(not_found)?
        .id)
}

#[debug_handler]
async fn client(
    _current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let organization_id = organization_id(&ctx, &pid).await?;
    let rows = kyc_verifications::Entity::find()
        .filter(kyc_verifications::Column::OrganizationId.eq(organization_id))
        .order_by_desc(kyc_verifications::Column::CreatedAt)
        .limit(LIST_LIMIT)
        .all(&ctx.db)
        .await?;
    format::json(StaffKycResponse {
        available: service::is_available(&service::settings(&ctx.db).await?),
        verifications: rows.iter().map(VerificationResponse::new).collect(),
    })
}

#[debug_handler]
async fn run(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    Body(input): Body<RunCheckInput>,
) -> Result<Response> {
    let organization_id = organization_id(&ctx, &pid).await?;
    let check = Check::parse(
        &input.kind,
        &CheckInput {
            number: input.number,
            name: input.name,
            dob: input.dob,
        },
    )
    .map_err(|failure| invalid(failure.code()))?;
    let keys = keys(&ctx)?;
    let row = service::run_check(&ctx, actor(&current), &keys, organization_id, &check).await?;
    format::json(VerificationResponse::new(&row))
}

#[debug_handler]
async fn evidence(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let row = kyc_verifications::Entity::find()
        .filter(kyc_verifications::Column::Pid.eq(path_pid(&pid)?))
        .one(&ctx.db)
        .await?
        .ok_or_else(not_found)?;
    let keys = keys(&ctx)?;
    let result = service::reveal(&ctx.db, actor(&current), &keys, &row).await?;
    format::json(EvidenceResponse {
        verification: VerificationResponse::new(&row),
        result,
    })
}

async fn settings_view(ctx: &AppContext) -> Result<SettingsResponse> {
    let row = service::settings(&ctx.db).await?;
    let midnight = Utc::now()
        .date_naive()
        .and_hms_opt(0, 0, 0)
        .map_or_else(Utc::now, |time| time.and_utc());
    let used_today = kyc_verifications::Entity::find()
        .filter(kyc_verifications::Column::CreatedAt.gte(midnight))
        .count(&ctx.db)
        .await?;
    let month_start = midnight
        .date_naive()
        .with_day(1)
        .and_then(|day| day.and_hms_opt(0, 0, 0))
        .map_or(midnight, |time| time.and_utc());
    let spent: Option<i64> = kyc_verifications::Entity::find()
        .filter(kyc_verifications::Column::CreatedAt.gte(month_start))
        .select_only()
        .column_as(kyc_verifications::Column::CostMinor.sum(), "spent")
        .into_tuple()
        .one(&ctx.db)
        .await?
        .flatten();
    Ok(SettingsResponse::new(&row, used_today, spent.unwrap_or(0)))
}

#[debug_handler]
async fn settings(_current: CurrentStaff, State(ctx): State<AppContext>) -> Result<Response> {
    format::json(settings_view(&ctx).await?)
}

#[debug_handler]
async fn save(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Body(input): Body<SettingsInput>,
) -> Result<Response> {
    let keys = keys(&ctx)?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    service::save_settings(
        &txn,
        actor(&current),
        &keys,
        SettingsEdit {
            enabled: input.enabled,
            daily_cap: input.daily_cap,
            user_hourly_cap: input.user_hourly_cap,
            validity_months: input.validity_months,
            authkey: input.authkey.as_deref(),
        },
    )
    .await?;
    txn.commit().await?;
    format::json(json!({}))
}

#[must_use]
pub fn routes(ctx: &AppContext) -> Routes {
    let view = |route| gate(ctx, Gate::Allowed(Permission::ViewCustomers), route);
    let billing = |route| gate(ctx, Gate::Allowed(Permission::Billing), route);
    let manage = |route| gate(ctx, Gate::Allowed(Permission::ManageSettings), route);
    Routes::new()
        .prefix("/api/v1/admin/kyc")
        .add("/settings", manage(get(settings).put(save)))
        .add("/clients/{pid}", view(get(client)))
        .add("/clients/{pid}/checks", billing(post(run)))
        .add("/{pid}", billing(get(evidence)))
}
