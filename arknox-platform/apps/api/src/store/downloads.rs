//! Downloads of a paid order's files.
//!
//! A client asks for a link that works once, for a few minutes; using it is what counts against the item's limit. Staff may download a file of
//! a paid order within its download time; that is logged, not counted.

use std::fmt::Write;

use chrono::{Duration, Utc};
use loco_rs::prelude::*;
use rand::RngCore;
use sea_orm::{ActiveValue::Set, DatabaseTransaction, PaginatorTrait, QuerySelect};
use sha2::{Digest, Sha256};

use super::orders::{self, downloads_until, Order, State};
use crate::{
    billing::{conflict, Actor},
    models::{
        _entities::{
            files as file_rows, store_download_links, store_downloads, store_order_items,
            store_product_files,
        },
        audit_logs, users,
    },
    staff_access::not_found,
};

/// How long a download link works.
pub const LINK_MINUTES: i64 = 5;

fn hash(token: &str) -> String {
    Sha256::digest(token.as_bytes())
        .iter()
        .fold(String::with_capacity(64), |mut hex, byte| {
            let _ = write!(hex, "{byte:02x}");
            hex
        })
}

/// What a download is for: an order's item and one file of its product.
pub struct Target {
    pub item: store_order_items::Model,
    pub file: store_product_files::Model,
}

/// The item of `order` and the live file of its product, both by public id.
async fn target<C: ConnectionTrait>(
    db: &C,
    order: &Order,
    item: Uuid,
    file: Uuid,
) -> Result<Target> {
    let item = store_order_items::Entity::find()
        .filter(store_order_items::Column::Pid.eq(item))
        .filter(store_order_items::Column::OrderId.eq(order.id))
        .one(db)
        .await?
        .ok_or_else(not_found)?;
    let file = store_product_files::Entity::find()
        .filter(store_product_files::Column::Pid.eq(file))
        .filter(store_product_files::Column::ProductId.eq(item.product_id))
        .filter(store_product_files::Column::RemovedAt.is_null())
        .one(db)
        .await?
        .ok_or_else(not_found)?;
    Ok(Target { item, file })
}

/// How often a client downloaded this file of this item.
///
/// # Errors
///
/// On a database error.
pub async fn count<C: ConnectionTrait>(db: &C, item_id: i64, file_id: i64) -> Result<u64> {
    Ok(store_downloads::Entity::find()
        .filter(store_downloads::Column::ItemId.eq(item_id))
        .filter(store_downloads::Column::ProductFileId.eq(file_id))
        .filter(store_downloads::Column::ByUserPid.is_not_null())
        .count(db)
        .await?)
}

/// Refuses while the organization is suspended.
async fn suspended<C: ConnectionTrait>(db: &C, organization_id: i64) -> Result<()> {
    let organization = crate::models::organizations::Entity::find_by_id(organization_id)
        .one(db)
        .await?
        .ok_or_else(not_found)?;
    if organization.suspended_at.is_some() {
        return Err(conflict("organization_suspended"));
    }
    Ok(())
}

/// Refuses unless the order is paid and still within the item's download time.
async fn open_for_download<C: ConnectionTrait>(
    db: &C,
    order: &Order,
    item: &store_order_items::Model,
) -> Result<()> {
    let paid = orders::paid(db, order).await?;
    match orders::state(order, &paid) {
        State::Paid => {}
        State::AwaitingPayment => return Err(conflict("not_paid")),
        State::Cancelled | State::Refunded => return Err(conflict("order_closed")),
    }
    let at = paid.at.ok_or_else(|| conflict("not_paid"))?;
    if Utc::now() > downloads_until(at, item) {
        return Err(conflict("download_expired"));
    }
    Ok(())
}

