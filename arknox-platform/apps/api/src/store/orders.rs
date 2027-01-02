//! Orders.
//!
//! An order owns one billing project with one instalment due the day it is placed,
//! so it is paid like any bill: from the balance, online through Razorpay or by a reported
//! bank transfer on that project, or by a payment staff record. Whether an order is paid is
//! read from that instalment; nothing here moves money except [`pay_from_balance`].

use std::collections::BTreeSet;

use chrono::{DateTime, Duration, FixedOffset, Utc};
use loco_rs::prelude::*;
use sea_orm::{
    ActiveValue::Set, DatabaseTransaction, FromQueryResult, QueryOrder, QuerySelect, Statement,
};

use super::{mail, pick};
use crate::{
    billing::{self, conflict, invalid, notices, Actor},
    models::{
        _entities::{store_order_items, store_orders, store_products},
        audit_logs, billing_profiles, billing_settings, instalments, organizations,
        payment_allocations, projects, users,
    },
    money::gross,
    staff_access::not_found,
};

pub use store_orders::Model as Order;

/// Most products in one order.
pub const MOST_ITEMS: usize = 20;
pub const PAY_NOW: &str = "balance";
pub const PAY_LATER: &str = "later";

/// How an order stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    AwaitingPayment,
    Paid,
    Cancelled,
    Refunded,
}

impl State {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::AwaitingPayment => "awaiting_payment",
            Self::Paid => "paid",
            Self::Cancelled => "cancelled",
            Self::Refunded => "refunded",
        }
    }
}

/// What the order's bill has received.
#[derive(Debug, Default, Clone, Copy)]
pub struct Paid {
    /// Before tax.
    pub amount: i64,
    /// With tax.
    pub cost: i64,
    /// When the last money came in, once all of it is paid.
    pub at: Option<DateTime<FixedOffset>>,
    /// Money came in and all of it was taken back since.
    pub returned: bool,
}

/// What the order's bill has received, and when it was paid in full.
///
/// # Errors
///
/// On a database error.
pub async fn paid<C: ConnectionTrait>(db: &C, order: &Order) -> Result<Paid> {
    let rows = payment_allocations::Entity::find()
        .filter(payment_allocations::Column::ProjectId.eq(order.project_id))
        .all(db)
        .await?;
    Ok(Paid::of(order, &rows))
}

impl Paid {
    /// From everything paid on the order's project, which holds nothing but the order. It is
    /// paid in full once that is what the order costs, however its bill was cut.
    #[must_use]
    pub fn of<'a>(
        order: &Order,
        rows: impl IntoIterator<Item = &'a payment_allocations::Model> + Clone,
    ) -> Self {
        let covered = payment_allocations::Model::sum(rows.clone());
        let last = rows
            .into_iter()
            .filter(|row| row.amount > 0)
            .map(|row| row.created_at)
            .max();
        Self {
            amount: covered.amount,
            cost: covered.cost(),
            at: last.filter(|_| covered.amount >= order.subtotal),
            returned: last.is_some() && covered.amount == 0,
        }
    }
}

/// How the order stands, from its status and its bill.
#[must_use]
pub fn state(order: &Order, paid: &Paid) -> State {
    match order.status.as_str() {
        "cancelled" => State::Cancelled,
        "refunded" => State::Refunded,
        _ if paid.at.is_some() => State::Paid,
        _ => State::AwaitingPayment,
    }
}

/// Until when an item's files can be downloaded: its days counted from payment.
#[must_use]
pub fn downloads_until(
    paid_at: DateTime<FixedOffset>,
    item: &store_order_items::Model,
) -> DateTime<FixedOffset> {
    paid_at + Duration::days(i64::from(item.download_days))
}

/// An order of an organization by its public id.
///
/// # Errors
///
/// `not_found`, also for another organization's order.
pub async fn of_organization<C: ConnectionTrait>(
    db: &C,
    organization_id: i64,
    pid: Uuid,
) -> Result<Order> {
    store_orders::Entity::find()
        .filter(store_orders::Column::Pid.eq(pid))
        .filter(store_orders::Column::OrganizationId.eq(organization_id))
        .one(db)
        .await?
        .ok_or_else(not_found)
}

/// An order by its public id, its row locked after its organization's billing profile.
///
/// # Errors
///
/// `not_found`.
pub async fn locked(txn: &DatabaseTransaction, pid: Uuid) -> Result<Order> {
    let order = store_orders::Entity::find()
        .filter(store_orders::Column::Pid.eq(pid))
        .one(txn)
        .await?
        .ok_or_else(not_found)?;
    billing_profiles::Model::lock(txn, order.organization_id).await?;
    store_orders::Entity::find_by_id(order.id)
        .lock_exclusive()
        .one(txn)
        .await?
        .ok_or_else(not_found)
}

