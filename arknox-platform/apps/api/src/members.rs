//! Who belongs to an organization: invitations, roles, removing and leaving
//! (`docs/specs/organization-members.md`).
//!
//! Every change locks the organization's row first and reads the actor's role under it, so
//! two changes at once cannot leave an organization without an owner, and a role lost
//! meanwhile counts.

use axum::http::StatusCode;
use chrono::{Duration, Utc};
use loco_rs::prelude::*;
use sea_orm::{
    ActiveValue::Set, DatabaseTransaction, QueryOrder, QuerySelect, Statement, TransactionTrait,
};

use crate::{
    account_deletion::masked,
    clients,
    controllers::coded_error,
    identity::{new_token, normalize_email, token_hash},
    jobs::{self, NewJob},
    mailers::members::{InvitationMail, MembersMailer},
    models::{
        account_codes::{self, Purpose},
        audit_logs, memberships, organization_invitations as invitations,
        organizations::{self, Role},
        staff::is_email,
        users,
    },
    staff_access,
};

/// Live invitations an organization may have at once.
pub const LIVE_INVITATIONS: usize = 20;
/// Invitation mails one person may send in a day, for all their organizations.
pub const MAILS_PER_DAY: u64 = 50;
/// Invitation mails one address gets in a day, from anybody.
pub const MAILS_PER_ADDRESS: u64 = 5;
/// How soon the same organization may mail the same address again.
pub const QUIET_SECONDS: i64 = 60;

fn refused(status: StatusCode, code: &str) -> Error {
    coded_error(status, code, code)
}

fn conflict(code: &str) -> Error {
    refused(StatusCode::CONFLICT, code)
}

fn forbidden() -> Error {
    refused(StatusCode::FORBIDDEN, "forbidden")
}

/// Enough invitation mails for now; another code than the rate limit's, which says less.
fn mail_limit() -> Error {
    refused(StatusCode::TOO_MANY_REQUESTS, "invitation_limit")
}

fn ended() -> Error {
    refused(StatusCode::BAD_REQUEST, "invitation_ended")
}

fn invalid_code() -> Error {
    refused(StatusCode::BAD_REQUEST, "invalid_code")
}

/// The person who asks, in an organization locked for the change.
struct Within {
    organization: organizations::Model,
    membership: memberships::Model,
    role: Role,
}

async fn membership_of<C: ConnectionTrait>(
    db: &C,
    organization_id: i64,
    user_id: i64,
) -> Result<Option<memberships::Model>> {
    Ok(memberships::Entity::find()
        .filter(memberships::Column::OrganizationId.eq(organization_id))
        .filter(memberships::Column::UserId.eq(user_id))
        .one(db)
        .await?)
}

impl Within {
    async fn lock(txn: &DatabaseTransaction, pid: Uuid, user: &users::Model) -> Result<Self> {
        let organization = organizations::Model::lock_by_pid(txn, pid)
            .await?
            .ok_or(Error::NotFound)?;
        let membership = membership_of(txn, organization.id, user.id)
            .await?
            .ok_or(Error::NotFound)?;
        let role = Role::parse(&membership.role);
        Ok(Self {
            organization,
            membership,
            role,
        })
    }

    /// As [`Self::lock`], for owners and admins only.
    async fn manager(txn: &DatabaseTransaction, pid: Uuid, user: &users::Model) -> Result<Self> {
        let within = Self::lock(txn, pid, user).await?;
        if within.role.can_manage() {
            Ok(within)
        } else {
            Err(forbidden())
        }
    }

    /// As [`Self::lock`], for owners only.
    async fn owner(txn: &DatabaseTransaction, pid: Uuid, user: &users::Model) -> Result<Self> {
        let within = Self::lock(txn, pid, user).await?;
        if within.role == Role::Owner {
            Ok(within)
        } else {
            Err(forbidden())
        }
    }

    /// Owners decide about everyone; admins about members only.
    const fn may_decide_about(&self, role: Role) -> bool {
        matches!(
            (self.role, role),
            (Role::Owner, _) | (Role::Admin, Role::Member)
        )
    }

