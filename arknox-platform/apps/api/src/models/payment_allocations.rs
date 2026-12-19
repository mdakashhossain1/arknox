use loco_rs::prelude::*;
use sea_orm::QueryOrder;

pub use super::_entities::payment_allocations::{ActiveModel, Column, Entity, Model};
use crate::money::Covered;

impl ActiveModelBehavior for ActiveModel {}

impl Model {
    /// What an instalment has received, reversals taken off.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn covered<C: ConnectionTrait>(db: &C, instalment_id: i64) -> ModelResult<Covered> {
        let rows = Entity::find()
            .filter(Column::InstalmentId.eq(instalment_id))
            .all(db)
            .await?;
        Ok(Self::sum(&rows))
    }

    pub fn sum<'a>(rows: impl IntoIterator<Item = &'a Self>) -> Covered {
        rows.into_iter().fold(Covered::default(), |sum, row| {
            sum.and(Covered {
                amount: row.amount,
                tax: row.tax,
            })
        })
    }

    /// # Errors
    ///
    /// On a database error.
    pub async fn of_payment<C: ConnectionTrait>(db: &C, payment_id: i64) -> ModelResult<Vec<Self>> {
        Ok(Entity::find()
            .filter(Column::PaymentId.eq(payment_id))
            .order_by_asc(Column::Id)
            .all(db)
            .await?)
    }
}
