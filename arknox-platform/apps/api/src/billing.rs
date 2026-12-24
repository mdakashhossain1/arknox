//! Money commands. Each expects to run inside one read committed transaction.
//!
//! The lock order is: the staff row (staff routes), the billing profile of the
//! organization, then project, instalment and ledger rows.

pub mod deposits;
pub mod notices;
pub mod payments;
pub mod projects;
pub mod receipts;
pub mod reminders;
pub mod reversals;
pub mod services;
pub mod transfers;
pub mod uncredited;

use std::collections::BTreeSet;

use axum::http::StatusCode;
use chrono::Utc;
use loco_rs::prelude::*;
use sea_orm::{prelude::Decimal, ActiveValue::Set, DatabaseTransaction};
use uuid::Uuid;

use self::payments::{charged_note, insert_payment, note_balance, Conversion, NewPayment};
use crate::{
    controllers::coded_error,
    models::{
        _entities::project_notices,
        audit_logs::{self, StaffEvent},
        balance_entries, billing_profiles, billing_settings,
        exchange_rates::{self, FreshRate},
        instalments, payment_allocations, project_payments, projects as project_rows, staff,
    },
    money::{currencies, minor_digits, Covered, MAX_BALANCE, MAX_OPERATION},
    staff_access::not_found,
};

#[must_use]
pub fn invalid(code: &str) -> Error {
    coded_error(StatusCode::BAD_REQUEST, code, code)
}

#[must_use]
pub fn conflict(code: &str) -> Error {
    coded_error(StatusCode::CONFLICT, code, code)
}

#[derive(Clone, Copy, Default)]
pub struct Actor<'a> {
    pub staff: Option<&'a staff::Model>,
    pub ip: Option<&'a str>,
}

impl<'a> Actor<'a> {
    fn pid(self) -> Option<Uuid> {
        self.staff.map(|person| person.pid)
    }

    fn name(self) -> String {
        self.staff
            .map_or_else(String::new, |person| person.name.clone())
    }

    pub fn event(self, action: &'a str, organization_id: Option<i64>) -> StaffEvent<'a> {
        StaffEvent {
            actor: self.staff,
            action,
            ip: self.ip.map(str::to_owned),
            organization_id,
            ..Default::default()
        }
    }
}

pub struct Posting<'a> {
    pub organization_id: i64,
    pub currency: &'a str,
    pub kind: &'a str,
    pub amount: i64,
    pub payment: Option<&'a project_payments::Model>,
    pub subject: Option<String>,
    pub reason: Option<String>,
    pub actor: Option<&'a staff::Model>,
    pub request_key: Option<Uuid>,
    /// The gateway payment that brought the money, such as `razorpay:pay_X`; unique.
    pub source_key: Option<String>,
}

/// The only writer of the ledger.
///
/// # Errors
///
/// `invalid_amount`, `invalid_currency`, `insufficient_balance`, or when the payment
/// belongs to another organization.
pub async fn post(
    txn: &DatabaseTransaction,
    posting: Posting<'_>,
) -> Result<balance_entries::Model> {
    if posting.amount == 0 || posting.amount.unsigned_abs() > MAX_OPERATION.unsigned_abs() {
        return Err(invalid("invalid_amount"));
    }
    if minor_digits(posting.currency).is_none() {
        return Err(invalid("invalid_currency"));
    }
    if let Some(payment) = posting.payment {
        let owner = project_rows::Entity::find_by_id(payment.project_id)
            .one(txn)
            .await?
            .map(|project| project.organization_id);
        if owner != Some(posting.organization_id) {
            return Err(Error::Message(
                "a ledger entry and its payment belong to different organizations".to_owned(),
            ));
        }
    }
    billing_profiles::Model::lock(txn, posting.organization_id).await?;
    let before =
        balance_entries::Model::balance(txn, posting.organization_id, posting.currency).await?;
    let after = before.saturating_add(posting.amount);
    if after < 0 {
        return Err(conflict("insufficient_balance"));
    }
    if after > MAX_BALANCE {
        return Err(invalid("invalid_amount"));
    }
    Ok(balance_entries::ActiveModel {
        organization_id: Set(posting.organization_id),
        currency: Set(posting.currency.to_owned()),
        kind: Set(posting.kind.to_owned()),
        amount: Set(posting.amount),
        payment_id: Set(posting.payment.map(|payment| payment.id)),
        subject: Set(posting.subject),
        reason: Set(posting.reason),
        by_pid: Set(posting.actor.map(|person| person.pid)),
        by_name: Set(posting
            .actor
            .map_or_else(String::new, |person| person.name.clone())),
        request_key: Set(posting.request_key),
        source_key: Set(posting.source_key),
        ..Default::default()
    }
    .insert(txn)
    .await?)
}

