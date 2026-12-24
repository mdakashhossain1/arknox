//! A client deleting their own account. See `docs/specs/account-extras.md`.
//!
//! The person confirms with their password and a code mailed to them. Their sign-in,
//! phone, photo, memberships and open codes go; payment and audit records stay, naming
//! only the public id the account had, so nothing in them points back to the person.
//! An organization they alone belong to is deleted with them when nothing else refers
//! to it; otherwise it stays, without members, for staff, and its API keys are revoked.

use axum::http::StatusCode;
use loco_rs::{auth::session_store, prelude::*};
use sea_orm::{DatabaseTransaction, FromQueryResult, QuerySelect, Statement, TransactionTrait};
use serde::Serialize;

use crate::{
    activity::{self, Origin},
    controllers::coded_error,
    identity::refusal,
    jobs::{self, NewJob},
    mailers::account::AccountMailer,
    members,
    models::{
        _entities::{files as file_rows, memberships, organization_invitations, organizations},
        account_codes::{self, Purpose},
        api_keys, audit_logs, bank_transfers,
        users::{self, PasswordCheck},
    },
    staff_access,
};

/// Why an organization keeps the person from deleting their account.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Reason {
    /// They are its only owner and others belong to it: hand it over or remove them first.
    Members,
    /// They alone belong to it and its balance holds money: spend or withdraw it first.
    Balance,
    /// They alone belong to it and a bank transfer it reported, for the balance or a
    /// project, waits for staff: wait until staff approve or reject it.
    Transfer,
}

#[derive(Debug, Clone, Serialize)]
pub struct Blocker {
    pub organization: Uuid,
    pub name: String,
    pub reason: Reason,
}

#[derive(FromQueryResult)]
struct Membership {
    organization_id: i64,
    pid: Uuid,
    name: String,
    role: String,
    members: i64,
    owners: i64,
}

async fn memberships_of<C: ConnectionTrait>(db: &C, user_id: i64) -> Result<Vec<Membership>> {
    Ok(
        Membership::find_by_statement(Statement::from_sql_and_values(
            db.get_database_backend(),
            "SELECT m.organization_id, o.pid, o.name, m.role, \
             (SELECT count(*) FROM memberships x WHERE x.organization_id = m.organization_id) \
                 AS members, \
             (SELECT count(*) FROM memberships x WHERE x.organization_id = m.organization_id \
                 AND x.role = 'owner') AS owners \
         FROM memberships m JOIN organizations o ON o.id = m.organization_id \
         WHERE m.user_id = $1 ORDER BY m.id",
            [user_id.into()],
        ))
        .all(db)
        .await?,
    )
}

#[derive(FromQueryResult)]
struct Holding {
    holds: bool,
}

/// Whether any currency's balance of the organization is above zero.
async fn holds_money<C: ConnectionTrait>(db: &C, organization_id: i64) -> Result<bool> {
    let row = Holding::find_by_statement(Statement::from_sql_and_values(
        db.get_database_backend(),
        "SELECT EXISTS (SELECT 1 FROM (SELECT DISTINCT ON (currency) balance_after \
             FROM balance_entries WHERE organization_id = $1 ORDER BY currency, seq DESC) latest \
             WHERE balance_after > 0) AS holds",
        [organization_id.into()],
    ))
    .one(db)
    .await?;
    Ok(row.is_some_and(|row| row.holds))
}

/// Whether a bank transfer the organization reported still waits for staff.
async fn transfer_waiting<C: ConnectionTrait>(db: &C, organization_id: i64) -> Result<bool> {
    Ok(!bank_transfers::Model::pending_of(db, organization_id)
        .await?
        .is_empty())
}

/// What keeps the person from deleting their account now. Empty when nothing does.
///
/// # Errors
///
/// On a database error.
pub async fn blockers<C: ConnectionTrait>(db: &C, user: &users::Model) -> Result<Vec<Blocker>> {
    let mut found = Vec::new();
    for membership in memberships_of(db, user.id).await? {
        let reason =
            if membership.role == "owner" && membership.owners == 1 && membership.members > 1 {
                Some(Reason::Members)
            } else if membership.members == 1 && holds_money(db, membership.organization_id).await?
            {
                Some(Reason::Balance)
            } else if membership.members == 1
                && transfer_waiting(db, membership.organization_id).await?
            {
                Some(Reason::Transfer)
            } else {
                None
            };
        if let Some(reason) = reason {
            found.push(Blocker {
                organization: membership.pid,
                name: membership.name,
                reason,
            });
        }
    }
    Ok(found)
}

