use loco_rs::prelude::*;
use sea_orm::QueryOrder;

pub use super::_entities::payment_reminders::{ActiveModel, Column, Entity, Model};

impl ActiveModelBehavior for ActiveModel {}

impl Model {
    /// The organization's latest reminder, of either kind.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn latest<C: ConnectionTrait>(
        db: &C,
        organization_id: i64,
    ) -> ModelResult<Option<Self>> {
        Ok(Entity::find()
            .filter(Column::OrganizationId.eq(organization_id))
            .order_by_desc(Column::CreatedAt)
            .order_by_desc(Column::Id)
            .one(db)
            .await?)
    }
}
