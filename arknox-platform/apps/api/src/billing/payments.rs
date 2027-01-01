use std::{collections::HashSet, hash::BuildHasher};

use chrono::{DateTime, FixedOffset, NaiveDate, Utc};
use loco_rs::prelude::*;
use sea_orm::{prelude::Decimal, ActiveValue::Set, DatabaseTransaction, SqlErr, Statement};
use uuid::Uuid;

use super::{
    conflict, invalid,
    notices::{self, Notice},
    post, settle, transfers, with_balances, Actor, Posting,
};
use crate::{
    models::{
        _entities::{bank_references, payment_allocations as allocation_rows},
        audit_logs::{self, StaffEvent},
        balance_entries, billing_profiles, billing_settings, instalments, payment_allocations,
        project_payments, project_totals, projects,
    },
    money::{gross, is_amount, major, minor_digits, Covered, MAX_OPERATION},
    staff_access::not_found,
};

const METHODS: [&str; 8] = [
    "razorpay",
    "cashfree",
    "bank_transfer",
    "upi",
    "card",
    "cash",
    "cheque",
    "other",
];
/// The same bank money must not be entered twice, so these carry its reference.
const BANK_METHODS: [&str; 3] = ["bank_transfer", "upi", "cheque"];
pub(crate) const REFERENCE_LIMIT: usize = 100;

#[derive(Clone, Copy)]
pub struct Charged<'a> {
    pub currency: &'a str,
    pub amount: i64,
}

/// A payment as staff entered it; `amount` is before tax, in the project's currency.
#[derive(Clone, Copy)]
pub struct PaymentEntry<'a> {
    pub amount: i64,
    pub date: NaiveDate,
    pub method: &'a str,
    pub reference: Option<&'a str>,
    /// Without one, the payment fills the oldest unpaid instalments, then the part not
    /// scheduled yet.
    pub instalment: Option<Uuid>,
    pub title: Option<&'a str>,
    pub charged: Option<Charged<'a>>,
    pub request_key: Option<Uuid>,
    /// An authenticator code was accepted, so the balance may be credited.
    pub verified: bool,
}

/// The money a payment was charged in, when that is not the project's currency.
pub(super) struct Conversion {
    pub(super) currency: String,
    pub(super) amount: i64,
    /// Units of the charged currency for one unit of the project's.
    pub(super) rate: Decimal,
    pub(super) source: String,
    pub(super) at: DateTime<FixedOffset>,
}

pub(super) struct NewPayment<'a> {
    method: &'a str,
    reference: Option<String>,
    paid_on: NaiveDate,
    charged: Option<Conversion>,
    actor: Actor<'a>,
    request_key: Option<Uuid>,
}

impl NewPayment<'_> {
    pub(super) fn from_balance(today: NaiveDate, charged: Option<Conversion>) -> Self {
        NewPayment {
            method: "balance",
            reference: None,
            paid_on: today,
            charged,
            actor: Actor::default(),
            request_key: None,
        }
    }
}

/// # Errors
///
/// `invalid_request` for a title outside 1 to 120 characters.
pub fn title(value: &str) -> Result<&str> {
    let value = value.trim();
    if (1..=120).contains(&value.chars().count()) {
        Ok(value)
    } else {
        Err(invalid("invalid_request"))
    }
}

/// Upper case without spaces and dashes, the form in which a reference is unique.
pub(crate) fn reference_key(reference: &str) -> Result<Option<String>> {
    // PostgreSQL and Rust do not upper case every non-ASCII letter alike.
    if !reference.is_ascii() {
        return Err(invalid("invalid_request"));
    }
    let key: String = reference
        .chars()
        .filter(|c| !c.is_ascii_whitespace() && *c != '-' && !c.is_ascii_control())
        .map(|c| c.to_ascii_uppercase())
        .collect();
    Ok(Some(key).filter(|key| !key.is_empty()))
}

