use loco_rs::prelude::*;
use sea_orm::QueryOrder;
use uuid::Uuid;

pub use super::_entities::project_payments::{ActiveModel, Column, Entity, Model};

impl ActiveModelBehavior for ActiveModel {}

impl Model {
    /// # Errors
    ///
    /// On a database error.
    pub async fn find_in_project<C: ConnectionTrait>(
        db: &C,
        project_id: i64,
        pid: Uuid,
    ) -> ModelResult<Option<Self>> {
        Ok(Entity::find()
            .filter(Column::ProjectId.eq(project_id))
            .filter(Column::Pid.eq(pid))
            .one(db)
            .await?)
    }

    /// # Errors
    ///
    /// On a database error.
    pub async fn find_by_request_key<C: ConnectionTrait>(
        db: &C,
        key: Uuid,
    ) -> ModelResult<Option<Self>> {
        Ok(Entity::find()
            .filter(Column::RequestKey.eq(key))
            .one(db)
            .await?)
    }

    /// # Errors
    ///
    /// On a database error.
    pub async fn reversal_of<C: ConnectionTrait>(db: &C, id: i64) -> ModelResult<Option<Self>> {
        Ok(Entity::find()
            .filter(Column::ReversesId.eq(id))
            .one(db)
            .await?)
    }

    /// Oldest first.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn of_projects<C: ConnectionTrait>(
        db: &C,
        project_ids: Vec<i64>,
    ) -> ModelResult<Vec<Self>> {
        Ok(Entity::find()
            .filter(Column::ProjectId.eq_any(project_ids))
            .order_by_asc(Column::Id)
            .all(db)
            .await?)
    }
}
