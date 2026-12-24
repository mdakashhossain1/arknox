//! What needs an organization's attention; owners and admins only, as every money route.

use chrono::{DateTime, Utc};
use loco_rs::{auth::session::CurrentUser, prelude::*};

use super::{
    admin::{invalid_request, path_pid, Body},
    organizations::manageable_logged,
    private,
};
use crate::{
    attention,
    dtos::{
        attention::{DismissInput, DismissResponse},
        staff::timestamp,
    },
    models::users,
};

#[debug_handler]
async fn list(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let (organization, _) = manageable_logged(&ctx, path_pid(&pid)?, &user).await?;
    let items = attention::list(&ctx.db, organization.id, user.id).await?;
    Ok(private(format::json(items)?))
}

#[debug_handler]
async fn dismiss(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    Path((pid, key)): Path<(String, String)>,
    Body(input): Body<DismissInput>,
) -> Result<Response> {
    let (organization, _) = manageable_logged(&ctx, path_pid(&pid)?, &user).await?;
    let until = input
        .until
        .as_deref()
        .map(|text| {
            DateTime::parse_from_rfc3339(text)
                .map(|at| at.with_timezone(&Utc))
                .map_err(|_| invalid_request())
        })
        .transpose()?;
    let until = attention::dismiss(&ctx.db, organization.id, user.id, &key, until).await?;
    Ok(private(format::json(DismissResponse {
        key,
        until: timestamp(until.fixed_offset()),
    })?))
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/organizations")
        .add("/{pid}/attention", get(list))
}

pub fn guarded_routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/organizations")
        .add("/{pid}/attention/{key}/dismiss", post(dismiss))
}