impl PaymentEntry<'_> {
    /// What can be judged without reading the project's records.
    ///
    /// # Errors
    ///
    /// `invalid_amount`, `invalid_currency`, `invalid_request` or `reference_required`.
    pub fn check(&self, project_currency: &str) -> Result<()> {
        if !is_amount(self.amount) {
            return Err(invalid("invalid_amount"));
        }
        if !METHODS.contains(&self.method) {
            return Err(invalid("invalid_request"));
        }
        if let Some(charged) = self.charged {
            if minor_digits(charged.currency).is_none() || charged.currency == project_currency {
                return Err(invalid("invalid_currency"));
            }
            if !is_amount(charged.amount) {
                return Err(invalid("invalid_amount"));
            }
        }
        if self.reference.unwrap_or_default().chars().count() > REFERENCE_LIMIT {
            return Err(invalid("invalid_request"));
        }
        self.bank_key().map(drop)
    }

    /// The form in which its bank reference counts once; `None` for a method without one.
    fn bank_key(&self) -> Result<Option<String>> {
        if !BANK_METHODS.contains(&self.method) {
            return Ok(None);
        }
        reference_key(self.reference.unwrap_or_default())?
            .map(Some)
            .ok_or_else(|| invalid("reference_required"))
    }
}

pub(super) async fn insert_payment(
    txn: &DatabaseTransaction,
    project: &projects::Model,
    instalment_id: i64,
    part: Covered,
    new: NewPayment<'_>,
) -> Result<project_payments::Model> {
    insert_split_payment(txn, project, &[(instalment_id, part)], new).await
}

/// One payment row covering several instalments, one allocation per `(instalment id, part)`.
async fn insert_split_payment(
    txn: &DatabaseTransaction,
    project: &projects::Model,
    parts: &[(i64, Covered)],
    new: NewPayment<'_>,
) -> Result<project_payments::Model> {
    let total = parts
        .iter()
        .fold(Covered::default(), |sum, (_, part)| sum.and(*part));
    let mut row = project_payments::ActiveModel {
        project_id: Set(project.id),
        currency: Set(project.currency.clone()),
        amount: Set(total.amount),
        tax: Set(total.tax),
        tax_rate_bp: Set(project.tax_rate_bp),
        method: Set(new.method.to_owned()),
        reference: Set(new.reference),
        paid_on: Set(new.paid_on),
        by_pid: Set(new.actor.pid()),
        by_name: Set(new.actor.name()),
        request_key: Set(new.request_key),
        ..Default::default()
    };
    if let Some(charged) = new.charged {
        row.charged_currency = Set(Some(charged.currency));
        row.charged_amount = Set(Some(charged.amount));
        row.fx_rate = Set(Some(charged.rate));
        row.fx_source = Set(Some(charged.source));
        row.fx_at = Set(Some(charged.at));
    }
    let payment = row.insert(txn).await?;
    for (instalment_id, part) in parts {
        allocation_rows::ActiveModel {
            payment_id: Set(payment.id),
            instalment_id: Set(*instalment_id),
            project_id: Set(project.id),
            amount: Set(part.amount),
            tax: Set(part.tax),
            ..Default::default()
        }
        .insert(txn)
        .await?;
    }
    let instalment_ids: Vec<i64> = parts.iter().map(|(id, _)| *id).collect();
    crate::hosting::bills::payment_recorded(txn, &instalment_ids).await?;
    Ok(payment)
}

fn extra_of(amount: i64, open: i64, rate_bp: i32) -> i64 {
    if amount > open {
        gross(amount, rate_bp) - gross(open, rate_bp)
    } else {
        0
    }
}

/// The extra in the currency the money came in, rounded down.
fn kept(extra: i64, received: i64, charged: Option<Charged<'_>>) -> i64 {
    charged.map_or(extra, |charged| {
        let share = i128::from(charged.amount) * i128::from(extra) / i128::from(received.max(1));
        i64::try_from(share).unwrap_or(i64::MAX)
    })
}

/// Whether `entry` was already recorded under its request key.
///
/// # Errors
///
/// `idempotency_mismatch` when the key belongs to something else.
pub async fn replayed<C: ConnectionTrait>(
    db: &C,
    project: &projects::Model,
    entry: &PaymentEntry<'_>,
) -> Result<bool> {
    let Some(key) = entry.request_key else {
        return Ok(false);
    };
    let Some(payment) = project_payments::Model::find_by_request_key(db, key).await? else {
        return Ok(false);
    };
    let charged = entry.charged.map(|c| (c.currency, c.amount));
    let mut same = payment.project_id == project.id
        && payment.reverses_id.is_none()
        && payment
            .charged_currency
            .as_deref()
            .zip(payment.charged_amount)
            == charged
        && entry.amount >= payment.amount;
    if same {
        let extra = extra_of(entry.amount, payment.amount, payment.tax_rate_bp);
        let expected = if extra == 0 {
            0
        } else {
            kept(extra, payment.amount + payment.tax + extra, entry.charged)
        };
        let recorded = balance_entries::Model::of_payment(db, payment.id)
            .await?
            .map_or(0, |row| row.amount);
        same = expected == recorded;
    }
    if let Some(wanted) = entry.instalment.filter(|_| same) {
        let allocation = payment_allocations::Model::of_payment(db, payment.id).await?;
        let found = match allocation.first() {
            Some(row) => {
                instalments::Entity::find_by_id(row.instalment_id)
                    .one(db)
                    .await?
            }
            None => None,
        };
        same = found.is_some_and(|instalment| instalment.pid == wanted);
    }
    if same {
        Ok(true)
    } else {
        Err(conflict("idempotency_mismatch"))
    }
}