fn blocked() -> Error {
    coded_error(StatusCode::CONFLICT, "account_blocked", "account_blocked")
}

/// The address with all but its first letter hidden, to say where a code went.
#[must_use]
pub fn masked(email: &str) -> String {
    let (local, domain) = email.split_once('@').unwrap_or((email, ""));
    let first: String = local.chars().take(1).collect();
    format!("{first}***@{domain}")
}

/// Mails a deletion code. Answers the masked address it goes to.
///
/// # Errors
///
/// `account_blocked` while an organization keeps the account, `too_many_attempts` past the
/// hourly limit, or on a database error.
pub async fn request_code(ctx: &AppContext, user: &users::Model) -> Result<String> {
    let txn = ctx.db.begin().await?;
    let user = users::Entity::find_by_id(user.id)
        .lock_exclusive()
        .one(&txn)
        .await?
        .ok_or(Error::NotFound)?;
    if !blockers(&txn, &user).await?.is_empty() {
        return Err(blocked());
    }
    let code = account_codes::Model::request(&txn, user.id, Purpose::DeleteAccount).await?;
    let job = jobs::enqueue(&txn, NewJob::account_code(code.pid)).await?;
    txn.commit().await?;
    jobs::dispatch_soon(ctx, job).await;
    Ok(masked(&user.email))
}