pub struct NewOrder<'a> {
    pub organization: &'a organizations::Model,
    pub user: &'a users::Model,
    pub ip: Option<&'a str>,
    pub products: Vec<Uuid>,
    pub pay: &'a str,
    /// What the client was shown, with tax and in which currency; checked when given.
    pub expected_total: Option<i64>,
    pub expected_currency: Option<&'a str>,
}

#[derive(FromQueryResult)]
struct Number {
    number: i64,
}

/// The products the organization already has in an order that is open (paid or not).
async fn held(
    txn: &DatabaseTransaction,
    organization_id: i64,
    products: &[i64],
) -> Result<Vec<(i64, Order)>> {
    let orders = store_orders::Entity::find()
        .filter(store_orders::Column::OrganizationId.eq(organization_id))
        .filter(store_orders::Column::Status.eq("open"))
        .all(txn)
        .await?;
    let items = store_order_items::Entity::find()
        .filter(store_order_items::Column::OrderId.eq_any(orders.iter().map(|order| order.id)))
        .filter(store_order_items::Column::ProductId.eq_any(products.iter().copied()))
        .all(txn)
        .await?;
    Ok(items
        .into_iter()
        .filter_map(|item| {
            orders
                .iter()
                .find(|order| order.id == item.order_id)
                .map(|order| (item.product_id, order.clone()))
        })
        .collect())
}

/// The products of a new order, their one currency and what they cost before tax.
async fn buyable(
    txn: &DatabaseTransaction,
    organization_id: i64,
    new: &NewOrder<'_>,
) -> Result<(Vec<store_products::Model>, String, i64)> {
    let wanted: BTreeSet<Uuid> = new.products.iter().copied().collect();
    if wanted.is_empty()
        || wanted.len() != new.products.len()
        || wanted.len() > MOST_ITEMS
        || ![PAY_NOW, PAY_LATER].contains(&new.pay)
    {
        return Err(invalid("invalid_request"));
    }
    let products = store_products::Entity::find()
        .filter(store_products::Column::Pid.eq_any(wanted.iter().copied()))
        .filter(store_products::Column::Status.eq("active"))
        .order_by_asc(store_products::Column::Id)
        .all(txn)
        .await?;
    if products.len() != wanted.len() {
        return Err(not_found());
    }
    let currency = products[0].currency.clone();
    if products.iter().any(|product| product.currency != currency) {
        return Err(invalid("mixed_currency"));
    }
    let ids: Vec<i64> = products.iter().map(|product| product.id).collect();
    if let Some((_, order)) = held(txn, organization_id, &ids).await?.into_iter().next() {
        let paid = paid(txn, &order).await?;
        return Err(conflict(if paid.at.is_some() {
            "already_owned"
        } else {
            "order_open"
        }));
    }
    let subtotal = products
        .iter()
        .try_fold(0_i64, |sum, product| sum.checked_add(product.price))
        .filter(|sum| crate::money::is_amount(*sum))
        .ok_or_else(|| invalid("invalid_amount"))?;
    Ok((products, currency, subtotal))
}

/// The project and instalment an order is paid through, due today.
async fn open_bill(
    txn: &DatabaseTransaction,
    new: &NewOrder<'_>,
    number: &str,
    currency: &str,
    subtotal: i64,
    tax_rate_bp: i32,
    products: &[store_products::Model],
) -> Result<(projects::Model, instalments::Model)> {
    let organization = new.organization;
    let today = billing_settings::Model::today(txn).await?;
    let titles: Vec<&str> = products
        .iter()
        .map(|product| product.title_en.as_str())
        .collect();
    let project = projects::ActiveModel {
        organization_id: Set(organization.id),
        name: Set(format!("Store order {number}")),
        description: Set(titles.join(", ").chars().take(2000).collect()),
        currency: Set(currency.to_owned()),
        initial_amount: Set(subtotal),
        tax_rate_bp: Set(tax_rate_bp),
        status: Set("ongoing".to_owned()),
        request_key: Set(Uuid::new_v4()),
        // Without the name: it is read from the account, and goes with it.
        by_pid: Set(new.user.pid),
        by_name: Set(String::new()),
        ..Default::default()
    }
    .insert(txn)
    .await?;
    let instalment = instalments::ActiveModel {
        project_id: Set(project.id),
        title: Set(number.to_owned()),
        amount: Set(subtotal),
        due_on: Set(Some(today)),
        ..Default::default()
    }
    .insert(txn)
    .await?;
    Ok((project, instalment))
}

