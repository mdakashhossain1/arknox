//! Members of an organization and the invitations that bring them in
//! (`docs/specs/organization-members.md`).
//!
//! Membership is read on every request, so a person
//! who was removed finds nothing here from then on.

use axum::http::StatusCode;
use loco_rs::{
    auth::session::{CurrentUser, Session},
    prelude::*,
};
use serde::Deserialize;
use uuid::Uuid;

use super::{
    auth::{check_name, check_strength},
    coded_error,
};
use crate::{
    initializers::rate_limit::ClientAddress,
    members,
    models::{
        organization_invitations as invitations,
        organizations::{self, Role},
        users::{self, RegisterParams},
    },
    views::{
        auth::CurrentResponse,
        members::{
            InvitationResponse, InvitationView, JoinedResponse, MembersResponse, PersonResponse,
        },
        organizations::OrganizationResponse,
    },
};

#[derive(Debug, Deserialize)]
struct InviteParams {
    email: String,
    role: String,
}

#[derive(Debug, Deserialize)]
struct RoleParams {
    role: String,
}

#[derive(Debug, Deserialize)]
struct CodeParams {
    code: String,
}

#[derive(Debug, Deserialize)]
struct TokenParams {
    token: String,
}

#[derive(Debug, Deserialize)]
struct JoinParams {
    token: String,
    name: String,
    password: String,
    #[serde(default)]
    language: Option<String>,
}

/// A role by its exact name; [`Role::parse`] reads anything else as a member.
fn role(name: &str) -> Result<Role> {
    let role = Role::parse(name);
    if role.as_str() == name {
        Ok(role)
    } else {
        Err(coded_error(
            StatusCode::BAD_REQUEST,
            "invalid_request",
            "invalid_request",
        ))
    }
}

/// Everyone in the organization. Addresses and invitations are for owners and admins.
#[debug_handler]
async fn list(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    Path(pid): Path<Uuid>,
) -> Result<Response> {
    let (organization, own) = organizations::Model::find_for_member(&ctx.db, pid, user.id).await?;
    let manages = own.can_manage();
    let people = members::people(&ctx.db, organization.id).await?;
    let invitations = if manages {
        let open = invitations::Model::open_of(&ctx.db, organization.id).await?;
        Some(open.iter().map(InvitationResponse::new).collect())
    } else {
        None
    };
    format::json(MembersResponse {
        members: people
            .iter()
            .map(|(person, role)| PersonResponse::new(person, *role, person.id == user.id, manages))
            .collect(),
        invitations,
    })
}

#[debug_handler]
async fn invite(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    ClientAddress(ip): ClientAddress,
    Path(pid): Path<Uuid>,
    Json(params): Json<InviteParams>,
) -> Result<Response> {
    let role = role(&params.role)?;
    members::invite(&ctx, &user, pid, &params.email, role, ip.as_deref()).await?;
    format::json(())
}

#[debug_handler]
async fn send_again(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    ClientAddress(ip): ClientAddress,
    Path((pid, invitation)): Path<(Uuid, Uuid)>,
) -> Result<Response> {
    members::send_again(&ctx, &user, pid, invitation, ip.as_deref()).await?;
    format::json(())
}

#[debug_handler]
async fn cancel(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    ClientAddress(ip): ClientAddress,
    Path((pid, invitation)): Path<(Uuid, Uuid)>,
) -> Result<Response> {
    members::cancel(&ctx, &user, pid, invitation, ip.as_deref()).await?;
    format::json(())
}

#[debug_handler]
async fn change_role(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    ClientAddress(ip): ClientAddress,
    Path((pid, person)): Path<(Uuid, Uuid)>,
    Json(params): Json<RoleParams>,
) -> Result<Response> {
    let role = role(&params.role)?;
    members::change_role(&ctx, &user, pid, person, role, ip.as_deref()).await?;
    format::json(())
}

