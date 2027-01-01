//! Hosted sites: assigning them to clients and watching them (`hosting.md`).
use std::result::Result as StdResult;

use axum::extract::{rejection::QueryRejection, Query};
use chrono::NaiveDate;
use loco_rs::prelude::*;
use sea_orm::TransactionTrait;
use serde_json::json;

use super::{actor, invalid_request, path_pid, Body};
use crate::{
    billing::invalid,
    dtos::{
        billing::CreatedResponse,
        hosting::{NewSiteInput, SecretInput, SiteEditInput, SiteQuery},
    },
    hosting::{
        cache,
        sites::{self as commands, Edit, NewSite},
    },
    models::{_entities::hosting_sites, billing_settings, organizations},
    staff_access::{gate, keys, not_found, CurrentStaff, Gate, Permission},
    views::hosting::{self as views, Filter},
};

/// A site read again no sooner than this after its last answer, whoever asks.
const REFRESH_QUIET_SECONDS: i64 = 10;

fn first_of_month(value: &str) -> Result<NaiveDate> {
    NaiveDate::parse_from_str(value, "%Y-%m-%d").map_err(|_| invalid("invalid_date"))
}

#[debug_handler(state = AppContext)]
async fn list(
    _current: CurrentStaff,
    State(ctx): State<AppContext>,
    query: StdResult<Query<SiteQuery>, QueryRejection>,
) -> Result<Response> {
    let Query(params) = query.map_err(|_| invalid_request())?;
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
        staff: true,
        ..Filter::default()
    };
    format::json(views::sites(&ctx.db, filter).await?)
}

#[debug_handler(state = AppContext)]
async fn show(
    _current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let filter = Filter {
        pid: Some(path_pid(&pid)?),
        staff: true,
        ..Filter::default()
    };
    let site = views::sites(&ctx.db, filter)
        .await?
        .pop()
        .ok_or_else(not_found)?;
    format::json(site)
}

#[debug_handler]
async fn create(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Body(input): Body<NewSiteInput>,
) -> Result<Response> {
    let keys = keys(&ctx)?;
    let billing_from = input
        .billing_from
        .as_deref()
        .filter(|day| !day.is_empty())
        .map(first_of_month)
        .transpose()?;
    let new = NewSite {
        client: path_pid(&input.client_pid)?,
        name: &input.name,
        url: &input.monitor_url,
        secret: &input.secret,
        currency: &input.currency,
        billing_from,
    };
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let pid = commands::assign(&txn, actor(&current), &keys, new).await?;
    txn.commit().await?;
    format::json(CreatedResponse {
        pid: pid.to_string(),
    })
}

#[debug_handler]
async fn update(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    Body(input): Body<SiteEditInput>,
) -> Result<Response> {
    let keys = keys(&ctx)?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let site = commands::locked(&txn, path_pid(&pid)?).await?;
    let edit = Edit {
        name: &input.name,
        url: &input.monitor_url,
        secret: input.secret.as_deref(),
        status: &input.status,
    };
    commands::update(&txn, actor(&current), &keys, site, edit).await?;
    txn.commit().await?;
    format::json(json!({}))
}

#[debug_handler]
async fn secret(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    Body(input): Body<SecretInput>,
) -> Result<Response> {
    let keys = keys(&ctx)?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let site = commands::locked(&txn, path_pid(&pid)?).await?;
    commands::replace_secret(&txn, actor(&current), &keys, site, &input.secret).await?;
    txn.commit().await?;
    format::json(json!({}))
}

#[debug_handler]
async fn remove(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let site = commands::locked(&txn, path_pid(&pid)?).await?;
    commands::remove(&txn, actor(&current), site).await?;
    txn.commit().await?;
    format::json(json!({}))
}

/// Reads the site's monitor now and answers the site with what it said. Asked again within
/// a few seconds, it answers what was kept.
#[debug_handler]
async fn refresh(
    _current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let pid = path_pid(&pid)?;
    let site = hosting_sites::Entity::find()
        .filter(hosting_sites::Column::Pid.eq(pid))
        .one(&ctx.db)
        .await?
        .ok_or_else(not_found)?;
    let recent = [site.cached_at, site.cache_failed_at]
        .into_iter()
        .flatten()
        .any(|at| {
            (chrono::Utc::now() - at.with_timezone(&chrono::Utc)).num_seconds()
                < REFRESH_QUIET_SECONDS
        });
    let mut failure = None;
    if !recent {
        let today = billing_settings::Model::today(&ctx.db).await?;
        if let Err(err) = cache::refresh(&ctx.db, &keys(&ctx)?, site, today).await {
            failure = Some(err);
        }
    }
    let filter = Filter {
        pid: Some(pid),
        staff: true,
        ..Filter::default()
    };
    let site = views::sites(&ctx.db, filter)
        .await?
        .pop()
        .ok_or_else(not_found)?;
    match failure {
        Some(err) => Err(err),
        None => format::json(site),
    }
}

#[must_use]
pub fn routes(ctx: &AppContext) -> Routes {
    let billing = |route| gate(ctx, Gate::Allowed(Permission::Billing), route);
    Routes::new()
        .prefix("/api/v1/admin/hosting")
        .add("/", billing(get(list).post(create)))
        .add("/{pid}", billing(get(show).patch(update).delete(remove)))
        .add("/{pid}/secret", billing(put(secret)))
        .add("/{pid}/refresh", billing(post(refresh)))
}
