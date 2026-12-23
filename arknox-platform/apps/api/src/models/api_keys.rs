use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use loco_rs::prelude::*;
use rand::RngCore;
use sea_orm::{sea_query::Expr, ActiveValue::Set, QueryOrder};
use uuid::Uuid;

use crate::identity::token_hash;

pub use super::_entities::api_keys::{self, ActiveModel, Column, Entity, Model};

const KEY_PREFIX: &str = "ak_";
const SHOWN_PREFIX_LENGTH: usize = 10;

impl ActiveModelBehavior for ActiveModel {}

impl Model {
    /// Returns the stored row and the full key, which cannot be recovered later.
    ///
    /// # Errors
    ///
    /// When the row cannot be written.
    pub async fn issue<C: ConnectionTrait>(
        db: &C,
        organization_id: i64,
        name: &str,
    ) -> ModelResult<(Self, String)> {
        let mut bytes = [0_u8; 32];
        rand::rng().fill_bytes(&mut bytes);
        let key = format!("{KEY_PREFIX}{}", URL_SAFE_NO_PAD.encode(bytes));
        let row = ActiveModel {
            pid: Set(Uuid::new_v4()),
            organization_id: Set(organization_id),
            name: Set(name.to_owned()),
            prefix: Set(key.chars().take(SHOWN_PREFIX_LENGTH).collect()),
            key_hash: Set(token_hash(&key)),
            ..Default::default()
        }
        .insert(db)
        .await?;
        Ok((row, key))
    }

    /// # Errors
    ///
    /// `EntityNotFound` for an unknown or revoked key, or one of a suspended organization.
    pub async fn authenticate(db: &DatabaseConnection, key: &str) -> ModelResult<Self> {
        let row = Entity::find()
            .filter(Column::KeyHash.eq(token_hash(key)))
            .filter(Column::RevokedAt.is_null())
            // A suspended organization's keys stop at once, without being revoked.
            .filter(Expr::cust(
                "NOT EXISTS (SELECT 1 FROM organizations o \
                 WHERE o.id = api_keys.organization_id AND o.suspended_at IS NOT NULL)",
            ))
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)?;
        let mut active: ActiveModel = row.into();
        active.last_used_at = Set(Some(chrono::Utc::now().into()));
        Ok(active.update(db).await?)
    }

    /// # Errors
    ///
    /// On a database error.
    pub async fn list_active<C: ConnectionTrait>(
        db: &C,
        organization_id: i64,
    ) -> ModelResult<Vec<Self>> {
        Ok(Entity::find()
            .filter(Column::OrganizationId.eq(organization_id))
            .filter(Column::RevokedAt.is_null())
            .order_by_desc(Column::Id)
            .all(db)
            .await?)
    }

    /// Returns how many keys were revoked.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn revoke_all<C: ConnectionTrait>(db: &C, organization_id: i64) -> ModelResult<u64> {
        Ok(Entity::update_many()
            .col_expr(Column::RevokedAt, Expr::current_timestamp())
            .filter(Column::OrganizationId.eq(organization_id))
            .filter(Column::RevokedAt.is_null())
            .exec(db)
            .await?
            .rows_affected)
    }

    /// # Errors
    ///
    /// `EntityNotFound` when the key is not an active key of this organization.
    pub async fn revoke<C: ConnectionTrait>(
        db: &C,
        organization_id: i64,
        pid: Uuid,
    ) -> ModelResult<()> {
        let row = Entity::find()
            .filter(Column::OrganizationId.eq(organization_id))
            .filter(Column::Pid.eq(pid))
            .filter(Column::RevokedAt.is_null())
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)?;
        let mut active: ActiveModel = row.into();
        active.revoked_at = Set(Some(chrono::Utc::now().into()));
        active.update(db).await?;
        Ok(())
    }
}