/// Makes a single-use link for a client to download one file. Answers the token and when it
/// stops working.
///
/// # Errors
///
/// `not_found`, `not_paid`, `order_closed`, `download_expired` or `download_limit`.
pub async fn link(
    txn: &DatabaseTransaction,
    order: &Order,
    user: &users::Model,
    item: Uuid,
    file: Uuid,
) -> Result<(String, chrono::DateTime<Utc>)> {
    let Target { item, file } = target(txn, order, item, file).await?;
    suspended(txn, order.organization_id).await?;
    open_for_download(txn, order, &item).await?;
    if count(txn, item.id, file.id).await? >= u64::try_from(item.download_limit).unwrap_or(0) {
        return Err(conflict("download_limit"));
    }
    let mut bytes = [0_u8; 32];
    rand::rng().fill_bytes(&mut bytes);
    let token = bytes
        .iter()
        .fold(String::with_capacity(64), |mut hex, byte| {
            let _ = write!(hex, "{byte:02x}");
            hex
        });
    let expires = Utc::now() + Duration::minutes(LINK_MINUTES);
    store_download_links::ActiveModel {
        token_hash: Set(hash(&token)),
        item_id: Set(item.id),
        product_file_id: Set(file.id),
        user_id: Set(user.id),
        expires_at: Set(expires.into()),
        ..Default::default()
    }
    .insert(txn)
    .await?;
    Ok((token, expires))
}

/// Uses a link: checks it once more under the item's lock, counts the download and answers
/// the file to send. A link works once.
///
/// # Errors
///
/// `not_found` for an unknown, used or expired link; `not_paid`, `order_closed`,
/// `download_expired`, `download_limit` or `forbidden` when the person no longer manages the
/// organization.
pub async fn redeem(
    txn: &DatabaseTransaction,
    token: &str,
    ip: Option<&str>,
) -> Result<file_rows::Model> {
    if token.len() != 64 || !token.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(not_found());
    }
    let link = store_download_links::Entity::find()
        .filter(store_download_links::Column::TokenHash.eq(hash(token)))
        .lock_exclusive()
        .one(txn)
        .await?
        .filter(|link| link.used_at.is_none() && link.expires_at > Utc::now())
        .ok_or_else(not_found)?;
    let item = store_order_items::Entity::find_by_id(link.item_id)
        .lock_exclusive()
        .one(txn)
        .await?
        .ok_or_else(not_found)?;
    let order = crate::models::_entities::store_orders::Entity::find_by_id(item.order_id)
        .one(txn)
        .await?
        .ok_or_else(not_found)?;
    let user = users::Entity::find_by_id(link.user_id)
        .one(txn)
        .await?
        .ok_or_else(not_found)?;
    if !crate::billing::notices::still_manages(txn, &user, order.organization_id).await? {
        return Err(not_found());
    }
    suspended(txn, order.organization_id).await?;
    let file = store_product_files::Entity::find_by_id(link.product_file_id)
        .one(txn)
        .await?
        .filter(|file| file.removed_at.is_none())
        .ok_or_else(not_found)?;
    open_for_download(txn, &order, &item).await?;
    if count(txn, item.id, file.id).await? >= u64::try_from(item.download_limit).unwrap_or(0) {
        return Err(conflict("download_limit"));
    }
    let mut spent = link.into_active_model();
    spent.used_at = Set(Some(Utc::now().into()));
    spent.update(txn).await?;
    store_downloads::ActiveModel {
        item_id: Set(item.id),
        product_file_id: Set(file.id),
        // Without the name: it is read from the account, and goes with it.
        by_user_pid: Set(Some(user.pid)),
        ip: Set(ip.map(str::to_owned)),
        ..Default::default()
    }
    .insert(txn)
    .await?;
    file_rows::Entity::find_by_id(file.file_id)
        .one(txn)
        .await?
        .ok_or_else(not_found)
}

/// A staff download of a file of a paid order within its download time, logged.
///
/// # Errors
///
/// `not_found`, `not_paid`, `order_closed` or `download_expired`.
pub async fn staff(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    order: &Order,
    item: Uuid,
    file: Uuid,
) -> Result<file_rows::Model> {
    let Target { item, file } = target(txn, order, item, file).await?;
    open_for_download(txn, order, &item).await?;
    let person = actor.staff.ok_or_else(not_found)?;
    let stored = file_rows::Entity::find_by_id(file.file_id)
        .one(txn)
        .await?
        .ok_or_else(not_found)?;
    store_downloads::ActiveModel {
        item_id: Set(item.id),
        product_file_id: Set(file.id),
        by_staff_pid: Set(Some(person.pid)),
        by_name: Set(person.name.clone()),
        ip: Set(actor.ip.map(str::to_owned)),
        ..Default::default()
    }
    .insert(txn)
    .await?;
    let mut event = actor.event("store_file_downloaded", Some(order.organization_id));
    event.target = Some(format!("{}; {}", order.number, stored.name));
    audit_logs::Model::record_staff(txn, event).await?;
    Ok(stored)
}
