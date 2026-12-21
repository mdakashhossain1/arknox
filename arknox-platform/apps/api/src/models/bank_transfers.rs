use loco_rs::prelude::*;
use sea_orm::QueryOrder;
use uuid::Uuid;

pub use super::_entities::bank_transfers::{ActiveModel, Column, Entity, Model};

impl ActiveModelBehavior for ActiveModel {}

impl Model {
    /// The money claimed: before tax plus tax for a project, the money itself for the
    /// balance.
    #[must_use]
    pub const fn claimed(&self) -> i64 {
        self.amount.saturating_add(self.tax)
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

    /// The organization's waiting transfers, oldest first.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn pending_of<C: ConnectionTrait>(
        db: &C,
        organization_id: i64,
    ) -> ModelResult<Vec<Self>> {
        Ok(Entity::find()
            .filter(Column::OrganizationId.eq(organization_id))
            .filter(Column::Status.eq("pending"))
            .order_by_asc(Column::Id)
            .all(db)
            .await?)
    }
}