const fn with_balances(event: &mut StaffEvent<'_>, entry: &balance_entries::Model) {
    event.balance_before = Some(entry.balance_after - entry.amount);
    event.balance_after = Some(entry.balance_after);
}

/// A client's auto-pay switches. Turning project auto-pay on pays what is due.
///
/// # Errors
///
/// On a database error.
pub async fn set_auto_pay(
    txn: &DatabaseTransaction,
    organization_id: i64,
    user_id: i64,
    ip: Option<&str>,
    hosting: bool,
    projects: bool,
) -> Result<()> {
    let profile = billing_profiles::Model::lock(txn, organization_id).await?;
    let changes = [
        ("hosting", profile.auto_pay_hosting, hosting),
        ("projects", profile.auto_pay_projects, projects),
    ];
    let turned_on = projects && !profile.auto_pay_projects;
    for (name, _, on) in changes.iter().filter(|(_, before, on)| before != on) {
        let state = if *on { "on" } else { "off" };
        audit_logs::Model::record_change(
            txn,
            organization_id,
            user_id,
            "billing.auto_pay_changed",
            format!("{name}:{state}"),
            None,
            ip,
        )
        .await?;
    }
    let mut row = profile.into_active_model();
    row.auto_pay_hosting = Set(hosting);
    row.auto_pay_projects = Set(projects);
    row.updated_at = Set(Utc::now().into());
    row.update(txn).await?;
    if turned_on {
        settle(txn, organization_id).await?;
    }
    Ok(())
}

/// Marks an organization's notices as read.
///
/// # Errors
///
/// `not_found` when one of them belongs to someone else, and nothing is marked.
pub async fn mark_read(
    txn: &DatabaseTransaction,
    organization_id: i64,
    mut pids: Vec<Uuid>,
) -> Result<()> {
    pids.sort_unstable();
    pids.dedup();
    let projects: Vec<i64> = project_rows::Model::of_organization(txn, organization_id)
        .await?
        .into_iter()
        .map(|project| project.id)
        .collect();
    let notices = project_notices::Entity::find()
        .filter(project_notices::Column::Pid.eq_any(pids.clone()))
        .filter(project_notices::Column::ProjectId.eq_any(projects))
        .all(txn)
        .await?;
    if notices.len() != pids.len() {
        return Err(not_found());
    }
    for notice in notices
        .into_iter()
        .filter(|notice| notice.read_at.is_none())
    {
        let mut row = notice.into_active_model();
        row.read_at = Set(Some(Utc::now().into()));
        row.update(txn).await?;
    }
    Ok(())
}

/// Pays what is due today or earlier, oldest first.
///
/// The balance in the bill's currency is used first; a bill in US dollars is then paid
/// from balances in other currencies, in allow-list order, at a fresh rate. A second
/// run finds nothing left, so it is safe to repeat.
///
/// # Errors
///
/// On a database error.
pub async fn settle(txn: &DatabaseTransaction, organization_id: i64) -> Result<()> {
    let profile = billing_profiles::Model::lock(txn, organization_id).await?;
    if !profile.auto_pay_projects {
        return Ok(());
    }
    let today = billing_settings::Model::today(txn).await?;
    // A bill a waiting bank transfer would pay is left until staff decide.
    let reserved = transfers::reserved(txn, organization_id).await?;
    let mut rates = None;
    for due in instalments::Model::due(txn, Some(organization_id), today).await? {
        if reserved.contains(&due.instalment_id) {
            continue;
        }
        let project = project_rows::Entity::find_by_id(due.project_id)
            .one(txn)
            .await?
            .ok_or(ModelError::EntityNotFound)?;
        let instalment = instalments::Entity::find_by_id(due.instalment_id)
            .one(txn)
            .await?
            .ok_or(ModelError::EntityNotFound)?;
        let deduction = Deduction {
            organization_id,
            project: &project,
            instalment: &instalment,
            today,
        };
        let open = deduction.open(txn).await?;
        if open.0 == 0
            || !deduction.same_currency(txn, open).await?
            || project.currency != CONVERTED_BILLS
        {
            continue;
        }
        // Read once, and only when a bill needs converting; never fetched under the lock.
        let fresh = match &rates {
            Some(fresh) => fresh,
            None => rates.insert(exchange_rates::Model::fresh(txn).await?),
        };
        for currency in currencies().filter(|code| *code != CONVERTED_BILLS) {
            if let Some(rate) = fresh.get(currency) {
                if !deduction.converted(txn, currency, rate).await? {
                    break;
                }
            }
        }
    }
    Ok(())
}