/// Where a staff entry's money goes, before any row is written.
struct Plan {
    /// Existing instalments and the part of each this money covers.
    parts: Vec<(instalments::Model, Covered)>,
    /// Money for the part of the project not scheduled yet: a new instalment of this
    /// amount (before tax) is written for it.
    unscheduled: i64,
}

impl Plan {
    fn filled(&self) -> i64 {
        self.parts.iter().map(|(_, part)| part.amount).sum::<i64>() + self.unscheduled
    }
}

/// The instalments' titles joined, and one allocation per part.
fn allocations_of(parts: &[(instalments::Model, Covered)]) -> (String, Vec<(i64, Covered)>) {
    let titles: Vec<&str> = parts.iter().map(|(row, _)| row.title.as_str()).collect();
    let allocations = parts.iter().map(|(row, part)| (row.id, *part)).collect();
    (titles.join(", "), allocations)
}

/// The title kept for money paid before its part was scheduled; clients write it in their language.
pub const UNSCHEDULED_TITLE: &str = "unscheduled";

/// The instalment written for money paid on the part of a project not scheduled yet.
async fn unscheduled_part(
    txn: &DatabaseTransaction,
    project: &projects::Model,
    entry: &PaymentEntry<'_>,
    amount: i64,
) -> Result<instalments::Model> {
    Ok(instalments::ActiveModel {
        project_id: Set(project.id),
        title: Set(entry.title.map_or(Ok(UNSCHEDULED_TITLE), title)?.to_owned()),
        amount: Set(amount),
        due_on: Set(Some(entry.date)),
        unscheduled: Set(true),
        ..Default::default()
    }
    .insert(txn)
    .await?)
}

/// With a chosen instalment, the money covers it. Without one, it fills the oldest unpaid
/// instalments first, due or not (`projects-billing.md`, "Paying any amount"), then the
/// part not scheduled yet; whatever is left is extra for the balance.
async fn plan(
    txn: &DatabaseTransaction,
    project: &projects::Model,
    entry: &PaymentEntry<'_>,
) -> Result<Plan> {
    if let Some(pid) = entry.instalment {
        let instalment = instalments::Model::find_live(txn, project.id, pid)
            .await?
            .ok_or_else(not_found)?;
        let covered = payment_allocations::Model::covered(txn, instalment.id).await?;
        let open = instalment.amount - covered.amount;
        if open <= 0 {
            return Err(conflict("already_paid"));
        }
        let part = covered.next(entry.amount.min(open), project.tax_rate_bp);
        return Ok(Plan {
            parts: vec![(instalment, part)],
            unscheduled: 0,
        });
    }
    let mut live = instalments::Model::live_of(txn, vec![project.id]).await?;
    live.sort_by_key(|instalment| {
        (
            instalment.due_on.is_none(),
            instalment.due_on,
            instalment.created_at,
            instalment.id,
        )
    });
    let mut left = entry.amount;
    let mut parts = Vec::new();
    for instalment in live {
        if left == 0 {
            break;
        }
        let covered = payment_allocations::Model::covered(txn, instalment.id).await?;
        let open = instalment.amount - covered.amount;
        if open <= 0 {
            continue;
        }
        let take = left.min(open);
        left -= take;
        parts.push((instalment, covered.next(take, project.tax_rate_bp)));
    }
    let totals = project_totals::Entity::find_by_id(project.id)
        .one(txn)
        .await?
        .ok_or(ModelError::EntityNotFound)?;
    let unscheduled = left.min((totals.total - totals.scheduled).max(0));
    if parts.is_empty() && unscheduled == 0 {
        return Err(conflict("already_paid"));
    }
    Ok(Plan { parts, unscheduled })
}