/// Makes and mails a waiting code; the job behind `NewJob::account_code`. A code that was
/// ended, used or already mailed sends nothing.
///
/// # Errors
///
/// On a database error, or when the mail cannot be sent, so the job runs again.
pub async fn deliver_code(ctx: &AppContext, pid: Uuid) -> Result<()> {
    let keys = staff_access::keys(ctx)?;
    let txn = ctx.db.begin().await?;
    let Some((code, digits)) =
        account_codes::Model::issue(&txn, &keys, pid, Purpose::DeleteAccount).await?
    else {
        return Ok(());
    };
    let Some(user) = users::Entity::find_by_id(code.user_id).one(&txn).await? else {
        return Ok(());
    };
    txn.commit().await?;
    let sent = AccountMailer::send_delete_code(
        ctx,
        &user.email,
        &user.name,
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

fn wrong_password() -> Error {
    coded_error(
        StatusCode::BAD_REQUEST,
        "invalid_current_password",
        "invalid_current_password",
    )
}

fn too_many() -> Error {
    coded_error(
        StatusCode::TOO_MANY_REQUESTS,
        "too_many_attempts",
        "too_many_attempts",
    )
}

/// Deletes the account once the password and the mailed code are right.
///
/// # Errors
///
/// `account_blocked`, `invalid_current_password`, `invalid_code`, `too_many_attempts`, or on
/// a database error.
pub async fn delete(
    ctx: &AppContext,
    user: users::Model,
    password: &str,
    code: &str,
    origin: &Origin,
) -> Result<()> {
    let ip = origin.ip.as_deref();
    if !blockers(&ctx.db, &user).await?.is_empty() {
        return Err(blocked());
    }
    match user
        .check_current_password(&ctx.db, password, ip)
        .await
        .map_err(refusal)?
    {
        PasswordCheck::Correct => {}
        PasswordCheck::Wrong => return Err(wrong_password()),
        PasswordCheck::TooManyAttempts => return Err(too_many()),
    }
    let keys = staff_access::keys(ctx)?;
    let checked =
        account_codes::Model::check(&ctx.db, &keys, user.id, Purpose::DeleteAccount, code).await;
    let checked = activity::counting_wrong_code(ctx, &user, &origin.place, checked).await?;

    let txn = ctx.db.begin().await?;
    let user = users::Entity::find_by_id(user.id)
        .lock_exclusive()
        .one(&txn)
        .await?
        .ok_or(Error::NotFound)?;
    members::lock_organizations_of(&txn, user.id).await?;
    // Checked again under the lock: nobody joined or paid in since.
    if !blockers(&txn, &user).await?.is_empty() {
        return Err(blocked());
    }
    if !checked.spend(&txn).await? {
        return Err(coded_error(
            StatusCode::BAD_REQUEST,
            "invalid_code",
            "invalid_code",
        ));
    }
    let photo = erase_locked(&txn, &user, ip).await?;
    txn.commit().await?;
    after_erase(ctx, &user, photo).await?;
    // The account is gone, so there is no row a job could name; the note is sent now and a
    // failure is only logged.
    if let Err(err) =
        AccountMailer::send_deleted(ctx, &user.email, &user.name, user.mail_language()).await
    {
        tracing::warn!(error = %err, "could not send the account deleted mail");
    }
    Ok(())
}

/// Deletes a locked account inside the caller's transaction, whose organizations the caller
/// locked too ([`members::lock_organizations_of`]).
///
/// Memberships, organizations it alone belonged to (see [`remove_or_close`]), open codes,
/// the photo's row and the name on store orders and downloads go. Answers the photo, whose bytes go once the transaction has
/// committed (see [`after_erase`]).
///
/// # Errors
///
/// On a database error.
pub async fn erase_locked(
    txn: &DatabaseTransaction,
    user: &users::Model,
    ip: Option<&str>,
) -> Result<Option<file_rows::Model>> {
    let photo = match user.avatar_file_id {
        Some(id) => file_rows::Entity::find_by_id(id).one(txn).await?,
        None => None,
    };
    let alone: Vec<i64> = memberships_of(txn, user.id)
        .await?
        .into_iter()
        .filter(|membership| membership.members == 1)
        .map(|membership| membership.organization_id)
        .collect();
    memberships::Entity::delete_many()
        .filter(memberships::Column::UserId.eq(user.id))
        .exec(txn)
        .await?;
    for organization_id in alone {
        remove_or_close(txn, organization_id, user.id, ip).await?;
    }
    organization_invitations::Entity::delete_many()
        .filter(organization_invitations::Column::Email.eq(&user.email))
        .exec(txn)
        .await?;
    audit_logs::Model::record(txn, None, Some(user.id), "account.deleted", ip).await?;
    users::Entity::delete_by_id(user.id).exec(txn).await?;
    // After the row went, which waits for a download still being counted for them.
    forget_in_store(txn, user.pid).await?;
    crate::activity::sign_ins::forget(txn, user.pid).await?;
    if let Some(photo) = &photo {
        file_rows::Entity::delete_by_id(photo.id).exec(txn).await?;
    }
    Ok(photo)
}

/// Blanks the person's name and address on store orders and downloads, which stay for the
/// money and download records and name only the public id the account had.
async fn forget_in_store(txn: &DatabaseTransaction, pid: Uuid) -> Result<()> {
    for sql in [
        "UPDATE projects SET by_name = '' WHERE by_pid = $1 AND by_name <> ''",
        "UPDATE store_orders SET by_name = '' WHERE by_user_pid = $1 AND by_name <> ''",
        "UPDATE store_downloads SET by_name = '', ip = NULL WHERE by_user_pid = $1",
    ] {
        txn.execute_raw(Statement::from_sql_and_values(
            txn.get_database_backend(),
            sql,
            [pid.into()],
        ))
        .await?;
    }
    Ok(())
}

/// After [`erase_locked`] committed: removes the photo's bytes and ends every session.
///
/// # Errors
///
/// When the sessions cannot be ended.
pub async fn after_erase(
    ctx: &AppContext,
    user: &users::Model,
    photo: Option<file_rows::Model>,
) -> Result<()> {
    if let Some(photo) = &photo {
        crate::files::discard(ctx, photo).await;
    }
    session_store::sign_out_everywhere(ctx, &user.session_id()).await?;
    Ok(())
}

/// An organization the person alone belonged to: deleted when nothing refers to it (its
/// keys go with it), otherwise kept for staff with its keys revoked.
async fn remove_or_close(
    db: &DatabaseTransaction,
    organization_id: i64,
    user_id: i64,
    ip: Option<&str>,
) -> Result<()> {
    let attempt = db.begin().await?;
    let deleted = organizations::Entity::delete_by_id(organization_id)
        .exec(&attempt)
        .await;
    if deleted.is_ok() {
        attempt.commit().await?;
        audit_logs::Model::record(
            db,
            Some(organization_id),
            Some(user_id),
            "organization.deleted",
            ip,
        )
        .await?;
    } else {
        // Bills, payments or a client profile refer to it.
        attempt.rollback().await?;
        if api_keys::Model::revoke_all(db, organization_id).await? > 0 {
            audit_logs::Model::record(
                db,
                Some(organization_id),
                Some(user_id),
                "api_key.revoked",
                ip,
            )
            .await?;
        }
    }
    Ok(())
}
