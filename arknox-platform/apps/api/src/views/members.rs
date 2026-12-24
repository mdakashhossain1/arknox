use serde::Serialize;

use super::{auth::CurrentResponse, organizations::OrganizationResponse};
use crate::models::{organization_invitations, organizations::Role, users};

#[derive(Debug, Serialize)]
pub struct MembersResponse {
    pub members: Vec<PersonResponse>,
    /// Only for owners and admins.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invitations: Option<Vec<InvitationResponse>>,
}

#[derive(Debug, Serialize)]
pub struct PersonResponse {
    pub pid: String,
    pub name: String,
    pub role: String,
    /// The person who asks.
    pub you: bool,
    /// Only for owners and admins.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
}

impl PersonResponse {
    #[must_use]
    pub fn new(person: &users::Model, role: Role, you: bool, with_email: bool) -> Self {
        Self {
            pid: person.pid.to_string(),
            name: person.name.clone(),
            role: role.as_str().to_owned(),
            you,
            email: with_email.then(|| person.email.clone()),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct InvitationResponse {
    pub pid: String,
    pub email: String,
    pub role: String,
    pub ends_at: String,
    /// Its seven days are over; it can still be sent again.
    pub ended: bool,
}

impl InvitationResponse {
    #[must_use]
    pub fn new(row: &organization_invitations::Model) -> Self {
        Self {
            pid: row.pid.to_string(),
            email: row.email.clone(),
            role: row.role.clone(),
            ends_at: row.ends_at.to_rfc3339(),
            ended: !row.is_live(),
        }
    }
}

/// What the page behind an invitation link shows.
#[derive(Debug, Serialize)]
pub struct InvitationView {
    pub organization: String,
    /// Only for someone who is in it already.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_pid: Option<String>,
    pub role: String,
    pub invited_by: String,
    /// The invited address, all but its first letter hidden.
    pub email: String,
    /// `signed_out`, `invited`, `member` or `other`.
    pub reader: String,
}

#[derive(Debug, Serialize)]
pub struct JoinedResponse {
    pub user: CurrentResponse,
    pub organization: OrganizationResponse,
}
