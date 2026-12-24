use loco_rs::prelude::*;
use sea_orm::{sea_query::Expr, FromQueryResult, QueryOrder, QuerySelect, Statement};

pub use super::_entities::gateway_reversals::{ActiveModel, Column, Entity, Model};

impl ActiveModelBehavior for ActiveModel {}

pub const REFUND: &str = "refund";
pub const DISPUTE: &str = "dispute";

/// A dispute the bank has not decided.
pub const OPEN: &str = "open";
/// A dispute decided for us: no money goes back.
pub const WON: &str = "won";
/// A refund or a lost dispute staff have not decided.
pub const WAITING: &str = "waiting";
/// A refund left out when staff added its payment to the balance.
pub const NEVER_ADDED: &str = "never_added";
/// Taken back from the balance.
pub const TAKEN: &str = "taken";
/// Ended by staff with a reason, the balance unchanged.
pub const CLOSED: &str = "closed";

/// Whether the payment's money was added to the balance, in the currency that went back.
/// Without that there is nothing to take back, and staff are shown nothing.
pub const WAS_ADDED: &str = "EXISTS (SELECT 1 FROM balance_entries e \
     WHERE e.source_key = gateway_reversals.gateway || ':' || gateway_reversals.payment \
       AND e.currency = gateway_reversals.currency)";

/// How many decided ones the staff list shows after the others.
const DECIDED_SHOWN: u64 = 50;

#[derive(FromQueryResult)]
struct Taken {
    amount: i64,
}

impl Model {
    /// # Errors
    ///
    /// On a database error.
    pub async fn find_by_reference<C: ConnectionTrait>(
        db: &C,
        gateway: &str,
        reference: &str,
    ) -> ModelResult<Option<Self>> {
        Ok(Entity::find()
            .filter(Column::Gateway.eq(gateway))
            .filter(Column::Reference.eq(reference))
            .one(db)
            .await?)
    }

    /// Marks the refunds reported so far of a payment staff add to the balance without them.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn never_added<C: ConnectionTrait>(
        db: &C,
        gateway: &str,
        payment: &str,
    ) -> ModelResult<()> {
        Entity::update_many()
            .col_expr(Column::Status, Expr::value(NEVER_ADDED))
            .filter(Column::Gateway.eq(gateway))
            .filter(Column::Payment.eq(payment))
            .filter(Column::Kind.eq(REFUND))
            .filter(Column::Status.eq(WAITING))
            .exec(db)
            .await?;
        Ok(())
    }

    /// Those of credited payments: undecided ones oldest first, then the newest decided.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn listed<C: ConnectionTrait>(db: &C) -> ModelResult<Vec<Self>> {
        let mut rows = Entity::find()
            .filter(Column::Status.is_in([OPEN, WAITING]))
            .filter(Expr::cust(WAS_ADDED))
            .order_by_asc(Column::Id)
            .all(db)
            .await?;
        rows.extend(
            Entity::find()
                .filter(Column::Status.is_in([TAKEN, CLOSED]))
                .order_by_desc(Column::DecidedAt)
                .order_by_desc(Column::Id)
                .limit(DECIDED_SHOWN)
                .all(db)
                .await?,
        );
        Ok(rows)
    }

    /// What was already taken back of a payment.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn taken_of<C: ConnectionTrait>(
        db: &C,
        gateway: &str,
        payment: &str,
    ) -> ModelResult<i64> {
        let row = Taken::find_by_statement(Statement::from_sql_and_values(
            db.get_database_backend(),
            "SELECT COALESCE(-sum(e.amount), 0)::bigint AS amount \
             FROM gateway_reversals r JOIN balance_entries e ON e.id = r.balance_entry_id \
             WHERE r.gateway = $1 AND r.payment = $2",
            [gateway.into(), payment.into()],
        ))
        .one(db)
        .await?;
        Ok(row.map_or(0, |row| row.amount))
    }
}
