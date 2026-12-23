use axum::http::StatusCode;
use loco_rs::{auth::session::CurrentUser, prelude::*};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::coded_error;
use crate::{
    initializers::rate_limit::ClientAddress,
    models::{
        api_keys, audit_logs,
        organizations::{self, Role},
        users,
    },
    views::organizations::{ApiKeyResponse, IssuedKeyResponse, OrganizationResponse},
};

#[derive(Debug, Deserialize, Serialize)]
pub struct NameParams {
    pub name: String,
}

impl NameParams {
    fn checked(&self) -> Result<&str> {
        let name = self.name.trim();
        if (2..=100).contains(&name.chars().count()) {
            Ok(name)
        } else {
            bad_request("name must be 2 to 100 characters")
        }
    }
}

pub(crate) async fn manageable(
    ctx: &AppContext,
    pid: Uuid,
    user: &users::Model,
) -> Result<(organizations::Model, Role)> {
    let (organization, role) = organizations::Model::find_for_member(&ctx.db, pid, user.id).await?;
    if role.can_manage() {
        Ok((organization, role))
    } else {
        Err(coded_error(
            StatusCode::FORBIDDEN,
            "forbidden",
            "your role cannot manage this organization",
        ))
    }
}

#[debug_handler]
async fn list(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    let rows = organizations::Model::list_for_user(&ctx.db, user.id).await?;
    format::json(
        rows.iter()
            .map(|(organization, role)| OrganizationResponse::new(organization, *role))
            .collect::<Vec<_>>(),
    )
}

#[debug_handler]
async fn create(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    Json(params): Json<NameParams>,
) -> Result<Response> {
    let organization =
        organizations::Model::create_with_owner(&ctx.db, params.checked()?, user.id).await?;
    format::json(OrganizationResponse::new(&organization, Role::Owner))
}

#[debug_handler]
async fn update(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    ClientAddress(ip): ClientAddress,
    Path(pid): Path<Uuid>,
    Json(params): Json<NameParams>,
) -> Result<Response> {
    let (organization, role) = manageable(&ctx, pid, &user).await?;
    let organization = organization.rename(&ctx.db, params.checked()?).await?;
    audit_logs::Model::record(
        &ctx.db,
        Some(organization.id),
        Some(user.id),
        "organization.renamed",
        ip.as_deref(),
    )
    .await?;
    format::json(OrganizationResponse::new(&organization, role))
}

#[debug_handler]
async fn list_keys(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    Path(pid): Path<Uuid>,
) -> Result<Response> {
    let (organization, _) = manageable(&ctx, pid, &user).await?;
    let keys = api_keys::Model::list_active(&ctx.db, organization.id).await?;
    format::json(keys.iter().map(ApiKeyResponse::new).collect::<Vec<_>>())
}

#[debug_handler]
async fn create_key(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    ClientAddress(ip): ClientAddress,
    Path(pid): Path<Uuid>,
    Json(params): Json<NameParams>,
) -> Result<Response> {
    let (organization, _) = manageable(&ctx, pid, &user).await?;
    if organization.is_suspended() {
        return Err(coded_error(
            StatusCode::FORBIDDEN,
            "organization_suspended",
            "this organization is suspended",
        ));
    }
    if user.email_verified_at.is_none() {
        return Err(coded_error(
            StatusCode::FORBIDDEN,
            "email_not_verified",
            "verify your email address before creating API keys",
        ));
    }
    let (row, key) = api_keys::Model::issue(&ctx.db, organization.id, params.checked()?).await?;
    audit_logs::Model::record(
        &ctx.db,
        Some(organization.id),
        Some(user.id),
        "api_key.created",
        ip.as_deref(),
    )
    .await?;
    format::json(IssuedKeyResponse {
        key,
        details: ApiKeyResponse::new(&row),
    })
}

#[debug_handler]
async fn revoke_key(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    ClientAddress(ip): ClientAddress,
    Path((pid, key_pid)): Path<(Uuid, Uuid)>,
) -> Result<Response> {
    let (organization, _) = manageable(&ctx, pid, &user).await?;
    api_keys::Model::revoke(&ctx.db, organization.id, key_pid).await?;
    audit_logs::Model::record(
        &ctx.db,
        Some(organization.id),
        Some(user.id),
        "api_key.revoked",
        ip.as_deref(),
    )
    .await?;
    format::json(())
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/organizations")
        .add("/", get(list).post(create))
        .add("/{pid}", patch(update))
        .add("/{pid}/api-keys", get(list_keys).post(create_key))
        .add("/{pid}/api-keys/{key_pid}", delete(revoke_key))
}