    /// Another person of the organization.
    async fn other(
        &self,
        txn: &DatabaseTransaction,
        user: Uuid,
    ) -> Result<(users::Model, memberships::Model)> {
        let person = users::Model::find_by_public_id(txn, user)
            .await?
            .ok_or(Error::NotFound)?;
        if person.id == self.membership.user_id {
            return Err(conflict("not_yourself"));
        }
        let membership = membership_of(txn, self.organization.id, person.id)
            .await?
            .ok_or(Error::NotFound)?;
        Ok((person, membership))
    }

    async fn record(
        &self,
        txn: &DatabaseTransaction,
        action: &str,
        target: String,
        ip: Option<&str>,
    ) -> Result<()> {
        audit_logs::Model::record_change(
            txn,
            self.organization.id,
            self.membership.user_id,
            action,
            target,
            None,
            ip,
        )
        .await?;
        Ok(())
    }
}

/// Everyone in an organization, in the order they joined.
///
/// # Errors
///
/// On a database error.
pub async fn people<C: ConnectionTrait>(
    db: &C,
    organization_id: i64,
) -> Result<Vec<(users::Model, Role)>> {
    let rows = memberships::Entity::find()
        .filter(memberships::Column::OrganizationId.eq(organization_id))
        .find_also_related(users::Entity)
        .order_by_asc(memberships::Column::Id)
        .all(db)
        .await?;
    Ok(rows
        .into_iter()
        .filter_map(|(membership, person)| Some((person?, Role::parse(&membership.role))))
        .collect())
}

/// Writes an invitation and queues its mail, within the limits.
async fn write_invitation(
    txn: &DatabaseTransaction,
    within: &Within,
    user: &users::Model,
    email: &str,
    role: Role,
) -> Result<Uuid> {
    let organization_id = within.organization.id;
    // The limits count across organizations, so invitations from several at once wait here,
    // always for the address first.
    for key in [format!("invited:{email}"), format!("inviter:{}", user.id)] {
        txn.execute_raw(Statement::from_sql_and_values(
            txn.get_database_backend(),
            "SELECT pg_advisory_xact_lock(hashtextextended($1, 0))",
            [key.into()],
        ))
        .await?;
    }
    let just_now = Utc::now() - Duration::seconds(QUIET_SECONDS);
    if invitations::Model::invited_since(txn, organization_id, email, just_now).await? {
        return Err(mail_limit());
    }
    let today = Utc::now() - Duration::days(1);
    let (sent, received) = invitations::Model::written_since(txn, user.id, email, today).await?;
    if sent >= MAILS_PER_DAY || received >= MAILS_PER_ADDRESS {
        return Err(mail_limit());
    }
    let row = invitations::Model::create(txn, organization_id, user.id, email, role).await?;
    jobs::enqueue(txn, NewJob::organization_invitation(row.pid)).await
}

/// Invites an address. The answer never says whether it has an Arknox account.
///
/// # Errors
///
/// `forbidden` for a role the person may not give out, `email_not_verified`,
/// `organization_suspended`, `invalid_email`, `already_member`, `already_invited`,
/// `too_many_invitations`, `invitation_limit` past the mail limits, or on a database error.
pub async fn invite(
    ctx: &AppContext,
    user: &users::Model,
    organization: Uuid,
    email: &str,
    role: Role,
    ip: Option<&str>,
) -> Result<()> {
    let email = normalize_email(email);
    let txn = ctx.db.begin().await?;
    let within = Within::manager(&txn, organization, user).await?;
    if role == Role::Owner || !within.may_decide_about(role) {
        return Err(forbidden());
    }
    may_send(&within, user)?;
    if !is_email(&email) {
        return Err(refused(StatusCode::BAD_REQUEST, "invalid_email"));
    }
    let people = people(&txn, within.organization.id).await?;
    if people.iter().any(|(person, _)| person.email == email) {
        return Err(conflict("already_member"));
    }
    let mut live = 0;
    for row in invitations::Model::open_of(&txn, within.organization.id).await? {
        if row.is_live() {
            live += 1;
            if row.email == email {
                return Err(conflict("already_invited"));
            }
        } else if row.email == email {
            row.cancel(&txn).await?;
        }
    }
    if live >= LIVE_INVITATIONS {
        return Err(conflict("too_many_invitations"));
    }
    let job = write_invitation(&txn, &within, user, &email, role).await?;
    within
        .record(&txn, "organization.member_invited", role_note(role), ip)
        .await?;
    txn.commit().await?;
    jobs::dispatch_soon(ctx, job).await;
    Ok(())
}

