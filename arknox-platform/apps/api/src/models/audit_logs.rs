use chrono::{DateTime, Utc};
use loco_rs::prelude::*;
use sea_orm::{ActiveValue::Set, PaginatorTrait};

pub use super::_entities::audit_logs::{self, ActiveModel, Column, Entity, Model};

impl ActiveModelBehavior for ActiveModel {}

impl Model {
    /// # Errors
    ///
    /// On a database error.
    pub async fn count_since<C: ConnectionTrait>(
        db: &C,
        user_id: i64,
        action: &str,
        since: DateTime<Utc>,
    ) -> ModelResult<u64> {
        Ok(Entity::find()
            .filter(Column::UserId.eq(user_id))
            .filter(Column::Action.eq(action))
            .filter(Column::CreatedAt.gte(since))
            .count(db)
            .await?)
    }

    /// # Errors
    ///
    /// When the row cannot be written.
    pub async fn record<C: ConnectionTrait>(
        db: &C,
        organization_id: Option<i64>,
        user_id: Option<i64>,
        action: &str,
    ) -> ModelResult<()> {
        ActiveModel {
            organization_id: Set(organization_id),
            user_id: Set(user_id),
            action: Set(action.to_owned()),
            ..Default::default()
        }
        .insert(db)
        .await?;
        Ok(())
    }
}
