use loco_rs::prelude::*;
use sea_orm::{sea_query::Query, QueryOrder, QuerySelect};
use uuid::Uuid;

pub use super::_entities::balance_entries::{ActiveModel, Column, Entity, Model};
use super::project_payments;

impl ActiveModelBehavior for ActiveModel {}

impl Model {
    /// # Errors
    ///
    /// On a database error.
    pub async fn balance<C: ConnectionTrait>(
        db: &C,
        organization_id: i64,
        currency: &str,
    ) -> ModelResult<i64> {
        Ok(Entity::find()
            .filter(Column::OrganizationId.eq(organization_id))
            .filter(Column::Currency.eq(currency))
            .order_by_desc(Column::Seq)
            .limit(1)
            .one(db)
            .await?
            .map_or(0, |entry| entry.balance_after))
    }

    /// Newest first.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn history<C: ConnectionTrait>(
        db: &C,
        organization_id: i64,
    ) -> ModelResult<Vec<Self>> {
        Ok(Entity::find()
            .filter(Column::OrganizationId.eq(organization_id))
            .order_by_desc(Column::Id)
            .all(db)
            .await?)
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

    /// The one entry a payment made, if it moved the balance.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn of_payment<C: ConnectionTrait>(
        db: &C,
        payment_id: i64,
    ) -> ModelResult<Option<Self>> {
        Ok(Entity::find()
            .filter(Column::PaymentId.eq(payment_id))
            .one(db)
            .await?)
    }

    /// Whether a refund or a reduction after the entry `seq` left the balance under
    /// `amount`, so that money is no longer all here.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn taken_out_after<C: ConnectionTrait>(
        db: &C,
        organization_id: i64,
        currency: &str,
        seq: i64,
        amount: i64,
    ) -> ModelResult<bool> {
        Ok(Entity::find()
            .filter(Column::OrganizationId.eq(organization_id))
            .filter(Column::Currency.eq(currency))
            .filter(Column::Kind.is_in(["refund", "adjustment"]))
            .filter(Column::Amount.lt(0))
            .filter(Column::Seq.gt(seq))
            .filter(Column::BalanceAfter.lt(amount))
            .one(db)
            .await?
            .is_some())
    }

    /// Deductions made after the entry `seq`, newest first. A payment that brought its own
    /// money (a gateway payment or an approved bank transfer) spent none of the balance that
    /// was there before, so it is left out.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn deductions_after<C: ConnectionTrait>(
        db: &C,
        organization_id: i64,
        currency: &str,
        seq: i64,
    ) -> ModelResult<Vec<Self>> {
        Ok(Entity::find()
            .filter(Column::OrganizationId.eq(organization_id))
            .filter(Column::Currency.eq(currency))
            .filter(Column::Kind.eq("project"))
            .filter(Column::Seq.gt(seq))
            .filter(
                Column::PaymentId.in_subquery(
                    Query::select()
                        .column(project_payments::Column::Id)
                        .from(project_payments::Entity)
                        .and_where(project_payments::Column::SourceKey.is_null())
                        .to_owned(),
                ),
            )
            .order_by_desc(Column::Seq)
            .all(db)
            .await?)
    }
}
