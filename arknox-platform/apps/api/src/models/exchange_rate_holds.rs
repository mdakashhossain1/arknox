use chrono::{DateTime, Utc};
use loco_rs::prelude::*;
use sea_orm::{ActiveValue::Set, DatabaseTransaction, Order, QueryOrder, QuerySelect};
use uuid::Uuid;

pub use super::_entities::exchange_rate_holds::{ActiveModel, Column, Entity, Model};

impl ActiveModelBehavior for ActiveModel {}

pub const PENDING: &str = "pending";
pub const CONFIRMED: &str = "confirmed";
pub const REJECTED: &str = "rejected";
/// A newer published rate that also moved too far took this one's place.
pub const SUPERSEDED: &str = "superseded";

/// How many decided holds the staff list shows after the pending ones.
const DECIDED_SHOWN: u64 = 50;

/// A rate that waits for staff before any converted bill may use its currency.
pub struct NewHold<'a> {
    pub currency: &'a str,
    pub per_usd_micros: i64,
    /// The rate it was measured against; `None` for a currency's first rate.
    pub previous_micros: Option<i64>,
    pub source: &'a str,
    pub rated_at: DateTime<Utc>,
}

impl Model {
    /// # Errors
    ///
    /// On a database error.
    pub async fn pending<C: ConnectionTrait>(db: &C, currency: &str) -> ModelResult<Option<Self>> {
        Ok(Entity::find()
            .filter(Column::Currency.eq(currency))
            .filter(Column::Status.eq(PENDING))
            .one(db)
            .await?)
    }

    /// # Errors
    ///
    /// On a database error, or a value the table refuses (such as a second pending
    /// hold for one currency).
    pub async fn create<C: ConnectionTrait>(db: &C, hold: NewHold<'_>) -> ModelResult<Self> {
        Ok(ActiveModel {
            pid: Set(Uuid::new_v4()),
            currency: Set(hold.currency.to_owned()),
            per_usd_micros: Set(hold.per_usd_micros),
            previous_micros: Set(hold.previous_micros),
            source: Set(hold.source.to_owned()),
            rated_at: Set(hold.rated_at.into()),
            status: Set(PENDING.to_owned()),
            ..Default::default()
        }
        .insert(db)
        .await?)
    }

    /// The hold, locked until the transaction ends.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn lock_by_pid(txn: &DatabaseTransaction, pid: Uuid) -> ModelResult<Option<Self>> {
        Ok(Entity::find()
            .filter(Column::Pid.eq(pid))
            .lock_exclusive()
            .one(txn)
            .await?)
    }

    /// Pending holds first, then the most recently decided ones; newest first in each.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn listed<C: ConnectionTrait>(db: &C) -> ModelResult<Vec<Self>> {
        let mut holds = Entity::find()
            .filter(Column::Status.eq(PENDING))
            .order_by(Column::CreatedAt, Order::Desc)
            .order_by(Column::Id, Order::Desc)
            .all(db)
            .await?;
        holds.extend(
            Entity::find()
                .filter(Column::Status.ne(PENDING))
                .order_by(Column::DecidedAt, Order::Desc)
                .order_by(Column::Id, Order::Desc)
                .limit(DECIDED_SHOWN)
                .all(db)
                .await?,
        );
        Ok(holds)
    }

    /// Closes a pending hold. `staff_id` is set for a confirmation or a rejection.
    ///
    /// # Errors
    ///
    /// On a database error, or when the table refuses the change.
    pub async fn decide<C: ConnectionTrait>(
        self,
        db: &C,
        status: &str,
        staff_id: Option<i64>,
        reason: Option<String>,
    ) -> ModelResult<Self> {
        let mut row = self.into_active_model();
        row.status = Set(status.to_owned());
        row.decided_by = Set(staff_id);
        row.decided_at = Set(Some(Utc::now().into()));
        row.reason = Set(reason);
        Ok(row.update(db).await?)
    }
}
