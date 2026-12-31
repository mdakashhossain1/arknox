//! Mail jobs. A job names the person by public id only; the address, and any token
//! the mail carries, are read when the mail is written, so no secret or personal data
//! waits in the job row or in a delivery. A link's token is made here and only its hash
//! is stored.
//!
//! Each handler checks that the mail is still wanted and does nothing otherwise, so a
//! job that runs again sends at most another copy of a current, valid message.

use chrono::Utc;
use loco_rs::prelude::*;
use sea_orm::TransactionTrait;
use serde_json::{json, Value};

use super::{Kind, NewJob};
use crate::{
    mailers::{auth::AuthMailer, staff::StaffMailer},
    models::{
        account_codes::{self, Purpose},
        staff, users,
    },
};

const USER: &str = "user";
const STAFF: &str = "staff";

impl NewJob {
    fn naming(kind: Kind, key: &str, pid: Uuid) -> Self {
        Self {
            args: json!({ key: pid }),
            ..Self::new(kind)
        }
    }

    /// The email check mail for a customer account, with a new link.
    #[must_use]
    pub fn account_verify(user: Uuid) -> Self {
        Self::naming(Kind::MailAccountVerify, USER, user)
    }

    /// The password reset mail for a customer account, with a new link.
    #[must_use]
    pub fn account_reset(user: Uuid) -> Self {
        Self::naming(Kind::MailAccountReset, USER, user)
    }

    /// A new sign-in link for an invited or reset staff member.
    #[must_use]
    pub fn staff_link(staff: Uuid) -> Self {
        Self::naming(Kind::MailStaffLink, STAFF, staff)
    }

    /// Makes and mails the one-time code of a waiting `account_codes` row.
    #[must_use]
    pub fn account_code(code: Uuid) -> Self {
        Self::naming(Kind::MailAccountCode, "code", code)
    }

    /// Makes and mails the link of a live `organization_invitations` row.
    #[must_use]
    pub fn organization_invitation(invitation: Uuid) -> Self {
        Self::naming(Kind::MailOrganizationInvitation, "invitation", invitation)
    }

    /// Tells the support address about one stored contact message.
    #[must_use]
    pub fn contact_message(message: Uuid) -> Self {
        Self::naming(Kind::MailContactMessage, "message", message)
    }

    /// Tells a staff member that the code step is locked, and until when.
    #[must_use]
    pub fn staff_code_locked(staff: Uuid) -> Self {
        Self::naming(Kind::MailStaffCodeLocked, STAFF, staff)
    }
}

/// Keeps the mail server's answer, which often quotes the address, out of the job row:
/// the detail goes to the log and the row gets a fixed code.
///
/// # Errors
///
/// `mail_send_failed` when the mail was not sent.
pub fn without_detail(sent: Result<()>) -> Result<()> {
    sent.map_err(|err| {
        tracing::warn!(error = %err, "mail job could not send");
        Error::Message("mail_send_failed".to_owned())
    })
}

/// The public id a mail job names under `key`.
pub(super) fn named(args: &Value, key: &str) -> Result<Uuid> {
    args.get(key)
        .and_then(Value::as_str)
        .and_then(|pid| Uuid::parse_str(pid).ok())
        .ok_or_else(|| {
            tracing::warn!(key, "mail job without a valid public id");
            Error::Message("job_args_invalid".to_owned())
        })
}

pub(super) async fn account_verify(ctx: &AppContext, args: &Value) -> Result<()> {
    let Some(user) = users::Model::find_by_public_id(&ctx.db, named(args, USER)?).await? else {
        return Ok(());
    };
    let Some(token) = user.issue_verification_token(&ctx.db).await? else {
        return Ok(());
    };
    without_detail(AuthMailer::send_welcome(ctx, &user.email, &token, user.mail_language()).await)
}

pub(super) async fn account_reset(ctx: &AppContext, args: &Value) -> Result<()> {
    let Some(user) = users::Model::find_by_public_id(&ctx.db, named(args, USER)?).await? else {
        return Ok(());
    };
    let Some(token) = user.issue_reset_token(&ctx.db).await? else {
        return Ok(());
    };
    let name = user.email_verified_at.map(|_| user.name.as_str());
    without_detail(
        AuthMailer::send_reset(ctx, &user.email, name, &token, user.mail_language()).await,
    )
}

