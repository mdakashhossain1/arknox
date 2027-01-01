//! A client's hosted sites: the monitor's answers and the bills made for them.
use std::result::Result as StdResult;

use axum::extract::{rejection::QueryRejection, Query};
use loco_rs::{auth::session::CurrentUser, prelude::*};

use super::{
    admin::{invalid_request, path_pid},
    organizations::manageable_logged,
};
use crate::{
    dtos::hosting::InvoiceQuery,
    hosting::{cache, sites},
    models::{_entities::hosting_sites, billing_settings, users},
    staff_access::{self, not_found},
    views::hosting::{self as views, Filter},
};

async fn organization_id(ctx: &AppContext, pid: &str, user: &users::Model) -> Result<i64> {
    Ok(manageable_logged(ctx, path_pid(pid)?, user).await?.0.id)
}

#[debug_handler]
async fn list(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let filter = Filter {
        organization_id: Some(organization_id(&ctx, &pid, &user).await?),
        ..Filter::default()
    };
    format::json(views::sites(&ctx.db, filter).await?)
}

/// One site. Answers older than a few minutes are read again first; a dead site shows what
/// was kept, marked unreachable.
#[debug_handler]
async fn show(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    Path((pid, site)): Path<(String, String)>,
) -> Result<Response> {
    let organization_id = organization_id(&ctx, &pid, &user).await?;
    let site = hosting_sites::Entity::find()
        .filter(hosting_sites::Column::Pid.eq(path_pid(&site)?))
        .filter(hosting_sites::Column::OrganizationId.eq(organization_id))
        .one(&ctx.db)
        .await?
        .ok_or_else(not_found)?;
    let pid = site.pid;
    if cache::due_for_refresh(&site) {
        let today = billing_settings::Model::today(&ctx.db).await?;
        let keys = staff_access::keys(&ctx)?;
        if let Err(err) = cache::refresh(&ctx.db, &keys, site, today).await {
            tracing::warn!(error = %err, site = %pid, "a hosted site could not be read");
        }
    }
    let filter = Filter {
        organization_id: Some(organization_id),
        pid: Some(pid),
        ..Filter::default()
    };
    let site = views::sites(&ctx.db, filter)
        .await?
        .pop()
        .ok_or_else(not_found)?;
    format::json(site)
}

/// One month's invoice in full, read from the site now.
#[debug_handler]
async fn invoice(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    Path((pid, site)): Path<(String, String)>,
    query: StdResult<Query<InvoiceQuery>, QueryRejection>,
) -> Result<Response> {
    let Query(month) = query.map_err(|_| invalid_request())?;
    if !(1..=12).contains(&month.month) || !(2000..=2200).contains(&month.year) {
        return Err(invalid_request());
    }
    let organization_id = organization_id(&ctx, &pid, &user).await?;
    let site = hosting_sites::Entity::find()
        .filter(hosting_sites::Column::Pid.eq(path_pid(&site)?))
        .filter(hosting_sites::Column::OrganizationId.eq(organization_id))
        .one(&ctx.db)
        .await?
        .ok_or_else(not_found)?;
    let monitor = sites::monitor(&staff_access::keys(&ctx)?, &site).map_err(sites::unavailable)?;
    let found = monitor
        .invoice(month.year, month.month)
        .await
        .map_err(sites::unavailable)?;
    format::json(views::invoice(&found))
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/organizations")
        .add("/{pid}/hosting", get(list))
        .add("/{pid}/hosting/{site}", get(show))
        .add("/{pid}/hosting/{site}/invoice", get(invoice))
}
