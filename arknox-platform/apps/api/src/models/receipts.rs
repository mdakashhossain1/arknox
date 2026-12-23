use std::collections::HashMap;

use loco_rs::prelude::*;

pub use super::_entities::receipts::{ActiveModel, Column, Entity, Model};

impl ActiveModelBehavior for ActiveModel {}

impl Model {
    /// The receipt number as printed, such as `RCT-00042`.
    #[must_use]
    pub fn label(&self) -> String {
        label(self.number)
    }

    /// The receipt numbers of these payments, by payment id. A reversal has none.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn of_payments<C: ConnectionTrait>(
        db: &C,
        payment_ids: Vec<i64>,
    ) -> ModelResult<HashMap<i64, Self>> {
        Ok(Entity::find()
            .filter(Column::PaymentId.eq_any(payment_ids))
            .all(db)
            .await?
            .into_iter()
            .map(|row| (row.payment_id, row))
            .collect())
    }
}

/// A receipt number as printed.
#[must_use]
pub fn label(number: i64) -> String {
    format!("RCT-{number:05}")
}