#[debug_handler]
async fn remove(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    ClientAddress(ip): ClientAddress,
    Path((pid, person)): Path<(Uuid, Uuid)>,
) -> Result<Response> {
    members::remove(&ctx, &user, pid, person, ip.as_deref()).await?;
    format::json(())
}

#[debug_handler]
async fn leave(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    ClientAddress(ip): ClientAddress,
    Path(pid): Path<Uuid>,
) -> Result<Response> {
    members::leave(&ctx, &user, pid, ip.as_deref()).await?;
    format::json(())
}

/// Mails the code that makes the person an owner too.
#[debug_handler]
async fn owner_code(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    Path((pid, person)): Path<(Uuid, Uuid)>,
) -> Result<Response> {
    let email = members::request_owner_code(&ctx, &user, pid, person).await?;
    format::json(serde_json::json!({ "email": email }))
}

#[debug_handler]
async fn make_owner(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    ClientAddress(ip): ClientAddress,
    Path((pid, person)): Path<(Uuid, Uuid)>,
    Json(params): Json<CodeParams>,
) -> Result<Response> {
    members::make_owner(&ctx, &user, pid, person, &params.code, ip.as_deref()).await?;
    format::json(())
}

/// What an invitation link is for, signed in or not. The token is in the body, so no log of
/// addresses holds it.
#[debug_handler]
async fn view(
    signed_in: Option<CurrentUser<users::Model>>,
    State(ctx): State<AppContext>,
    Json(params): Json<TokenParams>,
) -> Result<Response> {
    let reader = signed_in.map(|CurrentUser(person)| person);
    let shown = members::view(&ctx, &params.token, reader.as_ref()).await?;
    format::json(InvitationView {
        organization: shown.organization.name,
        organization_pid: (shown.reader == members::Reader::Member)
            .then(|| shown.organization.pid.to_string()),
        role: shown.role.as_str().to_owned(),
        invited_by: shown.invited_by,
        email: shown.email,
        reader: shown.reader.as_str().to_owned(),
    })
}

#[debug_handler]
async fn accept(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    ClientAddress(ip): ClientAddress,
    Json(params): Json<TokenParams>,
) -> Result<Response> {
    let (organization, role) = members::accept(&ctx, &user, &params.token, ip.as_deref()).await?;
    format::json(OrganizationResponse::new(&organization, role))
}

/// Opens an account for the invited address, joins and signs in.
#[debug_handler]
async fn register(
    State(ctx): State<AppContext>,
    ClientAddress(ip): ClientAddress,
    session: Session,
    Json(params): Json<JoinParams>,
) -> Result<Response> {
    let name = check_name(&params.name)?;
    let email = members::invited_address(&ctx.db, &params.token).await?;
    check_strength(&params.password, &name, &email).await?;
    let account = RegisterParams {
        email,
        password: params.password,
        name,
        language: params.language,
    };
    let (user, organization, role) =
        members::join_with_new_account(&ctx, &params.token, account, ip.as_deref()).await?;
    let session = session.renew().set_user_id(user.session_id());
    let answer = format::json(JoinedResponse {
        user: CurrentResponse::new(&user),
        organization: OrganizationResponse::new(&organization, role),
    })?;
    Ok((session, answer).into_response())
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/organizations")
        .add("/{pid}/members", get(list))
}

/// The writes; rate limited, answering `too_many_attempts`.
pub fn guarded_routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/organizations/{pid}")
        .add("/invitations", post(invite))
        .add("/invitations/{invitation}", delete(cancel))
        .add("/invitations/{invitation}/resend", post(send_again))
        .add("/members/{person}", patch(change_role).delete(remove))
        .add("/members/{person}/owner/code", post(owner_code))
        .add("/members/{person}/owner", post(make_owner))
        .add("/leave", post(leave))
}

/// What the link in an invitation opens; rate limited with counters of its own.
pub fn invitation_routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/invitations")
        .add("/view", post(view))
        .add("/accept", post(accept))
        .add("/register", post(register))
}