/// Invitations go out in the person's name, so their own address must be checked.
fn may_send(within: &Within, user: &users::Model) -> Result<()> {
    if within.organization.is_suspended() {
        return Err(refused(StatusCode::FORBIDDEN, "organization_suspended"));
    }
    if user.email_verified_at.is_none() {
        return Err(refused(StatusCode::FORBIDDEN, "email_not_verified"));
    }
    Ok(())
}

/// An open invitation of the organization that the person may decide about.
async fn open_invitation(
    txn: &DatabaseTransaction,
    within: &Within,
    pid: Uuid,
) -> Result<invitations::Model> {
    let row = invitations::Model::lock(txn, pid)
        .await?
        .filter(|row| {
            row.organization_id == within.organization.id
                && row.accepted_at.is_none()
                && row.cancelled_at.is_none()
        })
        .ok_or(Error::NotFound)?;
    if within.may_decide_about(row.role()) {
        Ok(row)
    } else {
        Err(forbidden())
    }
}

/// Mails an open invitation again with a new link and seven new days; the old link ends.
///
/// # Errors
///
/// `not_found`, `forbidden`, `email_not_verified`, `organization_suspended`,
/// `too_many_invitations` for one that ended when enough others wait, `invitation_limit`, or
/// on a database error.
pub async fn send_again(
    ctx: &AppContext,
    user: &users::Model,
    organization: Uuid,
    invitation: Uuid,
    ip: Option<&str>,
) -> Result<()> {
    let txn = ctx.db.begin().await?;
    let within = Within::manager(&txn, organization, user).await?;
    let row = open_invitation(&txn, &within, invitation).await?;
    may_send(&within, user)?;
    let others = invitations::Model::open_of(&txn, within.organization.id)
        .await?
        .iter()
        .filter(|other| other.is_live() && other.id != row.id)
        .count();
    if others >= LIVE_INVITATIONS {
        return Err(conflict("too_many_invitations"));
    }
    let note = role_note(row.role());
    let job = write_invitation(&txn, &within, user, &row.email, row.role()).await?;
    row.cancel(&txn).await?;
    within
        .record(&txn, "organization.member_invited", note, ip)
        .await?;
    txn.commit().await?;
    jobs::dispatch_soon(ctx, job).await;
    Ok(())
}

/// Ends an open invitation, so its link no longer works.
///
/// # Errors
///
/// `not_found`, `forbidden`, or on a database error.
pub async fn cancel(
    ctx: &AppContext,
    user: &users::Model,
    organization: Uuid,
    invitation: Uuid,
    ip: Option<&str>,
) -> Result<()> {
    let txn = ctx.db.begin().await?;
    let within = Within::manager(&txn, organization, user).await?;
    let row = open_invitation(&txn, &within, invitation).await?;
    let role = role_note(row.role());
    row.cancel(&txn).await?;
    within
        .record(&txn, "organization.invitation_cancelled", role, ip)
        .await?;
    txn.commit().await?;
    Ok(())
}

