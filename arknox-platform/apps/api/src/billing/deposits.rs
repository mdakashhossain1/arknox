//! Money a client adds to their balance through a payment gateway.
//!
//! Opening an order changes no money. The gateway's signed webhook credits the balance,
//! once per gateway payment, as a ledger `deposit`; auto-pay then pays what is due.

use std::collections::HashSet;

use chrono::Utc;
use loco_rs::prelude::*;
use sea_orm::{ActiveValue::Set, DatabaseTransaction, TransactionTrait};
use uuid::Uuid;

use super::{
    conflict,
    payments::{self, FromGateway},
    post, reversals, transfers, uncredited, with_balances, Actor, Posting,
};
use crate::{
    models::{
        audit_logs, billing_profiles, gateway_orders, gateway_reversals,
        gateway_uncredited::{self, CREDITED},
        instalments, payment_allocations, project_totals, projects,
    },
    money::gross,
    razorpay::{Captured, Reversal},
};

pub const RAZORPAY: &str = "razorpay";
pub const CASHFREE: &str = "cashfree";

/// An order to open: who asks, how much, and the request's idempotency key.
#[derive(Clone, Copy)]
pub struct NewOrder<'a> {
    pub organization_id: i64,
    pub by_pid: Uuid,
    pub gateway: &'a str,
    pub amount: i64,
    pub currency: &'a str,
    pub key: Uuid,
    /// For a project: the money pays it first, and this instalment of it before the rest.
    pub project: Option<ForProject>,
}

/// The project, and optionally the instalment, an order pays first.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct ForProject {
    pub project_id: i64,
    pub instalment_id: Option<i64>,
}

impl NewOrder<'_> {
    fn same_as(&self, order: &gateway_orders::Model) -> bool {
        order.organization_id == self.organization_id
            && order.gateway == self.gateway
            && order.amount == self.amount
            && order.currency == self.currency
            && order.project_id == self.project.map(|project| project.project_id)
            && order.instalment_id == self.project.and_then(|project| project.instalment_id)
    }
}

/// The order already opened for this request's key, if any. Checked before the gateway
/// is called, so a repeated request opens nothing new.
///
/// # Errors
///
/// `idempotency_mismatch` when the key was used for another order.
pub async fn repeated<C: ConnectionTrait>(
    db: &C,
    new: &NewOrder<'_>,
) -> Result<Option<gateway_orders::Model>> {
    match gateway_orders::Model::find_by_request_key(db, new.organization_id, new.key).await? {
        Some(order) if new.same_as(&order) => Ok(Some(order)),
        Some(_) => Err(conflict("idempotency_mismatch")),
        None => Ok(None),
    }
}

/// Orders one organization may leave unpaid in a day. A new idempotency key opens a new order
/// at the gateway and a row here, so without a cap one script could fill both.
pub const OPEN_ORDERS_PER_DAY: u64 = 10;

/// Refuses a new order while the organization has [`OPEN_ORDERS_PER_DAY`] unpaid ones from the
/// last day. Checked before the gateway is called.
///
/// # Errors
///
/// `too_many_open_orders`, or on a database error.
pub async fn check_room<C: ConnectionTrait>(db: &C, organization_id: i64) -> Result<()> {
    let day = chrono::Utc::now() - chrono::Duration::hours(24);
    if gateway_orders::Model::open_since(db, organization_id, day).await? >= OPEN_ORDERS_PER_DAY {
        return Err(conflict("too_many_open_orders"));
    }
    Ok(())
}

