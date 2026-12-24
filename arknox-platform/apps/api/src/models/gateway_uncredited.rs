use loco_rs::prelude::*;
use sea_orm::{QueryOrder, QuerySelect};

pub use super::_entities::gateway_uncredited::{ActiveModel, Column, Entity, Model};

impl ActiveModelBehavior for ActiveModel {}

pub const WAITING: &str = "waiting";
pub const CREDITED: &str = "credited";
pub const REFUNDED: &str = "refunded";

/// How many decided payments the staff list shows after the waiting ones.
const DECIDED_SHOWN: u64 = 50;

impl Model {
    /// # Errors
    ///
    /// On a database error.
    pub async fn find_by_payment<C: ConnectionTrait>(
        db: &C,
        gateway: &str,
        payment: &str,
    ) -> ModelResult<Option<Self>> {
        Ok(Entity::find()
            .filter(Column::Gateway.eq(gateway))
            .filter(Column::Payment.eq(payment))
            .one(db)
            .await?)
    }

    /// Every waiting payment, oldest first, then the newest decided ones.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn listed<C: ConnectionTrait>(db: &C) -> ModelResult<Vec<Self>> {
        let mut rows = Entity::find()
            .filter(Column::Status.eq(WAITING))
            .order_by_asc(Column::Id)
            .all(db)
            .await?;
        rows.extend(
            Entity::find()
                .filter(Column::Status.ne(WAITING))
                .order_by_desc(Column::DecidedAt)
                .order_by_desc(Column::Id)
                .limit(DECIDED_SHOWN)
                .all(db)
                .await?,
        );
        Ok(rows)
    }
}
