use loco_rs::prelude::*;
use sea_orm::QuerySelect;
use uuid::Uuid;

pub use super::_entities::mail_connections::{ActiveModel, Column, Entity, Model};

impl ActiveModelBehavior for ActiveModel {}

/// Binds an encrypted password to its row, so it cannot be copied to another one.
#[must_use]
pub fn password_context(pid: Uuid) -> String {
    format!("mail_connection:{pid}:password")
}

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
}