/// Keeps an order the gateway opened as `gateway_order`, with the checkout `session` the
/// gateway gave for it, if it gives one. When the same request was kept meanwhile, that one
/// is answered and this gateway order is left unused (an unpaid order expires at the gateway).
///
/// # Errors
///
/// `idempotency_mismatch`, or on a database error.
pub async fn keep_order(
    txn: &DatabaseTransaction,
    new: &NewOrder<'_>,
    pid: Uuid,
    gateway_order: &str,
    session: Option<&str>,
) -> Result<gateway_orders::Model> {
    billing_profiles::Model::lock(txn, new.organization_id).await?;
    if let Some(order) = repeated(txn, new).await? {
        return Ok(order);
    }
    Ok(gateway_orders::ActiveModel {
        pid: Set(pid),
        organization_id: Set(new.organization_id),
        gateway: Set(new.gateway.to_owned()),
        gateway_order: Set(gateway_order.to_owned()),
        gateway_session: Set(session.map(str::to_owned)),
        currency: Set(new.currency.to_owned()),
        amount: Set(new.amount),
        request_key: Set(new.key),
        by_pid: Set(new.by_pid),
        project_id: Set(new.project.map(|project| project.project_id)),
        instalment_id: Set(new.project.and_then(|project| project.instalment_id)),
        ..Default::default()
    }
    .insert(txn)
    .await?)
}

/// What a captured payment came to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Credit {
    /// The balance was credited.
    Credited,
    /// This payment was credited before, here or by staff; nothing changed.
    Repeated,
    /// No order of ours has this id; nothing changed.
    UnknownOrder,
    /// The amount or currency differs from the order; nothing was credited.
    Mismatch,
    /// The order was already paid by another payment; nothing was credited.
    SecondPayment,
}

/// Credits a captured gateway payment to the balance of the order's organization, once.
///
/// Safe to repeat and to run twice at once: the organization's money lock and the order
/// row lock let one through, and the ledger's unique `source_key` backs that up. Auto-pay
/// is not run here: the caller commits the credit first and then calls `settle` on its
/// own, so a failing bill can never undo money the client has paid.
///
/// An order opened for a project pays that project from the deposit in the same
/// transaction: its chosen instalment first, then the oldest unpaid ones, due or not. What
/// is left stays in the balance. That part runs in a savepoint: when it fails the deposit
/// still stands, the whole amount stays in the balance and a `gateway_project_unpaid`
/// row tells staff.
///
/// A payment that cannot be credited (`Mismatch`, `SecondPayment`) is kept once in
/// `gateway_uncredited` and the audit log, so staff can refund or credit it.
///
/// # Errors
///
/// On a database error.
pub async fn credit(
    txn: &DatabaseTransaction,
    gateway: &str,
    payment: &Captured,
) -> Result<Credit> {
    let Some(order) =
        gateway_orders::Model::find_by_gateway_order(txn, gateway, &payment.order, false).await?
    else {
        return Ok(Credit::UnknownOrder);
    };
    // Money lock first, then the order, as every money command does.
    billing_profiles::Model::lock(txn, order.organization_id).await?;
    let order = gateway_orders::Model::find_by_gateway_order(txn, gateway, &payment.order, true)
        .await?
        .ok_or(ModelError::EntityNotFound)?;
    if order.paid_at.is_some() {
        if order.gateway_payment.as_deref() == Some(payment.payment.as_str()) {
            return Ok(Credit::Repeated);
        }
        let credited = uncredited::record(txn, &order, payment, uncredited::ORDER_PAID).await?;
        return Ok(if credited {
            Credit::Repeated
        } else {
            Credit::SecondPayment
        });
    }
    if order.amount != payment.amount || order.currency != payment.currency {
        let credited = uncredited::record(txn, &order, payment, uncredited::AMOUNT_DIFFERS).await?;
        return Ok(if credited {
            Credit::Repeated
        } else {
            Credit::Mismatch
        });
    }
    let entry = post(
        txn,
        Posting {
            organization_id: order.organization_id,
            currency: &order.currency,
            kind: "deposit",
            amount: order.amount,
            payment: None,
            subject: None,
            reason: None,
            actor: None,
            request_key: None,
            source_key: Some(format!("{gateway}:{}", payment.payment)),
        },
    )
    .await?;
    let mut row = order.clone().into_active_model();
    row.paid_at = Set(Some(Utc::now().into()));
    row.gateway_payment = Set(Some(payment.payment.clone()));
    row.balance_entry_id = Set(Some(entry.id));
    row.update(txn).await?;

    let mut event = Actor::default().event("balance_deposited", Some(order.organization_id));
    event.amount = Some(order.amount);
    event.currency = Some(order.currency.clone());
    event.target = Some(format!("{gateway} {}", payment.payment));
    with_balances(&mut event, &entry);
    audit_logs::Model::record_staff(txn, event).await?;
    if let Some(project_id) = order.project_id {
        pay_project(txn, gateway, &order, project_id, &payment.payment).await?;
    }
    Ok(Credit::Credited)
}