/// Records money received for a project and runs auto-pay. Money above what the target owes goes to
/// the balance.
///
/// # Errors
///
/// What [`PaymentEntry::check`] answers, and `invalid_date` for a day still to come,
/// `already_paid`, `reference_used`, `idempotency_mismatch`, or `invalid_code` when the
/// balance would be credited without a verified code.
pub async fn record(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    project: &projects::Model,
    entry: PaymentEntry<'_>,
) -> Result<()> {
    record_only(txn, actor, project, entry).await?;
    settle(txn, project.organization_id).await
}

/// [`record`] for a caller that runs auto-pay itself once all its bills are in.
pub(super) async fn record_only(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    project: &projects::Model,
    entry: PaymentEntry<'_>,
) -> Result<()> {
    entry.check(&project.currency)?;
    billing_profiles::Model::lock(txn, project.organization_id).await?;
    if replayed(txn, project, &entry).await? {
        return Ok(());
    }
    if entry.date > billing_settings::Model::today(txn).await? {
        return Err(invalid("invalid_date"));
    }
    let plan = plan(txn, project, &entry).await?;
    let filled = plan.filled();
    let Plan {
        mut parts,
        unscheduled,
    } = plan;
    let extra = extra_of(entry.amount, filled, project.tax_rate_bp);
    let fresh = Covered::default().next(unscheduled, project.tax_rate_bp);
    let received = parts
        .iter()
        .fold(fresh, |sum, (_, part)| sum.and(*part))
        .cost()
        + extra;
    let back = if extra == 0 {
        0
    } else {
        kept(extra, received, entry.charged)
    };
    if back > 0 && !entry.verified {
        return Err(invalid("invalid_code"));
    }
    if unscheduled > 0 {
        parts.push((
            unscheduled_part(txn, project, &entry, unscheduled).await?,
            fresh,
        ));
    }
    let (titles, allocations) = allocations_of(&parts);

    let reference = entry
        .reference
        .map(str::trim)
        .filter(|text| !text.is_empty());
    let charged = entry
        .charged
        .map(|charged| conversion(charged, received, &project.currency));
    let bank_key = entry.bank_key()?;
    if let Some(key) = &bank_key {
        claim_reference(txn, key).await?;
    }
    let payment = insert_split_payment(
        txn,
        project,
        &allocations,
        NewPayment {
            method: entry.method,
            reference: reference.map(str::to_owned),
            paid_on: entry.date,
            charged,
            actor,
            request_key: entry.request_key,
        },
    )
    .await?;
    if let Some(key) = bank_key {
        keep_reference(txn, key, Some(payment.id)).await?;
    }

    let mut note = project.name.clone();
    if let Some(charged) = entry.charged {
        note.push_str(&charged_note(charged.currency, charged.amount));
    }
    let mut event = actor.event("payment_recorded", Some(project.organization_id));
    event.amount = Some(received);
    event.currency = Some(project.currency.clone());
    if back > 0 {
        let currency = entry
            .charged
            .map_or(project.currency.as_str(), |charged| charged.currency);
        let posted = post(
            txn,
            Posting {
                organization_id: project.organization_id,
                currency,
                kind: "extra",
                amount: back,
                payment: Some(&payment),
                subject: Some(format!("{}: {titles}", project.name)),
                reason: None,
                actor: actor.staff,
                request_key: None,
                source_key: None,
            },
        )
        .await?;
        note_balance(&mut event, &mut note, &posted);
    }
    event.target = Some(note);
    notices::received(txn, project, received, entry.method).await?;
    audit_logs::Model::record_staff(txn, event).await?;
    Ok(())
}

/// Money a gateway brought for a project, already deposited in the balance.
#[derive(Clone, Copy)]
pub struct FromGateway<'a> {
    pub gateway: &'a str,
    /// The gateway's payment id; the payment row keeps it, once.
    pub payment: &'a str,
    /// What the gateway charged, tax included, in the project's currency.
    pub amount: i64,
}

/// Money already in the balance that pays one project: how it came and who passed it.
pub(super) struct Spend<'a> {
    /// The payment's method, such as `razorpay` or `bank_transfer`.
    pub(super) method: &'a str,
    /// What the client or the gateway calls the money.
    pub(super) reference: &'a str,
    /// Unique per source of money, so it pays a project at most once.
    pub(super) source_key: String,
    /// Tax included, in the project's currency.
    pub(super) amount: i64,
    pub(super) actor: Actor<'a>,
    /// The audit row's target after the project's name.
    pub(super) note: String,
}