/// Whether `order` is what this request asks for: the same client, products and way to pay.
async fn same_as(txn: &DatabaseTransaction, order: &Order, new: &NewOrder<'_>) -> Result<bool> {
    if order.organization_id != new.organization.id
        || order.pay.as_deref().is_some_and(|pay| pay != new.pay)
    {
        return Ok(false);
    }
    let items = store_order_items::Entity::find()
        .filter(store_order_items::Column::OrderId.eq(order.id))
        .all(txn)
        .await?;
    let ordered: BTreeSet<Uuid> = store_products::Entity::find()
        .filter(store_products::Column::Id.eq_any(items.iter().map(|item| item.product_id)))
        .all(txn)
        .await?
        .into_iter()
        .map(|product| product.pid)
        .collect();
    let wanted: BTreeSet<Uuid> = new.products.iter().copied().collect();
    Ok(wanted.len() == new.products.len() && wanted == ordered)
}

/// Places an order for products on sale and answers its public id. Paying now takes the
/// whole order with tax from the balance, or places nothing.
///
/// # Errors
///
/// `invalid_request` (no products, too many, repeated, or an unknown way to pay),
/// `not_found` (a product is not on sale), `mixed_currency`, `already_owned`, `order_open`,
/// `price_changed` (the total or currency is not what the client was shown),
/// `insufficient_balance`, `organization_suspended` or `idempotency_mismatch` (the key placed
/// another order).
pub async fn place(txn: &DatabaseTransaction, new: NewOrder<'_>, key: Uuid) -> Result<Uuid> {
    let organization = new.organization;
    billing_profiles::Model::lock(txn, organization.id).await?;
    if let Some(found) = store_orders::Entity::find()
        .filter(store_orders::Column::RequestKey.eq(key))
        .one(txn)
        .await?
    {
        return if same_as(txn, &found, &new).await? {
            Ok(found.pid)
        } else {
            Err(conflict("idempotency_mismatch"))
        };
    }
    if organization.suspended_at.is_some() {
        return Err(conflict("organization_suspended"));
    }
    let (products, currency, subtotal) = buyable(txn, organization.id, &new).await?;
    let tax_rate_bp = billing_settings::Model::get(txn).await?.tax_rate_bp;
    if new
        .expected_total
        .is_some_and(|total| total != gross(subtotal, tax_rate_bp))
        || new.expected_currency.is_some_and(|code| code != currency)
    {
        return Err(conflict("price_changed"));
    }
    let number = Number::find_by_statement(Statement::from_string(
        txn.get_database_backend(),
        "SELECT nextval('store_order_number') AS number",
    ))
    .one(txn)
    .await?
    .ok_or(ModelError::EntityNotFound)?
    .number;
    let number = format!("SO-{number:05}");
    let (project, instalment) = open_bill(
        txn,
        &new,
        &number,
        &currency,
        subtotal,
        tax_rate_bp,
        &products,
    )
    .await?;
    let order = store_orders::ActiveModel {
        number: Set(number.clone()),
        organization_id: Set(organization.id),
        project_id: Set(project.id),
        instalment_id: Set(instalment.id),
        currency: Set(currency.clone()),
        subtotal: Set(subtotal),
        status: Set("open".to_owned()),
        request_key: Set(key),
        pay: Set(Some(new.pay.to_owned())),
        by_user_pid: Set(new.user.pid),
        by_name: Set(String::new()),
        ..Default::default()
    }
    .insert(txn)
    .await?;
    for product in &products {
        store_order_items::ActiveModel {
            order_id: Set(order.id),
            product_id: Set(product.id),
            title: Set(pick("en", &product.title_en, None, None).to_owned()),
            title_hi: Set(product.title_hi.clone().filter(|title| !title.is_empty())),
            title_ar: Set(product.title_ar.clone().filter(|title| !title.is_empty())),
            price: Set(product.price),
            download_limit: Set(product.download_limit),
            download_days: Set(product.download_days),
            ..Default::default()
        }
        .insert(txn)
        .await?;
    }
    if new.pay == PAY_NOW {
        billing::pay_from_balance(txn, &project, &instalment).await?;
    }
    audit_logs::Model::record_change(
        txn,
        organization.id,
        new.user.id,
        "store.order_placed",
        number,
        Some((gross(subtotal, tax_rate_bp), &currency)),
        new.ip,
    )
    .await?;
    for user in notices::recipients(txn, organization.id).await? {
        notices::remember(
            crate::jobs::enqueue(txn, crate::jobs::NewJob::store_order(order.pid, user)).await?,
        );
    }
    // Auto-pay, when it is on, pays a bill due today from the balance.
    billing::settle(txn, organization.id).await?;
    Ok(order.pid)
}

/// Pays an order that waits for payment, in full from the balance.
///
/// # Errors
///
/// `order_closed` for a cancelled or refunded order or one whose bill was taken off,
/// `already_paid`, `transfer_pending` or `insufficient_balance`.
pub async fn pay_from_balance(txn: &DatabaseTransaction, order: &Order) -> Result<()> {
    if order.status != "open" {
        return Err(conflict("order_closed"));
    }
    let project = projects::Entity::find_by_id(order.project_id)
        .one(txn)
        .await?
        .ok_or(ModelError::EntityNotFound)?;
    let instalment = instalments::Entity::find_by_id(order.instalment_id)
        .one(txn)
        .await?
        .filter(|instalment| instalment.removed_at.is_none())
        .ok_or_else(|| conflict("order_closed"))?;
    billing::pay_from_balance(txn, &project, &instalment).await
}