/// Pays the order's project from the deposit just credited, in a savepoint of `txn`.
///
/// A failure rolls back only the savepoint; the deposit is kept and the failure is audited.
async fn pay_project(
    txn: &DatabaseTransaction,
    gateway: &str,
    order: &gateway_orders::Model,
    project_id: i64,
    payment: &str,
) -> Result<()> {
    let project = projects::Entity::find_by_id(project_id)
        .one(txn)
        .await?
        .ok_or(ModelError::EntityNotFound)?;
    // Checked when the order was opened; a project that no longer matches keeps the
    // money in the balance rather than refusing the credit.
    if project.organization_id != order.organization_id || project.currency != order.currency {
        return Ok(());
    }
    let savepoint = txn.begin().await?;
    let paid = payments::from_gateway(
        &savepoint,
        &project,
        order.instalment_id,
        FromGateway {
            gateway,
            payment,
            amount: order.amount,
        },
    )
    .await;
    match paid {
        Ok(_) => savepoint.commit().await?,
        Err(err) => {
            savepoint.rollback().await?;
            tracing::error!(
                order = %order.pid,
                project = %project.pid,
                error = %err,
                "a gateway deposit could not pay its project; the money stays in the balance"
            );
            let mut event =
                Actor::default().event("gateway_project_unpaid", Some(order.organization_id));
            event.amount = Some(order.amount);
            event.currency = Some(order.currency.clone());
            event.target = Some(format!(
                "{gateway} {payment} for order {} and project {}; kept in the balance",
                order.pid, project.pid
            ));
            audit_logs::Model::record_staff(txn, event).await?;
        }
    }
    Ok(())
}

/// What a client may still pay online on a project, tax included.
///
/// That is the open part of every live instalment, due or not, and the part not scheduled
/// yet, which stays in the balance as an advance. An instalment a waiting bank transfer would
/// pay, wholly or partly, is left out until staff decide, and so is what the transfer claims
/// of the part not scheduled yet. Never below the tax on the open total worked out at once, as
/// the panel does, so a rounding unit does not refuse a payment of everything.
///
/// # Errors
///
/// `transfer_pending` when only what a waiting transfer would pay is open, `already_paid` when
/// nothing is, or on a database error.
pub async fn payable<C: ConnectionTrait>(db: &C, project: &projects::Model) -> Result<i64> {
    let rate = project.tax_rate_bp;
    let mut reserved = HashSet::new();
    let mut advance = 0_i64;
    for part in transfers::waiting_parts(db, project).await? {
        match part.instalment {
            Some(instalment) => {
                reserved.insert(instalment.id);
            }
            None => advance = advance.saturating_add(part.covered.amount),
        }
    }
    let (mut costs, mut open_total) = (0_i64, 0_i64);
    for instalment in instalments::Model::live_of(db, vec![project.id]).await? {
        if reserved.contains(&instalment.id) {
            continue;
        }
        let covered = payment_allocations::Model::covered(db, instalment.id).await?;
        let open = instalment.amount - covered.amount;
        if open > 0 {
            costs = costs.saturating_add(covered.next(open, rate).cost());
            open_total = open_total.saturating_add(open);
        }
    }
    let totals = project_totals::Entity::find_by_id(project.id)
        .one(db)
        .await?
        .ok_or(ModelError::EntityNotFound)?;
    let unscheduled = (totals.total - totals.scheduled - advance).max(0);
    costs = costs.saturating_add(gross(unscheduled, rate));
    open_total = open_total.saturating_add(unscheduled);
    if open_total <= 0 {
        let waiting = advance > 0 || !reserved.is_empty();
        return Err(conflict(if waiting {
            "transfer_pending"
        } else {
            "already_paid"
        }));
    }
    Ok(costs.max(gross(open_total, rate)))
}