/// Pays a project from money a gateway just deposited: `first` (an instalment id) before
/// the rest, then the oldest unpaid instalments whether or not they are due or held, but
/// never one a waiting bank transfer has reserved (that money is not payable online). One
/// payment row with the gateway's method covers them all; the ledger takes its cost from
/// the balance, and whatever did not fit stays there. Answers what was spent.
///
/// The caller holds the organization's money lock.
pub(super) async fn from_gateway(
    txn: &DatabaseTransaction,
    project: &projects::Model,
    first: Option<i64>,
    money: FromGateway<'_>,
) -> Result<i64> {
    let spend = Spend {
        method: money.gateway,
        reference: money.payment,
        source_key: format!("{}:{}", money.gateway, money.payment),
        amount: money.amount,
        actor: Actor::default(),
        note: format!("{} {}", money.gateway, money.payment),
    };
    let reserved = transfers::reserved(txn, project.organization_id).await?;
    Ok(from_balance(txn, project, first, &reserved, spend)
        .await?
        .map_or(0, |payment| payment.amount + payment.tax))
}

/// The parts of a project that `amount` (tax included) pays, and what is left.
///
/// That is `first` (an instalment id) before the rest, then the oldest unpaid instalments,
/// due or not, held or not, leaving out those in `reserved`. Each gets the largest part
/// the money covers, tax included.
///
/// The panel works the tax out on the whole open amount it pays, which can be a unit under
/// the tax recorded part by part. Money that covers the open amounts so far with that tax
/// closes them, so no unit is left owed; the tax recorded is then what was received.
///
/// # Errors
///
/// On a database error.
pub async fn fill<C: ConnectionTrait, S: BuildHasher + Sync>(
    db: &C,
    project: &projects::Model,
    first: Option<i64>,
    reserved: &HashSet<i64, S>,
    amount: i64,
) -> Result<(Vec<(instalments::Model, Covered)>, i64)> {
    let mut live = instalments::Model::live_of(db, vec![project.id]).await?;
    live.sort_by_key(|instalment| {
        (
            Some(instalment.id) != first,
            instalment.due_on.is_none(),
            instalment.due_on,
            instalment.created_at,
            instalment.id,
        )
    });
    let amount = amount.min(MAX_OPERATION);
    let mut left = amount;
    let mut open_total = 0_i64;
    let mut parts: Vec<(instalments::Model, Covered)> = Vec::new();
    for instalment in live {
        if reserved.contains(&instalment.id) {
            continue;
        }
        let covered = payment_allocations::Model::covered(db, instalment.id).await?;
        let open = instalment.amount - covered.amount;
        if open <= 0 {
            continue;
        }
        open_total = open_total.saturating_add(open);
        let whole = covered.next(open, project.tax_rate_bp);
        let part = if whole.cost() > left
            && left >= open
            && amount >= gross(open_total, project.tax_rate_bp)
        {
            Covered {
                amount: open,
                tax: left - open,
            }
        } else {
            covered.affordable(open, left, project.tax_rate_bp)
        };
        if part.amount == 0 {
            break;
        }
        left -= part.cost();
        parts.push((instalment, part));
    }
    Ok((parts, left))
}

