use loco_rs::prelude::*;
use sea_orm::QueryOrder;
use uuid::Uuid;

pub use super::_entities::projects::{ActiveModel, Column, Entity, Model};

impl ActiveModelBehavior for ActiveModel {}

impl Model {
    /// # Errors
    ///
    /// On a database error.
    pub async fn find_by_pid<C: ConnectionTrait>(db: &C, pid: Uuid) -> ModelResult<Option<Self>> {
        Ok(Entity::find().filter(Column::Pid.eq(pid)).one(db).await?)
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
    pub async fn of_organization<C: ConnectionTrait>(
        db: &C,
        organization_id: i64,
    ) -> ModelResult<Vec<Self>> {
        Ok(Entity::find()
            .filter(Column::OrganizationId.eq(organization_id))
            .order_by_desc(Column::Id)
            .all(db)
            .await?)
    }
}
