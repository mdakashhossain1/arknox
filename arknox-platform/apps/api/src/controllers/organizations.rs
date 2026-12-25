use axum::http::StatusCode;
use chrono::{Duration, Utc};
use loco_rs::{auth::session::CurrentUser, prelude::*};
use sea_orm::TransactionTrait;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{auth::check_name, coded_error};
use crate::{
    activity::{self, Event, Person, Place},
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
    fn checked(&self) -> Result<String> {
        check_name(&self.name)
    }
}

/// How many organizations one person may own, and how many live keys one may have. Far more
/// than anyone needs; they stop a script from filling the tables.
const OWNED_LIMIT: usize = 20;
const LIVE_KEY_LIMIT: usize = 50;
/// Keys one organization may make in a day, so creating and revoking cannot be looped.
const DAILY_KEY_LIMIT: u64 = 100;

fn too_many(code: &str) -> Error {
    coded_error(StatusCode::CONFLICT, code, code)
}

pub(crate) async fn manageable<C: ConnectionTrait>(
    db: &C,
    pid: Uuid,
    user: &users::Model,
) -> Result<(organizations::Model, Role)> {
    let (organization, role) = organizations::Model::find_for_member(db, pid, user.id).await?;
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

pub(crate) async fn manageable_logged(
    ctx: &AppContext,
    pid: Uuid,
    user: &users::Model,
) -> Result<(organizations::Model, Role)> {
    let found = manageable(&ctx.db, pid, user).await;
    let refused = matches!(&found, Err(Error::CustomError(StatusCode::FORBIDDEN, _)))
        || matches!(&found, Err(Error::Model(ModelError::EntityNotFound)));
    if refused {
        let person = Person::customer(user, &Place::default());
        activity::refused(ctx, Event::AccessDeniedRepeated, person).await;
    }
    found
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
    let name = params.checked()?;
    let txn = ctx.db.begin().await?;
    // Two requests at once cannot both take the last place.
    users::Model::lock(&txn, user.id)
        .await?
        .ok_or(Error::NotFound)?;
    if organizations::Model::owned_ids(&txn, user.id).await?.len() >= OWNED_LIMIT {
        return Err(too_many("too_many_organizations"));
    }
    let organization = organizations::Model::create_with_owner(&txn, &name, user.id).await?;
    txn.commit().await?;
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
    let (organization, role) = manageable_logged(&ctx, pid, &user).await?;
    if organization.is_suspended() {
        return Err(coded_error(
            StatusCode::FORBIDDEN,
            "organization_suspended",
            "this organization is suspended",
        ));
    }
    let organization = organization.rename(&ctx.db, &params.checked()?).await?;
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
    let (organization, _) = manageable_logged(&ctx, pid, &user).await?;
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
    let (organization, _) = manageable_logged(&ctx, pid, &user).await?;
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
    let name = params.checked()?;
    let txn = ctx.db.begin().await?;
    organizations::Model::lock_by_pid(&txn, organization.pid)
        .await?
        .ok_or(Error::NotFound)?;
    // Read again under the lock: a person removed meanwhile must not get a key that stays.
    manageable(&txn, organization.pid, &user).await?;
    if api_keys::Model::list_active(&txn, organization.id)
        .await?
        .len()
        >= LIVE_KEY_LIMIT
    {
        return Err(too_many("too_many_keys"));
    }
    let today = Utc::now() - Duration::hours(24);
    if api_keys::Model::created_since(&txn, organization.id, today).await? >= DAILY_KEY_LIMIT {
        return Err(too_many("too_many_keys"));
    }
    api_keys::Model::purge_revoked(&txn, organization.id).await?;
    let (row, key) = api_keys::Model::issue(&txn, organization.id, &name).await?;
    audit_logs::Model::record(
        &txn,
        Some(organization.id),
        Some(user.id),
        "api_key.created",
        ip.as_deref(),
    )
    .await?;
    txn.commit().await?;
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
    let (organization, _) = manageable_logged(&ctx, pid, &user).await?;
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
        .add("/", get(list))
        .add("/{pid}/api-keys", get(list_keys))
}

/// The writes; rate limited, answering `too_many_attempts`.
pub fn guarded_routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/organizations")
        .add("/", post(create))
        .add("/{pid}", patch(update))
        .add("/{pid}/api-keys", post(create_key))
        .add("/{pid}/api-keys/{key_pid}", delete(revoke_key))
}