/// [`from_gateway`] for any money already in the balance, leaving out the instalments in
/// `reserved`. Answers the payment written, or `None` when nothing was owed or this money
/// paid the project before.
pub(super) async fn from_balance(
    txn: &DatabaseTransaction,
    project: &projects::Model,
    first: Option<i64>,
    reserved: &HashSet<i64>,
    money: Spend<'_>,
) -> Result<Option<project_payments::Model>> {
    if project_payments::Entity::find()
        .filter(project_payments::Column::SourceKey.eq(money.source_key.as_str()))
        .one(txn)
        .await?
        .is_some()
    {
        return Ok(None);
    }
    let (parts, _) = fill(txn, project, first, reserved, money.amount).await?;
    if parts.is_empty() {
        return Ok(None);
    }
    let total = parts
        .iter()
        .fold(Covered::default(), |sum, (_, part)| sum.and(*part));
    let payment = project_payments::ActiveModel {
        project_id: Set(project.id),
        currency: Set(project.currency.clone()),
        amount: Set(total.amount),
        tax: Set(total.tax),
        tax_rate_bp: Set(project.tax_rate_bp),
        method: Set(money.method.to_owned()),
        reference: Set(Some(money.reference.to_owned())),
        paid_on: Set(billing_settings::Model::today(txn).await?),
        by_pid: Set(money.actor.pid()),
        by_name: Set(money.actor.name()),
        source_key: Set(Some(money.source_key)),
        ..Default::default()
    }
    .insert(txn)
    .await?;
    for (instalment, part) in &parts {
        allocation_rows::ActiveModel {
            payment_id: Set(payment.id),
            instalment_id: Set(instalment.id),
            project_id: Set(project.id),
            amount: Set(part.amount),
            tax: Set(part.tax),
            ..Default::default()
        }
        .insert(txn)
        .await?;
    }
    let titles: Vec<&str> = parts
        .iter()
        .map(|(instalment, _)| instalment.title.as_str())
        .collect();
    let entry = post(
        txn,
        Posting {
            organization_id: project.organization_id,
            currency: &project.currency,
            kind: "project",
            amount: -total.cost(),
            payment: Some(&payment),
            subject: Some(format!("{}: {}", project.name, titles.join(", "))),
            reason: None,
            actor: money.actor.staff,
            request_key: None,
            source_key: None,
        },
    )
    .await?;
    notices::received(txn, project, total.cost(), money.method).await?;
    let mut event = money
        .actor
        .event("payment_recorded", Some(project.organization_id));
    event.amount = Some(total.cost());
    event.currency = Some(project.currency.clone());
    let mut note = format!("{}; {}", project.name, money.note);
    note_balance(&mut event, &mut note, &entry);
    event.target = Some(note);
    audit_logs::Model::record_staff(txn, event).await?;
    Ok(Some(payment))
}

pub(super) fn charged_note(currency: &str, amount: i64) -> String {
    format!("; charged {currency} {}", major(amount, currency))
}

/// The audit row's balance columns are in its own currency; a balance in another one
/// is written out.
pub(super) fn note_balance(
    event: &mut StaffEvent<'_>,
    note: &mut String,
    entry: &balance_entries::Model,
) {
    if event.currency.as_deref() == Some(entry.currency.as_str()) {
        with_balances(event, entry);
    } else {
        let currency = &entry.currency;
        *note = format!(
            "{note}; balance {currency} {}>{}",
            major(entry.balance_after - entry.amount, currency),
            major(entry.balance_after, currency),
        );
    }
}

fn received_for(
    project: &projects::Model,
    payment: &project_payments::Model,
    entry: Option<&balance_entries::Model>,
) -> i64 {
    let cost = payment.amount + payment.tax;
    let Some(extra) = entry.filter(|entry| entry.kind == "extra") else {
        return cost;
    };
    let unit = |currency: &str| Decimal::from(10_i64.pow(minor_digits(currency).unwrap_or(2)));
    payment
        .charged_amount
        .zip(payment.charged_currency.as_deref())
        .zip(payment.fx_rate)
        .and_then(|((amount, currency), rate)| {
            let received =
                Decimal::from(amount) * unit(&project.currency) / (rate * unit(currency));
            i64::try_from(received.round()).ok()
        })
        .unwrap_or_else(|| cost.saturating_add(extra.amount))
}

/// `rate` is what one unit of the project's currency cost in the charged one.
fn conversion(charged: Charged<'_>, received: i64, project_currency: &str) -> Conversion {
    let unit = |currency: &str| Decimal::from(10_i64.pow(minor_digits(currency).unwrap_or(2)));
    let rate = Decimal::from(charged.amount) * unit(project_currency)
        / (Decimal::from(received) * unit(charged.currency));
    Conversion {
        currency: charged.currency.to_owned(),
        amount: charged.amount,
        rate: rate.round_dp(18),
        source: "staff".to_owned(),
        at: Utc::now().into(),
    }
}

/// Refuses a bank reference already counted, and keeps anyone else from counting it until
/// this transaction ends.
///
/// Called before the payment is written: writing one holds the payment counter, and two
/// writers that take the counter and the reference in different orders would wait on each
/// other for ever.
pub(super) async fn claim_reference(txn: &DatabaseTransaction, key: &str) -> Result<()> {
    txn.execute_raw(Statement::from_sql_and_values(
        txn.get_database_backend(),
        "SELECT pg_advisory_xact_lock(hashtextextended('bank_reference:' || $1, 0))",
        [key.into()],
    ))
    .await?;
    if bank_references::Entity::find_by_id(key.to_owned())
        .one(txn)
        .await?
        .is_some()
    {
        return Err(conflict("reference_used"));
    }
    Ok(())
}

