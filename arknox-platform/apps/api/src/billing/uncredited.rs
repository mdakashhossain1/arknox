//! Money a gateway took that no balance shows, and how staff end it
//! (`docs/specs/payments-razorpay.md`, "Payments that were not credited").
//!
//! The webhook writes a row when an order was already paid or the amount differs. Staff
//! either add the money to the balance, once per gateway payment, or say it was refunded at
//! the gateway. Arknox never sends a refund itself.

use std::collections::HashMap;

use chrono::Utc;
use loco_rs::prelude::*;
use sea_orm::{
    prelude::DateTimeWithTimeZone, ActiveValue::Set, DatabaseTransaction, FromQueryResult,
    QuerySelect, Statement,
};

use super::{conflict, deposits::CASHFREE, invalid, post, with_balances, Actor, Posting};
use crate::{
    cashfree,
    models::{
        audit_logs, billing_profiles, gateway_orders, gateway_reversals,
        gateway_uncredited::{self, CREDITED, REFUNDED, WAITING},
    },
    razorpay::{is_id, Captured},
    staff_access::not_found,
};

pub const ORDER_PAID: &str = "order_paid";
pub const AMOUNT_DIFFERS: &str = "amount_differs";
const AUDITED: &str = "gateway_payment_uncredited";

/// Records money the gateway took that the balance does not show, once per payment. Answers
/// whether staff added it to the balance since. Call with the order locked.
///
/// # Errors
///
/// On a database error.
pub async fn record(
    txn: &DatabaseTransaction,
    order: &gateway_orders::Model,
    payment: &Captured,
    why: &str,
) -> Result<bool> {
    if let Some(row) =
        gateway_uncredited::Model::find_by_payment(txn, &order.gateway, &payment.payment).await?
    {
        return Ok(row.status == CREDITED);
    }
    let words = if why == ORDER_PAID {
        "second payment"
    } else {
        "amount differs"
    };
    let target = format!(
        "{} {} for order {}; {words}",
        order.gateway, payment.payment, order.gateway_order
    );
    if audit_logs::Model::exists(txn, AUDITED, &target).await? {
        return Ok(false);
    }
    let mut event = Actor::default().event(AUDITED, Some(order.organization_id));
    event.target = Some(target);
    // Money in a currency we do not know can be neither shown nor credited; the audit row
    // names the payment.
    if crate::money::minor_digits(&payment.currency).is_some() {
        event.amount = Some(payment.amount);
        event.currency = Some(payment.currency.clone());
        gateway_uncredited::ActiveModel {
            pid: Set(Uuid::new_v4()),
            organization_id: Set(order.organization_id),
            gateway_order_id: Set(order.id),
            gateway: Set(order.gateway.clone()),
            payment: Set(payment.payment.clone()),
            amount: Set(payment.amount),
            currency: Set(payment.currency.clone()),
            why: Set(why.to_owned()),
            status: Set(WAITING.to_owned()),
            ..Default::default()
        }
        .insert(txn)
        .await?;
    }
    audit_logs::Model::record_staff(txn, event).await?;
    Ok(false)
}

/// What the gateway reported about a payment after it was taken.
#[derive(Debug, Clone, FromQueryResult)]
pub struct TakenBack {
    payment: String,
    /// The sum of its refunds, in the payment's currency.
    pub refunded: i64,
    pub refunded_at: Option<DateTimeWithTimeZone>,
    /// The newest refund's id at the gateway.
    pub refund: Option<String>,
    /// A dispute of it is open or was lost.
    pub disputed: bool,
}

const TAKEN_BACK: &str = r"
SELECT payment,
    COALESCE(sum(amount) FILTER (WHERE kind = 'refund'), 0)::bigint AS refunded,
    max(created_at) FILTER (WHERE kind = 'refund') AS refunded_at,
    (array_agg(reference ORDER BY id DESC) FILTER (WHERE kind = 'refund'))[1] AS refund,
    bool_or(kind = 'dispute' AND status <> 'won') AS disputed
FROM gateway_reversals
WHERE gateway = $1 AND payment = ANY($2)
GROUP BY payment";

/// The refunds and disputes the gateway reported, by payment id.
///
/// # Errors
///
/// On a database error.
pub async fn taken_back<C: ConnectionTrait>(
    db: &C,
    gateway: &str,
    payments: Vec<String>,
) -> Result<HashMap<String, TakenBack>> {
    Ok(TakenBack::find_by_statement(Statement::from_sql_and_values(
        db.get_database_backend(),
        TAKEN_BACK,
        [gateway.into(), payments.into()],
    ))
    .all(db)
    .await?
    .into_iter()
    .map(|row| (row.payment.clone(), row))
    .collect())
}