/// The client takes back an order nothing was paid for: its bill comes off the project and the
/// order closes. Safe to repeat.
///
/// # Errors
///
/// `order_closed` for a refunded order, `already_paid` when any money came in.
pub async fn cancel_unpaid(txn: &DatabaseTransaction, order: Order) -> Result<()> {
    if order.status == "cancelled" {
        return Ok(());
    }
    if order.status != "open" {
        return Err(conflict("order_closed"));
    }
    if paid(txn, &order).await?.amount > 0 {
        return Err(conflict("already_paid"));
    }
    billing::projects::close_store_bill(txn, billing::Actor::default(), order.project_id).await?;
    let mut row = order.into_active_model();
    row.status = Set("cancelled".to_owned());
    row.status_note = Set(Some("Cancelled by the client".to_owned()));
    row.updated_at = Set(Utc::now().into());
    row.update(txn).await?;
    Ok(())
}

/// Days an order may wait unpaid before it is closed.
pub const UNPAID_DAYS: i64 = 30;

/// The daily job `store.expire`: closes orders nothing was paid for within [`UNPAID_DAYS`], so
/// the client's list and the database do not keep what was abandoned.
///
/// # Errors
///
/// On a database error reading the orders; one that cannot be closed is left for the next run.
pub async fn expire(ctx: &AppContext) -> Result<()> {
    let before = Utc::now() - Duration::days(UNPAID_DAYS);
    let stale = store_orders::Entity::find()
        .filter(store_orders::Column::Status.eq("open"))
        .filter(store_orders::Column::CreatedAt.lt(before))
        .order_by_asc(store_orders::Column::Id)
        .limit(200)
        .all(&ctx.db)
        .await?;
    for order in stale {
        let pid = order.pid;
        let closed = async {
            let txn = ctx.db.begin().await?;
            let order = locked(&txn, pid).await?;
            cancel_unpaid(&txn, order).await?;
            txn.commit().await?;
            Ok::<_, Error>(())
        };
        if let Err(err) = closed.await {
            tracing::warn!(order = %pid, error = %err, "an unpaid order was not closed");
        }
    }
    Ok(())
}

/// Staff change an order's status.
///
/// Cancelling is for an order nothing was paid for, and takes its bill off the project.
/// Refunded is for an order that was paid; it is a record only (money is returned through
/// billing, by a reversal before or after, or a balance refund) and stops downloads. Once its
/// payments are reversed nothing is owed on it any more. A refunded order that is still paid
/// can be opened again. Cancelled is final.
///
/// # Errors
///
/// `invalid_request`, `already_paid` (cancel a paid order), `not_paid` (refund one that never
/// was), `order_closed` (change a cancelled one, or open one whose money was returned).
pub async fn set_status(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    order: Order,
    status: &str,
    note: &str,
) -> Result<()> {
    let note = note.trim();
    if !["open", "cancelled", "refunded"].contains(&status)
        || !(3..=500).contains(&note.chars().count())
    {
        return Err(invalid("invalid_request"));
    }
    if order.status == status {
        return Ok(());
    }
    if order.status == "cancelled" {
        return Err(conflict("order_closed"));
    }
    let paid = paid(txn, &order).await?;
    match status {
        "cancelled" if paid.amount > 0 => return Err(conflict("already_paid")),
        "refunded" if paid.at.is_none() && !paid.returned => {
            return Err(conflict("not_paid"));
        }
        // Its bill is gone, so nobody could pay it again.
        "open" if paid.at.is_none() => return Err(conflict("order_closed")),
        _ => {}
    }
    if status == "cancelled" || (status == "refunded" && paid.returned) {
        billing::projects::close_store_bill(txn, actor, order.project_id).await?;
    }
    let was = order.status.clone();
    let number = order.number.clone();
    let order_pid = order.pid;
    let organization_id = order.organization_id;
    let mut row = order.into_active_model();
    row.status = Set(status.to_owned());
    row.status_note = Set(Some(note.to_owned()));
    row.updated_at = Set(Utc::now().into());
    row.update(txn).await?;
    let mut event = actor.event("store_order_status_changed", Some(organization_id));
    event.target = Some(format!("{number} {was}>{status}"));
    event.reason = Some(note.to_owned());
    audit_logs::Model::record_staff(txn, event).await?;
    if status == "cancelled" {
        mail::notify_cancelled(txn, organization_id, order_pid).await?;
    }
    Ok(())
}

pub use mail::deliver;