/// Writes and sends an invitation's mail; the job behind `NewJob::organization_invitation`.
///
/// The link's token is made here, so neither the job nor a log ever holds it. An invitation
/// that ended meanwhile, or whose organization was suspended, sends nothing.
///
/// # Errors
///
/// On a database error, or when the mail cannot be sent, so the job runs again.
pub async fn deliver_invitation(ctx: &AppContext, pid: Uuid) -> Result<()> {
    let txn = ctx.db.begin().await?;
    let Some(row) = invitations::Model::lock(&txn, pid)
        .await?
        .filter(invitations::Model::is_live)
    else {
        return Ok(());
    };
    let (Some(organization), Some(inviter)) = (
        organizations::Entity::find_by_id(row.organization_id)
            .one(&txn)
            .await?,
        users::Entity::find_by_id(row.invited_by).one(&txn).await?,
    ) else {
        return Ok(());
    };
    if organization.is_suspended() {
        return Ok(());
    }
    let token = new_token();
    let (email, role) = (row.email.clone(), row.role());
    let mut row = row.into_active_model();
    row.token_hash = Set(Some(token_hash(&token)));
    row.update(&txn).await?;
    txn.commit().await?;
    jobs::without_detail(
        MembersMailer::send_invitation(
            ctx,
            &email,
            &InvitationMail {
                organization: &organization.name,
                inviter: &inviter.name,
                inviter_email: &inviter.email,
                role,
                token: &token,
            },
            inviter.mail_language(),
        )
        .await,
    )
}

/// What an invitation link shows before anything is accepted.
pub struct Invitation {
    pub organization: organizations::Model,
    pub role: Role,
    pub invited_by: String,
    /// The invited address, all but its first letter hidden.
    pub email: String,
    pub reader: Reader,
}

/// Who opened the link.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reader {
    SignedOut,
    /// Signed in with the invited address.
    Invited,
    /// Signed in with the invited address, and in the organization already.
    Member,
    /// Signed in with another address.
    Other,
}

impl Reader {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SignedOut => "signed_out",
            Self::Invited => "invited",
            Self::Member => "member",
            Self::Other => "other",
        }
    }
}

/// # Errors
///
/// `invitation_ended` for a link that ended, was used or never was, and while the
/// organization is suspended; or on a database error.
pub async fn view(
    ctx: &AppContext,
    token: &str,
    reader: Option<&users::Model>,
) -> Result<Invitation> {
    let row = invitations::Model::find_by_token(&ctx.db, token)
        .await?
        .ok_or_else(ended)?;
    let organization = organizations::Entity::find_by_id(row.organization_id)
        .one(&ctx.db)
        .await?
        .filter(|organization| !organization.is_suspended())
        .ok_or_else(ended)?;
    let invited_by = users::Entity::find_by_id(row.invited_by)
        .one(&ctx.db)
        .await?
        .map_or_else(String::new, |person| person.name);
    let reader = match reader {
        None => Reader::SignedOut,
        Some(person) if person.email != row.email => Reader::Other,
        Some(person)
            if membership_of(&ctx.db, organization.id, person.id)
                .await?
                .is_some() =>
        {
            Reader::Member
        }
        Some(_) => Reader::Invited,
    };
    Ok(Invitation {
        role: row.role(),
        email: masked(&row.email),
        organization,
        invited_by,
        reader,
    })
}

/// Joins the organization a link invites the signed-in person to.
///
/// The link proves the mailbox and the session proves the account, as when an email check
/// link is opened, so an address nobody had checked counts as checked now.
///
/// # Errors
///
/// `invitation_ended`, `other_account` when the invitation is for another address, or on a
/// database error.
pub async fn accept(
    ctx: &AppContext,
    user: &users::Model,
    token: &str,
    ip: Option<&str>,
) -> Result<(organizations::Model, Role)> {
    let txn = ctx.db.begin().await?;
    let user = users::Model::lock(&txn, user.id)
        .await?
        .ok_or(Error::NotFound)?;
    let joined = join(&txn, user, token, ip).await?;
    txn.commit().await?;
    Ok(joined)
}

