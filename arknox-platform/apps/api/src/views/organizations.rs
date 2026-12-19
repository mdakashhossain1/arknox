use serde::{Deserialize, Serialize};

use crate::models::{_entities::api_keys, organizations};

#[derive(Debug, Deserialize, Serialize)]
pub struct OrganizationResponse {
    pub pid: String,
    pub name: String,
    pub role: String,
    /// Staff suspended the organization: its API keys are paused and no new key is made.
    pub suspended: bool,
}

impl OrganizationResponse {
    #[must_use]
    pub fn new(organization: &organizations::Model, role: organizations::Role) -> Self {
        Self {
            pid: organization.pid.to_string(),
            name: organization.name.clone(),
            role: role.as_str().to_owned(),
            suspended: organization.is_suspended(),
        }
    }
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ApiKeyResponse {
    pub pid: String,
    pub name: String,
    pub prefix: String,
    pub last_used_at: Option<String>,
}

impl ApiKeyResponse {
    #[must_use]
    pub fn new(key: &api_keys::Model) -> Self {
        Self {
            pid: key.pid.to_string(),
            name: key.name.clone(),
            prefix: key.prefix.clone(),
            last_used_at: key.last_used_at.map(|at| at.to_rfc3339()),
        }
    }
}

#[derive(Debug, Deserialize, Serialize)]
pub struct IssuedKeyResponse {
    pub key: String,
    pub details: ApiKeyResponse,
}
