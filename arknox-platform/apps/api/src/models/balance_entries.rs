use loco_rs::prelude::*;
use sea_orm::{sea_query::Query, QueryOrder, QuerySelect, Statement};
use uuid::Uuid;

pub use super::_entities::balance_entries::{ActiveModel, Column, Entity, Model};
use super::project_payments;

impl ActiveModelBehavior for ActiveModel {}

// A reversal counts only with its payment: money that came back is in the balance again.
const STAFF_TOOK_OF: &str = r"
WITH spent AS (
    SELECT e.seq, -e.amount AS amount, e.payment_id
    FROM balance_entries e JOIN project_payments p ON p.id = e.payment_id
    WHERE e.organization_id = $1 AND e.currency = $2 AND e.seq > $3 AND e.kind = 'project'
        AND (p.source_key IS NULL OR p.source_key = $5)
)
SELECT s.id FROM balance_entries s
WHERE s.organization_id = $1 AND s.currency = $2 AND s.seq > $3
    AND s.kind IN ('refund', 'adjustment') AND s.amount < 0
    AND s.balance_after + COALESCE((
        SELECT sum(spent.amount) FROM spent
        WHERE spent.seq < s.seq AND NOT EXISTS (
            SELECT 1 FROM balance_entries r JOIN project_payments b ON b.id = r.payment_id
            WHERE b.reverses_id = spent.payment_id AND r.kind = 'reversal' AND r.seq < s.seq)
    ), 0) < $4
LIMIT 1";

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

    /// What staff took out of the balance by refunds and reductions after `deposit`: the sum
    /// and the newest of them.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn staff_took_after<C: ConnectionTrait>(
        db: &C,
        deposit: &Self,
    ) -> ModelResult<Option<(i64, Self)>> {
        let rows = Entity::find()
            .filter(Column::OrganizationId.eq(deposit.organization_id))
            .filter(Column::Currency.eq(deposit.currency.as_str()))
            .filter(Column::Kind.is_in(["refund", "adjustment"]))
            .filter(Column::Amount.lt(0))
            .filter(Column::Seq.gt(deposit.seq))
            .order_by_desc(Column::Seq)
            .all(db)
            .await?;
        let sum = rows.iter().map(|row| -row.amount).sum();
        Ok(rows.into_iter().next().map(|newest| (sum, newest)))
    }

    /// Whether a refund or reduction by staff after `deposit` took part of `needed` out of it.
    ///
    /// At that moment the money was in the balance, or in payments the balance had made with it
    /// since and that can be reversed: those without money of their own, and the one made with
    /// this very deposit. When both together held less than `needed`, staff had taken some of it.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn staff_took_of<C: ConnectionTrait>(
        db: &C,
        deposit: &Self,
        needed: i64,
    ) -> ModelResult<bool> {
        Ok(db
            .query_one_raw(Statement::from_sql_and_values(
                db.get_database_backend(),
                STAFF_TOOK_OF,
                [
                    deposit.organization_id.into(),
                    deposit.currency.as_str().into(),
                    deposit.seq.into(),
                    needed.into(),
                    deposit.source_key.as_deref().into(),
                ],
            ))
            .await?
            .is_some())
    }

    /// The entry a gateway payment or refund made, by its `source_key` (`razorpay:pay_X`).
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn find_by_source_key<C: ConnectionTrait>(
        db: &C,
        key: &str,
    ) -> ModelResult<Option<Self>> {
        Ok(Entity::find()
            .filter(Column::SourceKey.eq(key))
            .one(db)
            .await?)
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