/// Pays one instalment in full from the balance in its own currency, whatever the auto-pay
/// switch says: the client asked for it, as at a store checkout.
///
/// # Errors
///
/// `already_paid`, `transfer_pending` when a reported bank transfer waits on it, or
/// `insufficient_balance` when the balance does not cover all of it with tax.
pub async fn pay_from_balance(
    txn: &DatabaseTransaction,
    project: &project_rows::Model,
    instalment: &instalments::Model,
) -> Result<()> {
    let organization_id = project.organization_id;
    billing_profiles::Model::lock(txn, organization_id).await?;
    if transfers::reserved(txn, organization_id)
        .await?
        .contains(&instalment.id)
    {
        return Err(conflict("transfer_pending"));
    }
    let deduction = Deduction {
        organization_id,
        project,
        instalment,
        today: billing_settings::Model::today(txn).await?,
    };
    let (open, covered) = deduction.open(txn).await?;
    if open <= 0 {
        return Err(conflict("already_paid"));
    }
    let available =
        balance_entries::Model::balance(txn, organization_id, &project.currency).await?;
    let whole = covered.next(open, project.tax_rate_bp);
    if whole.cost() > available.min(MAX_OPERATION) {
        return Err(conflict("insufficient_balance"));
    }
    deduction
        .pay(txn, whole, &project.currency, whole.cost(), None)
        .await
}

/// Only bills in this currency are paid from balances in other currencies (`balance.md`).
const CONVERTED_BILLS: &str = "USD";

struct Deduction<'a> {
    organization_id: i64,
    project: &'a project_rows::Model,
    instalment: &'a instalments::Model,
    today: chrono::NaiveDate,
}

impl Deduction<'_> {
    /// What is still owed before tax, with what is covered so far.
    async fn open(&self, txn: &DatabaseTransaction) -> Result<(i64, Covered)> {
        let covered = payment_allocations::Model::covered(txn, self.instalment.id).await?;
        Ok((self.instalment.amount - covered.amount, covered))
    }

    /// Pays from the balance in the bill's own currency. Answers whether anything is
    /// still owed afterwards.
    async fn same_currency(
        &self,
        txn: &DatabaseTransaction,
        (open, covered): (i64, Covered),
    ) -> Result<bool> {
        let currency = self.project.currency.clone();
        let available =
            balance_entries::Model::balance(txn, self.organization_id, &currency).await?;
        let part = covered.affordable(open, available.min(MAX_OPERATION), self.project.tax_rate_bp);
        if part.amount == 0 {
            return Ok(true);
        }
        self.pay(txn, part, &currency, part.cost(), None).await?;
        Ok(part.amount < open)
    }

    /// Pays from the balance in `currency` at `rate`: the whole bill when it is enough,
    /// else all of it, crediting the US cents it buys rounded down. Answers whether
    /// anything is still owed afterwards.
    async fn converted(
        &self,
        txn: &DatabaseTransaction,
        currency: &str,
        rate: &FreshRate,
    ) -> Result<bool> {
        let (open, covered) = self.open(txn).await?;
        if open == 0 {
            return Ok(false);
        }
        let Some(digits) = minor_digits(currency) else {
            return Ok(true);
        };
        // One operation at most; a larger balance pays the rest on the next run.
        let available = balance_entries::Model::balance(txn, self.organization_id, currency)
            .await?
            .min(MAX_OPERATION);
        if available <= 0 {
            return Ok(true);
        }
        let bp = self.project.tax_rate_bp;
        let whole = covered.next(open, bp);
        let whole_local = rate.rate.to_local(whole.cost(), digits);
        let (part, debit) = if whole_local <= available {
            (whole, whole_local)
        } else {
            let usd = rate.rate.to_usd(available, digits);
            (covered.affordable(open, usd, bp), available)
        };
        if part.amount == 0 || debit <= 0 {
            return Ok(true);
        }
        let charged = Conversion {
            currency: currency.to_owned(),
            amount: debit,
            rate: Decimal::new(rate.rate.micros(), 6),
            source: rate.source.clone(),
            at: rate.rated_at,
        };
        self.pay(txn, part, currency, debit, Some(charged)).await?;
        Ok(part.amount < open)
    }

    /// One balance payment of `part`, debiting `debit` in `currency`.
    async fn pay(
        &self,
        txn: &DatabaseTransaction,
        part: Covered,
        currency: &str,
        debit: i64,
        charged: Option<Conversion>,
    ) -> Result<()> {
        let project = self.project;
        let payment = insert_payment(
            txn,
            project,
            self.instalment.id,
            part,
            NewPayment::from_balance(self.today, charged),
        )
        .await?;
        let entry = post(
            txn,
            Posting {
                organization_id: self.organization_id,
                currency,
                kind: "project",
                amount: -debit,
                payment: Some(&payment),
                subject: Some(format!("{}: {}", project.name, self.instalment.title)),
                reason: None,
                actor: None,
                request_key: None,
                source_key: None,
            },
        )
        .await?;
        notices::received(txn, project, part.cost(), "balance").await?;
        let mut event = Actor::default().event("balance_deducted", Some(self.organization_id));
        event.amount = Some(part.cost());
        event.currency = Some(project.currency.clone());
        let mut target = project.name.clone();
        if currency != project.currency {
            target.push_str(&charged_note(currency, debit));
        }
        note_balance(&mut event, &mut target, &entry);
        event.target = Some(target);
        audit_logs::Model::record_staff(txn, event).await?;
        Ok(())
    }
}

