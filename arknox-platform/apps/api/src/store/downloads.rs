//! Downloads of a paid order's files.
//!
//! A client asks for a link that works once, for a few minutes; using it is what counts
//! against the item's limit. Staff may download a file of a paid order within its download
//! time; that is logged, not counted.

use std::fmt::Write;

use chrono::{DateTime, Duration, FixedOffset, Utc};
use loco_rs::prelude::*;
use rand::RngCore;
use sea_orm::{ActiveValue::Set, DatabaseTransaction, PaginatorTrait, QueryOrder, QuerySelect};
use sha2::{Digest, Sha256};

use super::{
    catalog::sold_at,
    orders::{self, downloads_until, Order, State},
};
use crate::{
    billing::{conflict, Actor},
    models::{
        _entities::{
            files as file_rows, store_download_links, store_downloads, store_order_items,
            store_orders, store_product_files,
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

/// The item of `order` and a file of its product, both by public id.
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

/// How many downloads of this file the client has left on this item.
async fn left<C: ConnectionTrait>(
    db: &C,
    item: &store_order_items::Model,
    file_id: i64,
) -> Result<u64> {
    let left = u64::try_from(item.download_limit)
        .unwrap_or(0)
        .saturating_sub(count(db, item.id, file_id).await?);
    if left == 0 {
        return Err(conflict("download_limit"));
    }
    Ok(left)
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
) -> Result<DateTime<FixedOffset>> {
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
    Ok(at)
}

/// Locks an order's item, so its links and downloads are counted one request at a time.
async fn locked_item(txn: &DatabaseTransaction, id: i64) -> Result<store_order_items::Model> {
    store_order_items::Entity::find_by_id(id)
        .lock_exclusive()
        .one(txn)
        .await?
        .ok_or_else(not_found)
}

/// Makes a single-use link for a client to download one file. Answers the token and when it
/// stops working.
///
/// No more links work at a time than downloads are left: the oldest unused ones end. The new
/// link always works, so a link that was lost on the way keeps nobody from the file.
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
    let paid_at = open_for_download(txn, order, &item).await?;
    if !sold_at(&file, Some(paid_at)) {
        return Err(not_found());
    }
    let item = locked_item(txn, item.id).await?;
    let left = left(txn, &item, file.id).await?;
    let surplus: Vec<i64> = store_download_links::Entity::find()
        .filter(store_download_links::Column::ItemId.eq(item.id))
        .filter(store_download_links::Column::ProductFileId.eq(file.id))
        .filter(store_download_links::Column::UsedAt.is_null())
        .filter(store_download_links::Column::ExpiresAt.gt(Utc::now()))
        .order_by_desc(store_download_links::Column::Id)
        .offset(left - 1)
        .all(txn)
        .await?
        .into_iter()
        .map(|link| link.id)
        .collect();
    store_download_links::Entity::delete_many()
        .filter(store_download_links::Column::Id.is_in(surplus))
        .exec(txn)
        .await?;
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

/// The link of a token, while it is unused and in time, for the person who asked for it.
async fn live_link<C: ConnectionTrait>(
    db: &C,
    user: &users::Model,
    token: &str,
) -> Result<store_download_links::Model> {
    if token.len() != 64 || !token.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(not_found());
    }
    store_download_links::Entity::find()
        .filter(store_download_links::Column::TokenHash.eq(hash(token)))
        .filter(store_download_links::Column::UserId.eq(user.id))
        .one(db)
        .await?
        .filter(is_live)
        .ok_or_else(not_found)
}

fn is_live(link: &store_download_links::Model) -> bool {
    link.used_at.is_none() && link.expires_at > Utc::now()
}

/// The file of a link and the organization of its order, when its person may download it now.
async fn allowed<C: ConnectionTrait>(
    db: &C,
    user: &users::Model,
    link: &store_download_links::Model,
    item: &store_order_items::Model,
) -> Result<(store_product_files::Model, i64)> {
    let order = store_orders::Entity::find_by_id(item.order_id)
        .one(db)
        .await?
        .ok_or_else(not_found)?;
    if !crate::billing::notices::still_manages(db, user, order.organization_id).await? {
        return Err(not_found());
    }
    suspended(db, order.organization_id).await?;
    let file = store_product_files::Entity::find_by_id(link.product_file_id)
        .one(db)
        .await?
        .ok_or_else(not_found)?;
    let paid_at = open_for_download(db, &order, item).await?;
    if !sold_at(&file, Some(paid_at)) {
        return Err(not_found());
    }
    left(db, item, file.id).await?;
    Ok((file, order.organization_id))
}

/// The stored file a link is for, checked but not counted: the caller reads its bytes with no
/// transaction open, then calls [`redeem`].
///
/// # Errors
///
/// As [`redeem`].
pub async fn linked<C: ConnectionTrait>(
    db: &C,
    user: &users::Model,
    token: &str,
) -> Result<file_rows::Model> {
    let link = live_link(db, user, token).await?;
    let item = store_order_items::Entity::find_by_id(link.item_id)
        .one(db)
        .await?
        .ok_or_else(not_found)?;
    let (file, _) = allowed(db, user, &link, &item).await?;
    file_rows::Entity::find_by_id(file.file_id)
        .one(db)
        .await?
        .ok_or_else(not_found)
}

/// Uses a link: checks it once more under the item's lock and counts the download. A link
/// works once. Answers the organization whose order it was.
///
/// # Errors
///
/// `not_found` for an unknown, used or expired link, one another person asked for, or when the
/// person no longer manages the organization; `organization_suspended`, `not_paid`,
/// `order_closed`, `download_expired` or `download_limit`.
pub async fn redeem(
    txn: &DatabaseTransaction,
    user: &users::Model,
    token: &str,
    ip: Option<&str>,
) -> Result<i64> {
    // The item first, as when a link is made; then the link as it is under the lock.
    let item = locked_item(txn, live_link(txn, user, token).await?.item_id).await?;
    let link = live_link(txn, user, token).await?;
    let (file, organization_id) = allowed(txn, user, &link, &item).await?;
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
    Ok(organization_id)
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
    let paid_at = open_for_download(txn, order, &item).await?;
    if !sold_at(&file, Some(paid_at)) {
        return Err(not_found());
    }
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