/// [`accept`] in the caller's transaction, for a person whose row it wrote or locked.
///
/// # Errors
///
/// As [`accept`].
pub async fn join(
    txn: &DatabaseTransaction,
    user: users::Model,
    token: &str,
    ip: Option<&str>,
) -> Result<(organizations::Model, Role)> {
    let found = invitations::Model::find_by_token(txn, token)
        .await?
        .ok_or_else(ended)?;
    // The organization before the invitation, as every other change takes them.
    let organization = organizations::Entity::find_by_id(found.organization_id)
        .lock_exclusive()
        .one(txn)
        .await?
        .filter(|organization| !organization.is_suspended())
        .ok_or_else(ended)?;
    let row = invitations::Model::lock(txn, found.pid)
        .await?
        .filter(invitations::Model::is_live)
        .ok_or_else(ended)?;
    if row.email != user.email {
        return Err(refused(StatusCode::FORBIDDEN, "other_account"));
    }
    let role = if let Some(membership) = membership_of(txn, organization.id, user.id).await? {
        // In it already; an invitation never changes a role.
        Role::parse(&membership.role)
    } else {
        let role = row.role();
        memberships::ActiveModel {
            organization_id: Set(organization.id),
            user_id: Set(user.id),
            role: Set(role.as_str().to_owned()),
            ..Default::default()
        }
        .insert(txn)
        .await?;
        audit_logs::Model::record_change(
            txn,
            organization.id,
            user.id,
            "organization.member_joined",
            role_note(role),
            None,
            ip,
        )
        .await?;
        role
    };
    let mut row = row.into_active_model();
    row.accepted_at = Set(Some(Utc::now().into()));
    row.update(txn).await?;
    if user.email_verified_at.is_none() {
        let user = user.into_active_model().verified(txn).await?;
        clients::claim(txn, &user).await?;
    }
    Ok((organization, role))
}

/// Opens an account for an invited address and joins, in one step. The link proves the
/// address, so it needs no check mail, and the person gets no organization of their own.
///
/// # Errors
///
/// `invitation_ended`, `account_exists` when the address has an account, or on a database
/// error.
pub async fn join_with_new_account(
    ctx: &AppContext,
    token: &str,
    mut params: users::RegisterParams,
    ip: Option<&str>,
) -> Result<(users::Model, organizations::Model, Role)> {
    let row = invitations::Model::find_by_token(&ctx.db, token)
        .await?
        .ok_or_else(ended)?;
    params.email = row.email;
    // Before the transaction, so no database connection waits for the slow hash.
    let password_hash = users::Model::new_password_hash(&params.password).await?;
    let txn = ctx.db.begin().await?;
    let created = users::Model::create_without_organization(&txn, &params, password_hash).await;
    let user = match created {
        Ok(user) => user,
        Err(ModelError::EntityAlreadyExists) => return Err(conflict("account_exists")),
        Err(err) => return Err(err.into()),
    };
    let user_id = user.id;
    let (organization, role) = join(&txn, user, token, ip).await?;
    let user = users::Model::lock(&txn, user_id)
        .await?
        .ok_or(Error::NotFound)?;
    audit_logs::Model::record(&txn, None, Some(user.id), "auth.login", ip).await?;
    txn.commit().await?;
    Ok((user, organization, role))
}

/// The invited address of a live link, for the checks of a new password.
///
/// # Errors
///
/// `invitation_ended`, or on a database error.
pub async fn invited_address(db: &DatabaseConnection, token: &str) -> Result<String> {
    Ok(invitations::Model::find_by_token(db, token)
        .await?
        .ok_or_else(ended)?
        .email)
}

async fn set_role(
    txn: &DatabaseTransaction,
    membership: memberships::Model,
    role: Role,
) -> Result<()> {
    let mut row = membership.into_active_model();
    row.role = Set(role.as_str().to_owned());
    row.update(txn).await?;
    Ok(())
}

