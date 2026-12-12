//! How a service endpoint identifies a calling organization: `Authorization: Bearer ak_...`.

use axum::{extract::FromRequestParts, http::request::Parts};
use loco_rs::prelude::*;

use crate::models::{_entities::organizations, api_keys};

pub struct ApiKeyAuth {
    pub key: api_keys::Model,
    pub organization: organizations::Model,
}

impl FromRequestParts<AppContext> for ApiKeyAuth {
    type Rejection = Error;

    async fn from_request_parts(parts: &mut Parts, ctx: &AppContext) -> Result<Self> {
        let token = loco_rs::controller::extractor::auth::extract_token_from_header(&parts.headers)
            .map_err(|_| Error::Unauthorized("missing API key".to_string()))?;
        let key = api_keys::Model::authenticate(&ctx.db, &token)
            .await
            .map_err(|_| Error::Unauthorized("invalid API key".to_string()))?;
        let organization = organizations::Entity::find_by_id(key.organization_id)
            .one(&ctx.db)
            .await?
            .ok_or_else(|| Error::Unauthorized("invalid API key".to_string()))?;
        Ok(Self { key, organization })
    }
}

#[debug_handler(state = AppContext)]
async fn whoami(auth: ApiKeyAuth) -> Result<Response> {
    format::json(serde_json::json!({
        "organization": { "pid": auth.organization.pid, "name": auth.organization.name },
        "key": auth.key.name,
    }))
}

pub fn routes() -> Routes {
    Routes::new().prefix("/api/v1").add("/whoami", get(whoami))
}
