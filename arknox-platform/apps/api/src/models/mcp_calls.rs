use chrono::{DateTime, Utc};
use loco_rs::prelude::*;
use sea_orm::{ActiveValue::Set, PaginatorTrait, QueryOrder, QuerySelect};

pub use super::_entities::mcp_calls::{self, ActiveModel, Column, Entity, Model};

impl ActiveModelBehavior for ActiveModel {}

/// How long calls are kept.
pub const KEPT_DAYS: i64 = 90;

impl Model {
    /// # Errors
    ///
    /// When the row cannot be written.
    pub async fn record<C: ConnectionTrait>(
        db: &C,
        token_id: i64,
        tool: &str,
        outcome: &str,
        target: Option<String>,
        ip: Option<&str>,
    ) -> ModelResult<()> {
        ActiveModel {
            token_id: Set(token_id),
            tool: Set(tool.chars().take(60).collect()),
            outcome: Set(outcome.to_owned()),
            target: Set(target.map(|target| target.chars().take(200).collect())),
            ip: Set(ip.map(str::to_owned)),
            ..Default::default()
        }
        .insert(db)
        .await?;
        Ok(())
    }

    /// Calls the token made since a moment.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn count_since<C: ConnectionTrait>(
        db: &C,
        token_id: i64,
        since: DateTime<Utc>,
    ) -> ModelResult<u64> {
        Ok(Entity::find()
            .filter(Column::TokenId.eq(token_id))
            .filter(Column::CreatedAt.gt(since))
            .count(db)
            .await?)
    }

    /// Whether any token did `tool` with this outcome since a moment.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn did_since<C: ConnectionTrait>(
        db: &C,
        tool: &str,
        outcome: &str,
        since: DateTime<Utc>,
    ) -> ModelResult<bool> {
        Ok(Entity::find()
            .filter(Column::Tool.eq(tool))
            .filter(Column::Outcome.eq(outcome))
            .filter(Column::CreatedAt.gt(since))
            .one(db)
            .await?
            .is_some())
    }

    /// The latest calls of every token, newest first.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn recent<C: ConnectionTrait>(db: &C, limit: u64) -> ModelResult<Vec<Self>> {
        Ok(Entity::find()
            .order_by_desc(Column::CreatedAt)
            .order_by_desc(Column::Id)
            .limit(limit)
            .all(db)
            .await?)
    }

    /// Deletes the calls older than [`KEPT_DAYS`].
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn forget_old<C: ConnectionTrait>(db: &C) -> ModelResult<()> {
        Entity::delete_many()
            .filter(Column::CreatedAt.lt(Utc::now() - chrono::Duration::days(KEPT_DAYS)))
            .exec(db)
            .await?;
        Ok(())
    }
}