#[derive(Clone, Copy)]
pub struct BalanceChange<'a> {
    pub refund: bool,
    pub currency: &'a str,
    /// Positive for a refund, signed for an adjustment.
    pub amount: i64,
    pub reason: &'a str,
}

/// A refund or adjustment by staff, applied once per `key`.
///
/// # Errors
///
/// `invalid_amount`, `invalid_currency`, `insufficient_balance` or
/// `idempotency_mismatch`.
pub async fn change_balance(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    organization_id: i64,
    change: BalanceChange<'_>,
    key: Uuid,
) -> Result<()> {
    let amount = if change.refund {
        if change.amount <= 0 {
            return Err(invalid("invalid_amount"));
        }
        -change.amount
    } else {
        change.amount
    };
    let (kind, action) = if change.refund {
        ("refund", "balance_refunded")
    } else {
        ("adjustment", "balance_adjusted")
    };
    billing_profiles::Model::lock(txn, organization_id).await?;
    if let Some(entry) = balance_entries::Model::find_by_request_key(txn, key).await? {
        let same = entry.organization_id == organization_id
            && entry.currency == change.currency
            && entry.amount == amount
            && entry.kind == kind;
        return if same {
            Ok(())
        } else {
            Err(conflict("idempotency_mismatch"))
        };
    }
    let entry = post(
        txn,
        Posting {
            organization_id,
            currency: change.currency,
            kind,
            amount,
            payment: None,
            subject: None,
            reason: Some(change.reason.to_owned()),
            actor: actor.staff,
            request_key: Some(key),
            source_key: None,
        },
    )
    .await?;
    let mut event = actor.event(action, Some(organization_id));
    event.reason = entry.reason.clone();
    event.amount = Some(amount);
    event.currency = Some(entry.currency.clone());
    with_balances(&mut event, &entry);
    audit_logs::Model::record_staff(txn, event).await?;
    if amount > 0 {
        settle(txn, organization_id).await?;
    }
    Ok(())
}

/// Fetches today's exchange rates, then pays due instalments from client balances.
///
/// One organization per transaction, so that one failure does not hold back the
/// others. Safe to run again: only what is still due is paid.
///
/// # Errors
///
/// When the settings or the due list cannot be read, or any organization failed.
pub async fn autopay(ctx: &AppContext) -> Result<()> {
    notices::sending(ctx, async {
        // Before any lock is taken. Without a fresh rate converted bills are only skipped,
        // so a failed fetch must not stop the rest.
        if let Some(url) = crate::settings::Settings::load(&ctx.config)?.exchange_rate_url {
            if let Err(err) = crate::exchange_rates::refresh(&ctx.db, &url).await {
                tracing::warn!(error = %err, "exchange rates were not refreshed");
            }
        }
        let today = billing_settings::Model::today(&ctx.db).await?;
        let organizations: BTreeSet<i64> = instalments::Model::due(&ctx.db, None, today)
            .await?
            .into_iter()
            .map(|due| due.organization_id)
            .collect();
        let mut failed = 0;
        for organization_id in organizations {
            let paid = async {
                let txn = ctx.db.begin().await?;
                settle(&txn, organization_id).await?;
                txn.commit().await?;
                Ok::<_, Error>(())
            };
            if let Err(err) = paid.await {
                tracing::error!(error = %err, "auto-pay failed for one organization");
                failed += 1;
            }
        }
        if failed == 0 {
            Ok(())
        } else {
            Err(Error::Message(format!(
                "auto-pay failed for {failed} organization(s)"
            )))
        }
    })
    .await
}