/// Makes another person an admin or a member. Making an owner takes a code, see
/// [`make_owner`]. Invitations they sent that their new role may not send end.
///
/// # Errors
///
/// `not_found`, `forbidden`, `not_yourself`, or on a database error.
pub async fn change_role(
    ctx: &AppContext,
    user: &users::Model,
    organization: Uuid,
    person: Uuid,
    role: Role,
    ip: Option<&str>,
) -> Result<()> {
    if role == Role::Owner {
        return Err(forbidden());
    }
    let txn = ctx.db.begin().await?;
    // The owner who asks stays one, so an owner is always left.
    let within = Within::owner(&txn, organization, user).await?;
    let (person, membership) = within.other(&txn, person).await?;
    let before = Role::parse(&membership.role);
    if before == role {
        return Ok(());
    }
    set_role(&txn, membership, role).await?;
    let ended = (role == Role::Admin).then_some(Role::Admin);
    invitations::Model::cancel_sent_by(&txn, within.organization.id, person.id, ended).await?;
    within
        .record(
            &txn,
            "organization.role_changed",
            person_and_roles(&person, before, role),
            ip,
        )
        .await?;
    txn.commit().await?;
    Ok(())
}

/// `<public id>; role member>admin`; the staff log shows the person's address in place of
/// the id, and the role in the reader's language.
fn person_and_roles(person: &users::Model, before: Role, after: Role) -> String {
    format!("{}; {}>{}", person.pid, role_note(before), after.as_str())
}

fn role_note(role: Role) -> String {
    format!("role {}", role.as_str())
}

/// Takes a person out of the organization, at once: membership is read on every request.
/// Invitations they sent end with it.
///
/// # Errors
///
/// `not_found`, `forbidden`, `not_yourself`, or on a database error.
pub async fn remove(
    ctx: &AppContext,
    user: &users::Model,
    organization: Uuid,
    person: Uuid,
    ip: Option<&str>,
) -> Result<()> {
    let txn = ctx.db.begin().await?;
    let within = Within::manager(&txn, organization, user).await?;
    let (person, membership) = within.other(&txn, person).await?;
    if !within.may_decide_about(Role::parse(&membership.role)) {
        return Err(forbidden());
    }
    membership.delete(&txn).await?;
    invitations::Model::cancel_sent_by(&txn, within.organization.id, person.id, None).await?;
    within
        .record(
            &txn,
            "organization.member_removed",
            person.pid.to_string(),
            ip,
        )
        .await?;
    txn.commit().await?;
    Ok(())
}

/// The person leaves. The only owner cannot.
///
/// # Errors
///
/// `not_found`, `last_owner`, or on a database error.
pub async fn leave(
    ctx: &AppContext,
    user: &users::Model,
    organization: Uuid,
    ip: Option<&str>,
) -> Result<()> {
    let txn = ctx.db.begin().await?;
    let within = Within::lock(&txn, organization, user).await?;
    let owners = people(&txn, within.organization.id)
        .await?
        .iter()
        .filter(|(_, role)| *role == Role::Owner)
        .count();
    if within.role == Role::Owner && owners == 1 {
        return Err(conflict("last_owner"));
    }
    invitations::Model::cancel_sent_by(&txn, within.organization.id, user.id, None).await?;
    within
        .record(&txn, "organization.member_left", role_note(within.role), ip)
        .await?;
    within.membership.delete(&txn).await?;
    txn.commit().await?;
    Ok(())
}

/// What a code to make an owner is for, so it serves that person and organization only.
fn hand_over(organization: Uuid, person: Uuid) -> String {
    format!("{organization}:{person}")
}

/// Mails the owner the code that makes `person` an owner too. Answers the masked address.
///
/// # Errors
///
/// `not_found`, `forbidden`, `not_yourself`, `already_owner`, `too_many_attempts` past the
/// hourly limit, or on a database error.
pub async fn request_owner_code(
    ctx: &AppContext,
    user: &users::Model,
    organization: Uuid,
    person: Uuid,
) -> Result<String> {
    let txn = ctx.db.begin().await?;
    // The person before the organization, as joining takes them.
    let user = users::Model::lock(&txn, user.id)
        .await?
        .ok_or(Error::NotFound)?;
    let within = Within::owner(&txn, organization, &user).await?;
    let (person, membership) = within.other(&txn, person).await?;
    if Role::parse(&membership.role) == Role::Owner {
        return Err(conflict("already_owner"));
    }
    let code = account_codes::Model::request_for(
        &txn,
        user.id,
        Purpose::MakeOwner,
        Some(&hand_over(within.organization.pid, person.pid)),
    )
    .await?;
    let job = jobs::enqueue(&txn, NewJob::account_code(code.pid)).await?;
    txn.commit().await?;
    jobs::dispatch_soon(ctx, job).await;
    Ok(masked(&user.email))
}