/// Issues the link only when the mail is written: a waiting job holds no secret.
pub(super) async fn staff_link(ctx: &AppContext, args: &Value) -> Result<()> {
    let txn = ctx.db.begin().await?;
    let waiting = staff::Model::lock_by_pid(&txn, named(args, STAFF)?)
        .await?
        .filter(|person| person.disabled_at.is_none() && person.password_hash.is_none());
    let Some(person) = waiting else {
        return Ok(());
    };
    let token = person.issue_link(&txn).await?;
    txn.commit().await?;
    without_detail(StaffMailer::send_link(ctx, &person.email, &token).await)
}

/// Reads the lock from the row, so a lock that has ended or been cleared sends nothing.
pub(super) async fn staff_code_locked(ctx: &AppContext, args: &Value) -> Result<()> {
    let Some(person) = staff::Model::find_by_pid(&ctx.db, named(args, STAFF)?).await? else {
        return Ok(());
    };
    match person.code_locked_until.map(|until| until.to_utc()) {
        Some(until) if until > Utc::now() => {
            without_detail(StaffMailer::send_code_locked(ctx, &person.email, until).await)
        }
        _ => Ok(()),
    }
}

pub(super) async fn quotation(ctx: &AppContext, args: &Value) -> Result<()> {
    crate::sales::mail::deliver(ctx, named(args, "activity")?).await
}

pub(super) async fn quotation_code(ctx: &AppContext, args: &Value) -> Result<()> {
    without_detail(crate::sales::link::deliver_code(ctx, named(args, "code")?).await)
}

pub(super) async fn project_notice(ctx: &AppContext, args: &Value) -> Result<()> {
    crate::billing::notices::deliver(ctx, named(args, "notice")?, named(args, "user")?).await
}

pub(super) async fn bank_transfer(ctx: &AppContext, args: &Value) -> Result<()> {
    crate::billing::notices::deliver_transfer(ctx, named(args, "transfer")?, named(args, "user")?)
        .await
}

pub(super) async fn payment_reminder(ctx: &AppContext, args: &Value) -> Result<()> {
    crate::billing::reminders::deliver(ctx, named(args, "reminder")?, named(args, "user")?).await
}

pub(super) async fn quotation_accepted(ctx: &AppContext, args: &Value) -> Result<()> {
    let to_company = args.get("to").and_then(Value::as_str) == Some("company");
    without_detail(
        crate::sales::link::deliver_confirmation(ctx, named(args, "quotation")?, to_company).await,
    )
}

pub(super) async fn account_code(ctx: &AppContext, args: &Value) -> Result<()> {
    let pid = named(args, "code")?;
    let code = account_codes::Entity::find()
        .filter(account_codes::Column::Pid.eq(pid))
        .one(&ctx.db)
        .await?;
    match code {
        Some(code) if code.purpose == Purpose::MakeOwner.as_str() => {
            crate::members::deliver_owner_code(ctx, pid).await
        }
        _ => crate::account_deletion::deliver_code(ctx, pid).await,
    }
}

pub(super) async fn organization_invitation(ctx: &AppContext, args: &Value) -> Result<()> {
    crate::members::deliver_invitation(ctx, named(args, "invitation")?).await
}

pub(super) async fn birthday(ctx: &AppContext, args: &Value) -> Result<()> {
    crate::birthdays::deliver(ctx, named(args, USER)?).await
}

pub(super) async fn phone_code(ctx: &AppContext, args: &Value) -> Result<()> {
    crate::phone_verification::deliver_code(ctx, named(args, "code")?).await
}

pub(super) async fn store_order(ctx: &AppContext, args: &Value) -> Result<()> {
    crate::store::mail::deliver(ctx, named(args, "order")?, named(args, "user")?).await
}

pub(super) async fn new_country(ctx: &AppContext, args: &Value) -> Result<()> {
    crate::activity::sign_ins::deliver(ctx, named(args, "signIn")?).await
}

pub(super) async fn contact_message(ctx: &AppContext, args: &Value) -> Result<()> {
    crate::contact::deliver_email(ctx, named(args, "message")?).await
}

pub(super) async fn store_order_cancelled(ctx: &AppContext, args: &Value) -> Result<()> {
    crate::store::mail::deliver_cancelled(ctx, named(args, "order")?, named(args, "user")?).await
}

pub(super) async fn gateway_reversal(ctx: &AppContext, args: &Value) -> Result<()> {
    crate::billing::reversals::deliver_notice(ctx, named(args, "reversal")?, named(args, "user")?)
        .await
}
