//! Money commands. Each expects to run inside one read committed transaction.
//!
//! The lock order is: the staff row (staff routes), the billing profile of the
//! organization, then project, instalment and ledger rows.

pub mod payments;
pub mod projects;

use std::collections::BTreeSet;

use axum::http::StatusCode;
use chrono::Utc;
use loco_rs::prelude::*;
use sea_orm::{ActiveValue::Set, DatabaseTransaction};
use uuid::Uuid;

use self::payments::{insert_payment, NewPayment};
use crate::{
    controllers::coded_error,
    models::{
        _entities::project_notices,
        audit_logs::{self, StaffEvent},
        balance_entries, billing_profiles, billing_settings, instalments, payment_allocations,
        project_payments, projects as project_rows, staff,
    },
    money::{minor_digits, MAX_BALANCE, MAX_OPERATION},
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
        ..Default::default()
    }
    .insert(txn)
    .await?)
}

const fn with_balances(event: &mut StaffEvent<'_>, entry: &balance_entries::Model) {
    event.balance_before = Some(entry.balance_after - entry.amount);
    event.balance_after = Some(entry.balance_after);
}

async fn notify(
    txn: &DatabaseTransaction,
    project_id: i64,
    kind: &str,
    amount: i64,
    method: &str,
) -> Result<()> {
    project_notices::ActiveModel {
        project_id: Set(project_id),
        kind: Set(kind.to_owned()),
        amount: Set(Some(amount)),
        method: Set(Some(method.to_owned())),
        ..Default::default()
    }
    .insert(txn)
    .await?;
    Ok(())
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
        .filter(project_notices::Column::Pid.is_in(pids.clone()))
        .filter(project_notices::Column::ProjectId.is_in(projects))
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

/// Pays what is due today or earlier from the balance in the bill's currency, oldest
/// first. A second run finds nothing left, so it is safe to repeat.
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
    for due in instalments::Model::due(txn, Some(organization_id), today).await? {
        let project = project_rows::Entity::find_by_id(due.project_id)
            .one(txn)
            .await?
            .ok_or(ModelError::EntityNotFound)?;
        let instalment = instalments::Entity::find_by_id(due.instalment_id)
            .one(txn)
            .await?
            .ok_or(ModelError::EntityNotFound)?;
        let covered = payment_allocations::Model::covered(txn, instalment.id).await?;
        let available =
            balance_entries::Model::balance(txn, organization_id, &project.currency).await?;
        let part = covered.affordable(
            instalment.amount - covered.amount,
            available.min(MAX_OPERATION),
            project.tax_rate_bp,
        );
        if part.amount == 0 {
            continue;
        }
        let payment = insert_payment(
            txn,
            &project,
            instalment.id,
            part,
            NewPayment::from_balance(today),
        )
        .await?;
        let entry = post(
            txn,
            Posting {
                organization_id,
                currency: &project.currency,
                kind: "project",
                amount: -part.cost(),
                payment: Some(&payment),
                subject: Some(format!("{}: {}", project.name, instalment.title)),
                reason: None,
                actor: None,
                request_key: None,
            },
        )
        .await?;
        notify(txn, project.id, "payment_received", part.cost(), "balance").await?;
        let mut event = Actor::default().event("balance_deducted", Some(organization_id));
        event.target = Some(project.name);
        event.amount = Some(part.cost());
        event.currency = Some(project.currency);
        with_balances(&mut event, &entry);
        audit_logs::Model::record_staff(txn, event).await?;
    }
    Ok(())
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

/// Pays due instalments from client balances, one organization per transaction so
/// that one failure does not hold back the others. Safe to run again: only what is
/// still due is paid.
///
/// # Errors
///
/// When the due list cannot be read, or any organization failed.
pub async fn autopay(ctx: &AppContext) -> Result<()> {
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
}