/// Makes and mails a waiting code to make an owner. A code that was ended, used or already
/// mailed sends nothing, and so does one whose organization or person is gone.
///
/// # Errors
///
/// On a database error, or when the mail cannot be sent, so the job runs again.
pub async fn deliver_owner_code(ctx: &AppContext, pid: Uuid) -> Result<()> {
    let keys = staff_access::keys(ctx)?;
    let txn = ctx.db.begin().await?;
    let Some((code, digits)) =
        account_codes::Model::issue(&txn, &keys, pid, Purpose::MakeOwner).await?
    else {
        return Ok(());
    };
    let named = code
        .target
        .as_deref()
        .and_then(|target| target.split_once(':'))
        .and_then(|(organization, person)| {
            Some((organization.parse().ok()?, person.parse().ok()?))
        });
    let Some((organization, person)) = named else {
        return Ok(());
    };
    let (Some(user), Some(organization), Some(person)) = (
        users::Entity::find_by_id(code.user_id).one(&txn).await?,
        organizations::Model::find_by_pid(&txn, organization).await?,
        users::Model::find_by_public_id(&txn, person).await?,
    ) else {
        return Ok(());
    };
    txn.commit().await?;
    let sent = MembersMailer::send_owner_code(
        ctx,
        &user.email,
        &user.name,
        &person.name,
        &organization.name,
        &digits,
        user.mail_language(),
    )
    .await;
    if sent.is_err() {
        // Otherwise the next run finds the code issued and the person never gets one.
        code.withdraw(&ctx.db).await?;
    }
    jobs::without_detail(sent)
}

/// Makes another person an owner, once the mailed code is right. The one who asks stays an
/// owner until they leave.
///
/// # Errors
///
/// `invalid_code`, `too_many_attempts`, `not_found`, `forbidden`, `not_yourself`,
/// `already_owner`, or on a database error.
pub async fn make_owner(
    ctx: &AppContext,
    user: &users::Model,
    organization: Uuid,
    person: Uuid,
    code: &str,
    ip: Option<&str>,
) -> Result<()> {
    let keys = staff_access::keys(ctx)?;
    let checked =
        account_codes::Model::check(&ctx.db, &keys, user.id, Purpose::MakeOwner, code).await?;
    if checked.target.as_deref() != Some(hand_over(organization, person).as_str()) {
        return Err(invalid_code());
    }
    let txn = ctx.db.begin().await?;
    let within = Within::owner(&txn, organization, user).await?;
    let (person, membership) = within.other(&txn, person).await?;
    let before = Role::parse(&membership.role);
    if before == Role::Owner {
        return Err(conflict("already_owner"));
    }
    if !checked.spend(&txn).await? {
        return Err(invalid_code());
    }
    set_role(&txn, membership, Role::Owner).await?;
    within
        .record(
            &txn,
            "organization.owner_made",
            person_and_roles(&person, before, Role::Owner),
            ip,
        )
        .await?;
    txn.commit().await?;
    Ok(())
}

/// Locks the organizations a person belongs to, before their account goes, so nobody joins,
/// leaves or changes a role in them until it is done.
///
/// # Errors
///
/// On a database error.
pub async fn lock_organizations_of(txn: &DatabaseTransaction, user_id: i64) -> Result<()> {
    let ids: Vec<i64> = memberships::Entity::find()
        .filter(memberships::Column::UserId.eq(user_id))
        .all(txn)
        .await?
        .into_iter()
        .map(|membership| membership.organization_id)
        .collect();
    organizations::Entity::find()
        .filter(organizations::Column::Id.is_in(ids))
        .order_by_asc(organizations::Column::Id)
        .lock_exclusive()
        .all(txn)
        .await?;
    Ok(())
}