/// Keeps a claimed reference (see [`claim_reference`]) with the payment it made. Without a
/// payment it is never released.
pub(super) async fn keep_reference(
    txn: &DatabaseTransaction,
    key: String,
    payment_id: Option<i64>,
) -> Result<()> {
    bank_references::ActiveModel {
        reference_key: Set(key),
        payment_id: Set(payment_id),
        ..Default::default()
    }
    .insert(txn)
    .await
    .map_err(|err| match err.sql_err() {
        Some(SqlErr::UniqueConstraintViolation(_)) => conflict("reference_used"),
        _ => err.into(),
    })?;
    Ok(())
}

/// Takes back a whole payment. When its extra has already been spent by auto-pay,
/// the newest of those deductions are reversed too, so their bills are owed again.
///
/// # Errors
///
/// `not_found`, `already_reversed`, `idempotency_mismatch`, or `insufficient_balance`
/// when reopening deductions cannot bring the extra back.
pub async fn reverse(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    project: &projects::Model,
    payment: Uuid,
    reason: &str,
    key: Uuid,
) -> Result<()> {
    billing_profiles::Model::lock(txn, project.organization_id).await?;
    let original = project_payments::Model::find_in_project(txn, project.id, payment)
        .await?
        .ok_or_else(not_found)?;
    if let Some(earlier) = project_payments::Model::find_by_request_key(txn, key).await? {
        return if earlier.reverses_id == Some(original.id) {
            Ok(())
        } else {
            Err(conflict("idempotency_mismatch"))
        };
    }
    if original.reverses_id.is_some()
        || project_payments::Model::reversal_of(txn, original.id)
            .await?
            .is_some()
    {
        return Err(conflict("already_reversed"));
    }
    let extra = balance_entries::Model::of_payment(txn, original.id)
        .await?
        .filter(|entry| entry.kind == "extra");
    if let Some(extra) = extra {
        if balance_entries::Model::taken_out_after(
            txn,
            extra.organization_id,
            &extra.currency,
            extra.seq,
            extra.amount,
        )
        .await?
        {
            return Err(conflict("insufficient_balance"));
        }
        reopen_deductions(txn, actor, &extra, extra.amount, reason).await?;
    }
    reverse_one(txn, actor, project, &original, reason, Some(key)).await?;
    Ok(())
}

/// A payment of the balance that was reversed: its ledger entry, and whether a bill it paid is
/// owed again.
pub struct Reopened {
    pub entry: balance_entries::Model,
    pub owed: bool,
}

/// Reverses the newest deductions made after `since` until the balance holds `needed`.
pub(super) async fn reopen_deductions(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    since: &balance_entries::Model,
    needed: i64,
    reason: &str,
) -> Result<Vec<Reopened>> {
    let organization = since.organization_id;
    let deductions =
        balance_entries::Model::deductions_after(txn, organization, &since.currency, since.seq)
            .await?;
    let mut reopened = Vec::new();
    for deduction in deductions {
        if balance_entries::Model::balance(txn, organization, &since.currency).await? >= needed {
            break;
        }
        let Some(id) = deduction.payment_id else {
            continue;
        };
        let payment = project_payments::Entity::find_by_id(id)
            .one(txn)
            .await?
            .ok_or(ModelError::EntityNotFound)?;
        if let Some(owed) = reopen(txn, actor, &payment, reason).await? {
            reopened.push(Reopened {
                entry: deduction,
                owed,
            });
        }
    }
    Ok(reopened)
}

/// Reverses a payment the balance made and answers whether a bill it paid is owed again, or
/// `None` when it was reversed before.
pub(super) async fn reopen(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    payment: &project_payments::Model,
    reason: &str,
) -> Result<Option<bool>> {
    if project_payments::Model::reversal_of(txn, payment.id)
        .await?
        .is_some()
    {
        return Ok(None);
    }
    let project = projects::Entity::find_by_id(payment.project_id)
        .one(txn)
        .await?
        .ok_or(ModelError::EntityNotFound)?;
    let owed = reverse_one(txn, actor, &project, payment, reason, None).await?;
    Ok(Some(owed))
}

