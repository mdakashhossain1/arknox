//! Links that download an archive once.

use chrono::{DateTime, Utc};
use loco_rs::prelude::*;
use sea_orm::{ActiveValue::Set, DatabaseTransaction, QuerySelect};

use super::{audit, by_pid, conflict, stored_bytes, Model, Month};
use crate::{
    billing::Actor,
    identity::{new_token, token_hash},
    models::{
        _entities::{activity_archives, activity_download_links},
        staff,
    },
    staff_access::not_found,
};

/// How long a download link works, once.
pub const LINK_MINUTES: i64 = 5;

/// Makes a link that downloads an archive once, for the person who asked.
///
/// # Errors
///
/// `not_found`, `archive_not_ready` for a month without a stored file, or on a database error.
pub async fn link(
    txn: &DatabaseTransaction,
    person: &staff::Model,
    archive: Uuid,
) -> Result<(String, DateTime<Utc>)> {
    let archive = by_pid(txn, archive).await?.ok_or_else(not_found)?;
    if !archive.has_file() {
        return Err(conflict("archive_not_ready"));
    }
    let token = new_token();
    let expires = Utc::now() + chrono::Duration::minutes(LINK_MINUTES);
    activity_download_links::ActiveModel {
        token_hash: Set(token_hash(&token)),
        archive_id: Set(archive.id),
        staff_id: Set(person.id),
        expires_at: Set(expires.into()),
        ..Default::default()
    }
    .insert(txn)
    .await?;
    Ok((token, expires))
}

async fn live_link<C: ConnectionTrait>(
    db: &C,
    person: &staff::Model,
    token: &str,
) -> Result<(activity_download_links::Model, Model)> {
    let link = activity_download_links::Entity::find()
        .filter(activity_download_links::Column::TokenHash.eq(token_hash(token)))
        .filter(activity_download_links::Column::StaffId.eq(person.id))
        .filter(activity_download_links::Column::UsedAt.is_null())
        .filter(activity_download_links::Column::ExpiresAt.gt(Utc::now()))
        .lock_exclusive()
        .one(db)
        .await?
        .ok_or_else(not_found)?;
    let archive = activity_archives::Entity::find_by_id(link.archive_id)
        .one(db)
        .await?
        .filter(Model::has_file)
        .ok_or_else(not_found)?;
    Ok((link, archive))
}

/// The file a link is for, checked and read with no transaction open. [`redeem`] uses the link.
///
/// # Errors
///
/// `not_found` for an unknown, used or expired link or one another person asked for,
/// `archive_unreadable` when storage does not give back the file that was written.
pub async fn linked(
    ctx: &AppContext,
    person: &staff::Model,
    token: &str,
) -> Result<(String, Vec<u8>)> {
    let (_, archive) = live_link(&ctx.db, person, token).await?;
    let bytes = stored_bytes(ctx, &archive)
        .await
        .map_err(|_| conflict("archive_unreadable"))?;
    Ok((
        format!("activity-{}.zip", Month(archive.month).name()),
        bytes,
    ))
}

/// Uses a link and writes the download in the audit log, together.
///
/// # Errors
///
/// `not_found` as [`linked`], or on a database error.
pub async fn redeem(
    txn: &DatabaseTransaction,
    person: &staff::Model,
    ip: Option<&str>,
    token: &str,
) -> Result<()> {
    let (link, archive) = live_link(txn, person, token).await?;
    let mut link = link.into_active_model();
    link.used_at = Set(Some(Utc::now().into()));
    link.update(txn).await?;
    let actor = Actor {
        staff: Some(person),
        ip,
    };
    audit(
        txn,
        actor,
        "activity_archive_downloaded",
        Month(archive.month),
    )
    .await
}
