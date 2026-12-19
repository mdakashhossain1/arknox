use loco_rs::prelude::*;
use sea_orm::QuerySelect;
use uuid::Uuid;

pub use super::_entities::mail_senders::{ActiveModel, Column, Entity, Model};

impl ActiveModelBehavior for ActiveModel {}

impl Model {
    /// # Errors
    ///
    /// On a database error.
    pub async fn lock_by_pid<C: ConnectionTrait>(db: &C, pid: Uuid) -> ModelResult<Option<Self>> {
        Ok(Entity::find()
            .filter(Column::Pid.eq(pid))
            .lock_exclusive()
            .one(db)
            .await?)
    }

    /// # Errors
    ///
    /// On a database error.
    pub async fn find_by_pid<C: ConnectionTrait>(db: &C, pid: Uuid) -> ModelResult<Option<Self>> {
        Ok(Entity::find().filter(Column::Pid.eq(pid)).one(db).await?)
    }
}