/// Records a refund or dispute the gateway reports for one of our payments, once each.
///
/// Nothing is debited: staff decide what to do with the balance (`reversals`). Answers whether the
/// payment was ours.
///
/// # Errors
///
/// On a database error.
pub async fn flag_reversal(
    txn: &DatabaseTransaction,
    gateway: &str,
    reversal: &Reversal,
) -> Result<bool> {
    // The event can arrive before the credit, or for a payment that is never credited, so the
    // order it names is looked for first and the credited payment only without one. The row
    // lock makes a second delivery of the event, or the credit, wait here.
    let named = match &reversal.order {
        Some(order) => {
            gateway_orders::Model::find_by_gateway_order(txn, gateway, order, true).await?
        }
        None => None,
    };
    let order = if let Some(order) = named {
        order
    } else {
        let credited = gateway_orders::Entity::find()
            .filter(gateway_orders::Column::Gateway.eq(gateway))
            .filter(gateway_orders::Column::GatewayPayment.eq(reversal.payment.as_str()))
            .lock_exclusive()
            .one(txn)
            .await?;
        let found = match credited {
            Some(order) => Some(order),
            // No order names a payment that was not credited; its own row does.
            None => {
                match gateway_uncredited::Model::find_by_payment(txn, gateway, &reversal.payment)
                    .await?
                {
                    Some(row) => {
                        gateway_orders::Entity::find_by_id(row.gateway_order_id)
                            .lock_exclusive()
                            .one(txn)
                            .await?
                    }
                    None => None,
                }
            }
        };
        let Some(order) = found else {
            return Ok(false);
        };
        order
    };
    let base = format!(
        "{gateway} {} {} of {} for order {}",
        reversal.event, reversal.id, reversal.payment, order.gateway_order
    );
    // Never captured: nothing was or will be credited. Captured, but its order was paid by
    // another payment or its amount differs: nothing is credited either. Otherwise the credit
    // may still come, and stays; staff decide.
    let never = format!("{base}, before it was credited");
    let refused = format!("{base}, never credited");
    let early = format!("{base}, not credited yet");
    let action = "gateway_payment_reversed";
    let known_currency = crate::money::minor_digits(&reversal.currency).is_some();
    // One row per event and id, however the payment stood the first time.
    for seen in [&base, &never, &refused, &early] {
        if audit_logs::Model::exists(txn, action, seen).await? {
            // An older version may have written the audit row alone.
            if known_currency
                && gateway_reversals::Model::find_by_reference(txn, gateway, &reversal.id)
                    .await?
                    .is_none()
            {
                reversals::record(txn, &order, reversal).await?;
            }
            return Ok(true);
        }
    }
    let uncredited =
        gateway_uncredited::Model::find_by_payment(txn, gateway, &reversal.payment).await?;
    let by_staff = uncredited
        .as_ref()
        .is_some_and(|row| row.status == CREDITED);
    let target = if by_staff || order.gateway_payment.as_deref() == Some(&reversal.payment) {
        base
    } else if reversal.never_captured {
        never
    } else if order.paid_at.is_some() || uncredited.is_some() {
        refused
    } else {
        early
    };
    let mut event = Actor::default().event(action, Some(order.organization_id));
    if known_currency {
        event.amount = Some(reversal.amount);
        event.currency = Some(reversal.currency.clone());
        reversals::record(txn, &order, reversal).await?;
    }
    event.target = Some(target);
    audit_logs::Model::record_staff(txn, event).await?;
    Ok(true)
}