/// Locks a waiting payment: the organization's money first, then the order, so a refund
/// event or another decision waits.
async fn waiting(txn: &DatabaseTransaction, pid: Uuid) -> Result<gateway_uncredited::Model> {
    let found = gateway_uncredited::Entity::find()
        .filter(gateway_uncredited::Column::Pid.eq(pid))
        .one(txn)
        .await?
        .ok_or_else(not_found)?;
    billing_profiles::Model::lock(txn, found.organization_id).await?;
    gateway_orders::Entity::find_by_id(found.gateway_order_id)
        .lock_exclusive()
        .one(txn)
        .await?;
    let row = gateway_uncredited::Entity::find_by_id(found.id)
        .lock_exclusive()
        .one(txn)
        .await?
        .ok_or_else(not_found)?;
    if row.status == WAITING {
        Ok(row)
    } else {
        Err(conflict("already_decided"))
    }
}

fn decided(
    row: gateway_uncredited::Model,
    status: &str,
    actor: Actor<'_>,
) -> gateway_uncredited::ActiveModel {
    let mut active = row.into_active_model();
    active.status = Set(status.to_owned());
    active.decided_by_pid = Set(Some(actor.pid().unwrap_or_default()));
    active.decided_by_name = Set(Some(actor.name()));
    active.decided_at = Set(Some(Utc::now().into()));
    active
}

/// Adds a waiting payment to the client's balance, less what the gateway already reported as
/// refunded. Answers the organization, for auto-pay after the commit.
///
/// It is the ledger `deposit` the webhook would have written, with the same `source_key`, so
/// a payment can never be credited twice.
///
/// # Errors
///
/// `not_found`, `already_decided`, `payment_refunded` when nothing is left of it, `payment_disputed` while the
/// gateway holds an open or lost dispute of it, or on a
/// database error.
pub async fn credit(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    pid: Uuid,
    note: Option<&str>,
) -> Result<i64> {
    let row = waiting(txn, pid).await?;
    let back = taken_back(txn, &row.gateway, vec![row.payment.clone()]).await?;
    if back.get(&row.payment).is_some_and(|back| back.disputed) {
        return Err(conflict("payment_disputed"));
    }
    let left = row.amount - back.get(&row.payment).map_or(0, |back| back.refunded);
    if left <= 0 {
        return Err(conflict("payment_refunded"));
    }
    let organization_id = row.organization_id;
    let entry = post(
        txn,
        Posting {
            organization_id,
            currency: &row.currency,
            kind: "deposit",
            amount: left,
            payment: None,
            subject: None,
            reason: note.map(str::to_owned),
            actor: actor.staff,
            request_key: None,
            source_key: Some(format!("{}:{}", row.gateway, row.payment)),
        },
    )
    .await?;
    let mut event = actor.event("gateway_payment_credited", Some(organization_id));
    event.amount = Some(left);
    event.currency = Some(row.currency.clone());
    event.target = Some(format!("{} {}", row.gateway, row.payment));
    event.reason = note.map(str::to_owned);
    with_balances(&mut event, &entry);
    audit_logs::Model::record_staff(txn, event).await?;
    // Left out above, so there is nothing of them to take back later.
    gateway_reversals::Model::never_added(txn, &row.gateway, &row.payment).await?;
    let mut active = decided(row, CREDITED, actor);
    active.balance_entry_id = Set(Some(entry.id));
    active.note = Set(note.map(str::to_owned));
    active.update(txn).await?;
    Ok(organization_id)
}

/// Records that staff refunded a waiting payment at the gateway. No balance changes.
///
/// It ends the whole payment, so it waits while the gateway reports only a part as refunded.
///
/// # Errors
///
/// `invalid_refund` for text that is not a refund id, `not_found`, `already_decided`,
/// `partly_refunded` when the gateway reported a smaller refund than the payment,
/// `reference_used` when the refund ended another payment, or on a database error.
pub async fn refunded(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    pid: Uuid,
    refund: &str,
) -> Result<()> {
    let refund = refund.trim();
    let row = waiting(txn, pid).await?;
    let valid = if row.gateway == CASHFREE {
        cashfree::is_id(refund)
    } else {
        is_id(refund, "rfnd_")
    };
    if !valid {
        return Err(invalid("invalid_refund"));
    }
    let used = gateway_uncredited::Entity::find()
        .filter(gateway_uncredited::Column::Gateway.eq(row.gateway.as_str()))
        .filter(gateway_uncredited::Column::Refund.eq(refund))
        .one(txn)
        .await?;
    if used.is_some() {
        return Err(conflict("reference_used"));
    }
    let back = taken_back(txn, &row.gateway, vec![row.payment.clone()]).await?;
    let reported = back.get(&row.payment).map_or(0, |back| back.refunded);
    if reported > 0 && reported < row.amount {
        return Err(conflict("partly_refunded"));
    }
    let mut event = actor.event("gateway_payment_refunded", Some(row.organization_id));
    event.amount = Some(row.amount);
    event.currency = Some(row.currency.clone());
    event.target = Some(format!("{} {} by {refund}", row.gateway, row.payment));
    audit_logs::Model::record_staff(txn, event).await?;
    let mut active = decided(row, REFUNDED, actor);
    active.refund = Set(Some(refund.to_owned()));
    active.update(txn).await?;
    Ok(())
}