/// Answers whether a bill the payment paid is owed again.
async fn reverse_one(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    project: &projects::Model,
    original: &project_payments::Model,
    reason: &str,
    request_key: Option<Uuid>,
) -> Result<bool> {
    let reversal = project_payments::ActiveModel {
        project_id: Set(project.id),
        currency: Set(original.currency.clone()),
        amount: Set(-original.amount),
        tax: Set(-original.tax),
        tax_rate_bp: Set(original.tax_rate_bp),
        method: Set(original.method.clone()),
        reference: Set(original.reference.clone()),
        paid_on: Set(billing_settings::Model::today(txn).await?),
        charged_currency: Set(original.charged_currency.clone()),
        charged_amount: Set(original.charged_amount.map(|amount| -amount)),
        fx_rate: Set(original.fx_rate),
        fx_source: Set(original.fx_source.clone()),
        fx_at: Set(original.fx_at),
        by_pid: Set(actor.pid()),
        by_name: Set(actor.name()),
        request_key: Set(request_key),
        reverses_id: Set(Some(original.id)),
        reason: Set(Some(reason.to_owned())),
        ..Default::default()
    }
    .insert(txn)
    .await?;
    let mut note = project.name.clone();
    let mut owed = false;
    for row in payment_allocations::Model::of_payment(txn, original.id).await? {
        allocation_rows::ActiveModel {
            payment_id: Set(reversal.id),
            instalment_id: Set(row.instalment_id),
            project_id: Set(row.project_id),
            amount: Set(-row.amount),
            tax: Set(-row.tax),
            ..Default::default()
        }
        .insert(txn)
        .await?;
        if let Some(removed) = leave_owed(txn, row.instalment_id).await? {
            note = format!("{note}; removed {removed}");
        } else {
            owed = true;
        }
    }
    bank_references::Entity::delete_many()
        .filter(bank_references::Column::PaymentId.eq(original.id))
        .exec(txn)
        .await?;
    // A refunded store order is not owed again when its money is returned this way.
    let refunded = super::projects::store_order(txn, project.id)
        .await?
        .is_some_and(|order| order.status == "refunded");
    if refunded {
        super::projects::close_store_bill(txn, actor, project.id).await?;
    }

    let entry = balance_entries::Model::of_payment(txn, original.id).await?;
    let received = received_for(project, original, entry.as_ref());
    if let Some((currency, amount)) = original
        .charged_currency
        .as_deref()
        .zip(original.charged_amount)
    {
        note.push_str(&charged_note(currency, amount));
    }
    let mut event = actor.event("payment_reversed", Some(project.organization_id));
    event.reason = Some(reason.to_owned());
    event.amount = Some(received);
    event.currency = Some(project.currency.clone());
    if let Some(entry) = entry {
        let posted = post(
            txn,
            Posting {
                organization_id: project.organization_id,
                currency: &entry.currency,
                kind: "reversal",
                amount: -entry.amount,
                payment: Some(&reversal),
                subject: entry.subject.clone(),
                reason: Some(reason.to_owned()),
                actor: actor.staff,
                request_key: None,
                source_key: None,
            },
        )
        .await?;
        note_balance(&mut event, &mut note, &posted);
    }
    event.target = Some(note);
    notices::record(
        txn,
        project,
        Notice::PaymentReversed {
            amount: received,
            method: &original.method,
        },
    )
    .await?;
    audit_logs::Model::record_staff(txn, event).await?;
    Ok(owed && !refunded)
}

/// Holds a bill a reversal left owed from auto-pay. A bill that only the wrong payment
/// brought about is removed instead, and its title answered.
async fn leave_owed(txn: &DatabaseTransaction, instalment_id: i64) -> Result<Option<String>> {
    let instalment = instalments::Entity::find_by_id(instalment_id)
        .one(txn)
        .await?
        .ok_or(ModelError::EntityNotFound)?;
    let covered = payment_allocations::Model::covered(txn, instalment_id).await?;
    let removed = (instalment.unscheduled && covered.amount == 0).then(|| instalment.title.clone());
    let now: DateTime<FixedOffset> = Utc::now().into();
    let mut row = instalment.into_active_model();
    if removed.is_some() {
        row.removed_at = Set(Some(now));
    } else {
        row.held_at = Set(Some(now));
    }
    row.updated_at = Set(now);
    row.update(txn).await?;
    Ok(removed)
}
