use loco_rs::prelude::*;
use sea_orm::ActiveValue::Set;

pub use super::_entities::audit_logs::{self, ActiveModel, Entity, Model};

impl ActiveModelBehavior for ActiveModel {}

impl Model {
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
