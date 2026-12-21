//! A client's own account: name, phone number and profile photo.
//!
//! The phone and photo belong to the person, not to an organization. The photo is a private
//! file that only the person can read; staff do not see it.

use loco_rs::prelude::*;
use sea_orm::{ActiveValue::Set, QuerySelect, TransactionTrait};

use crate::{
    files::{self, Checked},
    models::{_entities::files as file_rows, users},
};

/// A change to the profile form. `phone: None` leaves the number as it is; `Some(None)`
/// clears it.
pub struct ProfileChange {
    pub name: String,
    pub phone: Option<Option<(String, &'static str)>>,
}

async fn locked<C: ConnectionTrait>(db: &C, user: &users::Model) -> Result<users::Model> {
    users::Entity::find_by_id(user.id)
        .lock_exclusive()
        .one(db)
        .await?
        .ok_or(Error::NotFound)
}

/// Saves the name and, when given, the phone number.
///
/// # Errors
///
/// When the database fails.
pub async fn update_profile(
    db: &DatabaseConnection,
    user: users::Model,
    change: ProfileChange,
) -> Result<users::Model> {
    let mut row = user.into_active_model();
    row.name = Set(change.name);
    if let Some(phone) = change.phone {
        let (phone, country) = phone.map_or((None, None), |(phone, country)| {
            (Some(phone), Some(country.to_owned()))
        });
        row.phone = Set(phone);
        row.phone_country = Set(country);
    }
    Ok(row.update(db).await?)
}

/// Replaces the profile photo, or removes it when `upload` is `None`. The replaced file's row
/// goes in the same transaction; its bytes are removed once that has committed.
///
/// # Errors
///
/// When storage or the database fails.
pub async fn set_avatar(
    ctx: &AppContext,
    user: &users::Model,
    upload: Option<Checked>,
) -> Result<users::Model> {
    let txn = ctx.db.begin().await?;
    let current = locked(&txn, user).await?;
    let file = match upload {
        Some(checked) => Some(files::save(ctx, &txn, &current, checked).await?.id),
        None => None,
    };
    let old = match current.avatar_file_id {
        Some(id) => file_rows::Entity::find_by_id(id).one(&txn).await?,
        None => None,
    };
    let mut row = current.into_active_model();
    row.avatar_file_id = Set(file);
    let updated = row.update(&txn).await?;
    if let Some(old) = &old {
        file_rows::Entity::delete_by_id(old.id).exec(&txn).await?;
    }
    txn.commit().await?;
    if let Some(old) = &old {
        files::discard(ctx, old).await;
    }
    Ok(updated)
}

/// The person's profile photo, if they have one.
///
/// # Errors
///
/// When the database fails.
pub async fn avatar<C: ConnectionTrait>(
    db: &C,
    user: &users::Model,
) -> Result<Option<file_rows::Model>> {
    let Some(id) = user.avatar_file_id else {
        return Ok(None);
    };
    Ok(file_rows::Entity::find_by_id(id)
        .one(db)
        .await?
        .filter(|file| file.kind == files::Kind::Avatar.as_str() && file.by_pid == user.pid))
}
