//! Checking the profile phone number with a code sent by SMS. See
//! `docs/specs/account-extras.md`. Hidden while no SMS driver is configured.

use axum::http::StatusCode;
use chrono::Utc;
use loco_rs::prelude::*;
use sea_orm::{ActiveValue::Set, QuerySelect, TransactionTrait};

use crate::{
    activity::{self, Origin},
    controllers::coded_error,
    jobs::{self, Kind, NewJob},
    models::{
        account_codes::{self, Purpose, CODE_MINUTES},
        audit_logs, users,
    },
    settings::Settings,
    sms::{self, Message},
    staff_access,
};

fn refused(status: StatusCode, code: &str) -> Error {
    coded_error(status, code, code)
}

/// Whether phone numbers can be checked: an SMS driver is configured.
///
/// # Errors
///
/// When the settings are malformed.
pub fn available(ctx: &AppContext) -> Result<bool> {
    Ok(sms::provider(&Settings::load(&ctx.config)?.sms).is_some())
}

fn hidden() -> Error {
    refused(StatusCode::NOT_FOUND, "not_found")
}

impl NewJob {
    /// Makes and texts the code of a waiting phone check, named by its row.
    #[must_use]
    pub fn phone_code(code: Uuid) -> Self {
        Self {
            args: serde_json::json!({ "code": code }),
            ..Self::new(Kind::SmsPhoneCode)
        }
    }
}

/// Texts a code to the profile number. Answers the number, masked.
///
/// # Errors
///
/// `not_found` while SMS is off, `phone_missing` without a number, `phone_verified` when it is
/// checked already, `too_many_attempts` past the hourly limit, or on a database error.
pub async fn request_code(ctx: &AppContext, user: &users::Model) -> Result<String> {
    if !available(ctx)? {
        return Err(hidden());
    }
    let txn = ctx.db.begin().await?;
    let user = users::Entity::find_by_id(user.id)
        .lock_exclusive()
        .one(&txn)
        .await?
        .ok_or(Error::NotFound)?;
    let Some(phone) = user.phone.clone() else {
        return Err(refused(StatusCode::BAD_REQUEST, "phone_missing"));
    };
    if user.phone_verified_at.is_some() {
        return Err(refused(StatusCode::CONFLICT, "phone_verified"));
    }
    let code = account_codes::Model::request_for(&txn, user.id, Purpose::VerifyPhone, Some(&phone))
        .await?;
    let job = jobs::enqueue(&txn, NewJob::phone_code(code.pid)).await?;
    txn.commit().await?;
    jobs::dispatch_soon(ctx, job).await;
    Ok(sms::masked(&phone))
}

/// The job behind [`NewJob::phone_code`]. Sends nothing when the code was ended or sent
/// already, or the number changed since it was asked for.
///
/// # Errors
///
/// On a database error, or when the provider refuses, so the job runs again.
pub async fn deliver_code(ctx: &AppContext, pid: Uuid) -> Result<()> {
    let Some(provider) = sms::provider(&Settings::load(&ctx.config)?.sms) else {
        return Ok(());
    };
    let keys = staff_access::keys(ctx)?;
    let txn = ctx.db.begin().await?;
    let Some((code, digits)) =
        account_codes::Model::issue(&txn, &keys, pid, Purpose::VerifyPhone).await?
    else {
        return Ok(());
    };
    let user = users::Entity::find_by_id(code.user_id).one(&txn).await?;
    let to = code.target.clone();
    let Some((user, to)) = user
        .zip(to)
        .filter(|(user, to)| user.phone.as_deref() == Some(to))
    else {
        // The number changed: this code proves nothing now.
        account_codes::Model::end_all(&txn, code.user_id, Purpose::VerifyPhone).await?;
        txn.commit().await?;
        return Ok(());
    };
    txn.commit().await?;
    let message = Message {
        to,
        text: sms::phone_code_text(user.mail_language(), &digits, CODE_MINUTES),
    };
    if let Err(err) = provider.send(&message).await {
        tracing::warn!(error = %err, provider = provider.key(), "SMS could not be sent");
        // Otherwise the next run finds the code issued and the person never gets one.
        code.withdraw(&ctx.db).await?;
        return Err(Error::Message("sms_send_failed".to_owned()));
    }
    Ok(())
}

/// Marks the profile number checked once the texted code is right.
///
/// # Errors
///
/// `not_found` while SMS is off, `invalid_code` (also when the number changed since the code
/// was sent), `too_many_attempts`, or on a database error.
pub async fn verify(
    ctx: &AppContext,
    user: users::Model,
    code: &str,
    origin: &Origin,
) -> Result<users::Model> {
    if !available(ctx)? {
        return Err(hidden());
    }
    let keys = staff_access::keys(ctx)?;
    let checked =
        account_codes::Model::check(&ctx.db, &keys, user.id, Purpose::VerifyPhone, code).await;
    let checked = activity::counting_wrong_code(ctx, &user, &origin.place, checked).await?;
    let txn = ctx.db.begin().await?;
    let user = users::Entity::find_by_id(user.id)
        .lock_exclusive()
        .one(&txn)
        .await?
        .ok_or(Error::NotFound)?;
    let same_number = user.phone.is_some() && user.phone == checked.target;
    if !same_number || !checked.spend(&txn).await? {
        return Err(refused(StatusCode::BAD_REQUEST, "invalid_code"));
    }
    let mut row = user.into_active_model();
    row.phone_verified_at = Set(Some(Utc::now().into()));
    let user = row.update(&txn).await?;
    let ip = origin.ip.as_deref();
    audit_logs::Model::record(&txn, None, Some(user.id), "auth.phone_verified", ip).await?;
    txn.commit().await?;
    Ok(user)
}
