//! Bank transfers a client reports and staff approve or reject. See
//! `docs/specs/projects-billing.md`, "Reporting a bank transfer".
//!
//! A report changes no money: it only reserves what it claims, so the same bills are not
//! also paid online or by auto-pay while staff check the bank. Approval credits the money
//! actually received to the balance as a `deposit`, once per transfer; a transfer for a
//! project then pays that project from it in the same transaction (the chosen instalment
//! first, then the oldest unpaid ones), and the rest stays in the balance. The bank
//! reference is kept in `bank_references`, so the same bank money is never counted twice.

use std::collections::HashSet;

use chrono::Utc;
use loco_rs::prelude::*;
use sea_orm::{ActiveValue::Set, DatabaseTransaction, QueryOrder, QuerySelect, SqlErr};
use uuid::Uuid;

use super::{
    conflict, invalid,
    notices::{self, Notice},
    payments::{self, reference_key, Spend, REFERENCE_LIMIT},
    post, settle, with_balances, Actor, Posting,
};
use crate::{
    models::{
        _entities::bank_references, audit_logs, bank_transfers, billing_profiles, files,
        instalments, payment_allocations, project_totals, projects,
    },
    money::{gross, is_amount, minor_digits, Covered},
    staff_access::not_found,
};

pub const PENDING: &str = "pending";
pub const APPROVED: &str = "approved";
pub const REJECTED: &str = "rejected";
/// The method of the payments and the prefix of the ledger `source_key` approvals write.
pub const BANK_TRANSFER: &str = "bank_transfer";

/// A transfer a client reports. `amount` is before tax for a project, and the money
/// itself for the balance.
pub struct Report<'a> {
    pub organization_id: i64,
    /// For a project: the money pays it, and this instalment of it first.
    pub project: Option<(&'a projects::Model, Option<&'a instalments::Model>)>,
    pub currency: &'a str,
    pub amount: i64,
    pub reference: &'a str,
    pub by_pid: Uuid,
    /// The reporter's row, for the organization's activity log.
    pub by_user_id: i64,
    pub key: Uuid,
}

impl Report<'_> {
    const fn project_id(&self) -> Option<i64> {
        match self.project {
            Some((project, _)) => Some(project.id),
            None => None,
        }
    }

    const fn instalment_id(&self) -> Option<i64> {
        match self.project {
            Some((_, Some(instalment))) => Some(instalment.id),
            _ => None,
        }
    }

    fn same_as(&self, row: &bank_transfers::Model) -> bool {
        row.organization_id == self.organization_id
            && row.project_id == self.project_id()
            && row.instalment_id == self.instalment_id()
            && row.currency == self.currency
            && row.amount == self.amount
            && row.reference == self.reference.trim()
    }

    /// What can be judged without reading the records: amount, currency and reference.
    ///
    /// # Errors
    ///
    /// `invalid_amount`, `invalid_currency` or `invalid_request`.
    pub fn check(&self) -> Result<String> {
        if !is_amount(self.amount) {
            return Err(invalid("invalid_amount"));
        }
        if minor_digits(self.currency).is_none()
            || self
                .project
                .is_some_and(|(project, _)| project.currency != self.currency)
        {
            return Err(invalid("invalid_currency"));
        }
        let reference = self.reference.trim();
        if reference.chars().count() > REFERENCE_LIMIT {
            return Err(invalid("invalid_request"));
        }
        reference_key(reference)?.ok_or_else(|| invalid("reference_required"))
    }
}

/// The transfer already written for this request's key, if any.
///
/// # Errors
///
/// `idempotency_mismatch` when the key was used for another transfer.
pub async fn repeated<C: ConnectionTrait>(
    db: &C,
    report: &Report<'_>,
) -> Result<Option<bank_transfers::Model>> {
    match bank_transfers::Model::find_by_request_key(db, report.key).await? {
        Some(row) if report.same_as(&row) => Ok(Some(row)),
        Some(_) => Err(conflict("idempotency_mismatch")),
        None => Ok(None),
    }
}

/// What is still open on a project before tax: every live instalment's open part and the
/// part not scheduled yet.
///
/// # Errors
///
/// On a database error.
pub async fn open_before_tax<C: ConnectionTrait>(db: &C, project: &projects::Model) -> Result<i64> {
    let mut open = 0_i64;
    for instalment in instalments::Model::live_of(db, vec![project.id]).await? {
        let covered = payment_allocations::Model::covered(db, instalment.id).await?;
        open = open.saturating_add((instalment.amount - covered.amount).max(0));
    }
    let totals = project_totals::Entity::find_by_id(project.id)
        .one(db)
        .await?
        .ok_or(ModelError::EntityNotFound)?;
    Ok(open.saturating_add((totals.total - totals.scheduled).max(0)))
}

/// One part of a project a pre-tax amount fills: an instalment, or `None` for the part
/// not scheduled yet, which goes to the balance.
pub struct Part {
    pub instalment: Option<instalments::Model>,
    pub covered: Covered,
    /// The part pays what is left of its instalment.
    pub settles: bool,
}

/// The parts `amount` (before tax) fills on a project, in the order an approval pays them.
///
/// That is `first` (an instalment id) before the rest, then the oldest unpaid instalments,
/// then the part not scheduled yet, taxed at the project's rate.
///
/// # Errors
///
/// On a database error.
pub async fn parts<C: ConnectionTrait>(
    db: &C,
    project: &projects::Model,
    first: Option<i64>,
    amount: i64,
) -> Result<Vec<Part>> {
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
    let rate = project.tax_rate_bp;
    let mut left = amount;
    let mut parts = Vec::new();
    for instalment in live {
        if left <= 0 {
            break;
        }
        let covered = payment_allocations::Model::covered(db, instalment.id).await?;
        let open = instalment.amount - covered.amount;
        if open <= 0 {
            continue;
        }
        let taken = open.min(left);
        left -= taken;
        parts.push(Part {
            instalment: Some(instalment),
            covered: covered.next(taken, rate),
            settles: taken == open,
        });
    }
    if left > 0 {
        parts.push(Part {
            instalment: None,
            covered: Covered {
                amount: left,
                tax: gross(left, rate) - left,
            },
            settles: false,
        });
    }
    Ok(parts)
}

/// Writes a reported transfer, or answers the one this request already wrote.
///
/// The organization's money lock is taken first, so two reports for one project cannot
/// both pass the checks; the database allows one waiting transfer per project and one
/// for the balance per organization anyway.
///
/// # Errors
///
/// What [`Report::check`] answers, `transfer_pending`, `already_paid`,
/// `invalid_amount` (more than is open), `not_found` or `idempotency_mismatch`.
pub async fn report(
    txn: &DatabaseTransaction,
    report: &Report<'_>,
    file: Option<&files::Model>,
    ip: Option<&str>,
) -> Result<bank_transfers::Model> {
    let reference_key = report.check()?;
    billing_profiles::Model::lock(txn, report.organization_id).await?;
    if let Some(row) = repeated(txn, report).await? {
        return Ok(row);
    }
    let waiting = bank_transfers::Entity::find()
        .filter(bank_transfers::Column::OrganizationId.eq(report.organization_id))
        .filter(bank_transfers::Column::Status.eq(PENDING));
    let waiting = match report.project_id() {
        Some(id) => waiting.filter(bank_transfers::Column::ProjectId.eq(id)),
        None => waiting.filter(bank_transfers::Column::ProjectId.is_null()),
    };
    if waiting.one(txn).await?.is_some() {
        return Err(conflict("transfer_pending"));
    }
    let tax = if let Some((project, instalment)) = report.project {
        let project = projects::Entity::find_by_id(project.id)
            .lock_exclusive()
            .one(txn)
            .await?
            .ok_or_else(not_found)?;
        if let Some(instalment) = instalment {
            let covered = payment_allocations::Model::covered(txn, instalment.id).await?;
            if covered.amount >= instalment.amount {
                return Err(conflict("already_paid"));
            }
        }
        let open = open_before_tax(txn, &project).await?;
        if open <= 0 {
            return Err(conflict("already_paid"));
        }
        if report.amount > open {
            return Err(invalid("invalid_amount"));
        }
        parts(txn, &project, report.instalment_id(), report.amount)
            .await?
            .iter()
            .map(|part| part.covered.tax)
            .sum()
    } else {
        0
    };
    let row = bank_transfers::ActiveModel {
        organization_id: Set(report.organization_id),
        project_id: Set(report.project_id()),
        instalment_id: Set(report.instalment_id()),
        currency: Set(report.currency.to_owned()),
        amount: Set(report.amount),
        tax: Set(tax),
        reference: Set(report.reference.trim().to_owned()),
        reference_key: Set(reference_key),
        file_id: Set(file.map(|file| file.id)),
        by_pid: Set(report.by_pid),
        request_key: Set(report.key),
        ..Default::default()
    }
    .insert(txn)
    .await
    .map_err(|err| match err.sql_err() {
        Some(SqlErr::UniqueConstraintViolation(_)) => conflict("transfer_pending"),
        _ => err.into(),
    })?;
    let target = match report.project {
        Some((project, _)) => format!("{}; {}", project.pid, row.pid),
        None => format!("balance; {}", row.pid),
    };
    audit_logs::Model::record_change(
        txn,
        report.organization_id,
        report.by_user_id,
        "billing.transfer_reported",
        target,
        ip,
    )
    .await?;
    Ok(row)
}

/// The instalments that waiting transfers of the organization would pay, which auto-pay
/// and reminders leave alone until staff decide.
///
/// # Errors
///
/// On a database error.
pub async fn reserved<C: ConnectionTrait>(db: &C, organization_id: i64) -> Result<HashSet<i64>> {
    let mut reserved = HashSet::new();
    for transfer in bank_transfers::Model::pending_of(db, organization_id).await? {
        let Some(project_id) = transfer.project_id else {
            continue;
        };
        let Some(project) = projects::Entity::find_by_id(project_id).one(db).await? else {
            continue;
        };
        for part in parts(db, &project, transfer.instalment_id, transfer.amount).await? {
            if let Some(instalment) = part.instalment {
                reserved.insert(instalment.id);
            }
        }
    }
    Ok(reserved)
}

/// What a waiting transfer for this project would pay; empty without one.
///
/// # Errors
///
/// On a database error.
pub async fn waiting_parts<C: ConnectionTrait>(
    db: &C,
    project: &projects::Model,
) -> Result<Vec<Part>> {
    let waiting = bank_transfers::Entity::find()
        .filter(bank_transfers::Column::ProjectId.eq(project.id))
        .filter(bank_transfers::Column::Status.eq(PENDING))
        .one(db)
        .await?;
    match waiting {
        Some(transfer) => parts(db, project, transfer.instalment_id, transfer.amount).await,
        None => Ok(Vec::new()),
    }
}

/// Locks the transfer after the organization's money lock.
async fn locked(txn: &DatabaseTransaction, pid: Uuid) -> Result<bank_transfers::Model> {
    let found = bank_transfers::Entity::find()
        .filter(bank_transfers::Column::Pid.eq(pid))
        .one(txn)
        .await?
        .ok_or_else(not_found)?;
    billing_profiles::Model::lock(txn, found.organization_id).await?;
    bank_transfers::Entity::find_by_id(found.id)
        .lock_exclusive()
        .one(txn)
        .await?
        .ok_or_else(not_found)
}

/// Reads a transfer by its public id, without a lock.
///
/// # Errors
///
/// `not_found`, or on a database error.
pub async fn find<C: ConnectionTrait>(db: &C, pid: Uuid) -> Result<bank_transfers::Model> {
    bank_transfers::Entity::find()
        .filter(bank_transfers::Column::Pid.eq(pid))
        .one(db)
        .await?
        .ok_or_else(not_found)
}

fn decided(row: bank_transfers::Model, actor: Actor<'_>) -> bank_transfers::ActiveModel {
    let now = Utc::now().into();
    let mut active = row.into_active_model();
    active.decided_by_pid = Set(actor.pid());
    active.decided_by_name = Set(Some(actor.name()));
    active.decided_at = Set(Some(now));
    active.updated_at = Set(now);
    active
}

async fn subject_of<C: ConnectionTrait>(
    db: &C,
    row: &bank_transfers::Model,
) -> Result<Option<projects::Model>> {
    match row.project_id {
        Some(id) => Ok(projects::Entity::find_by_id(id).one(db).await?),
        None => Ok(None),
    }
}

/// How an approval was confirmed by the person who made it.
#[derive(Clone, Copy, Default)]
pub struct Confirmed {
    /// An authenticator code was accepted.
    pub code: bool,
    /// The approver may credit more than the claim (an Owner), with a code.
    pub above_claim: bool,
}

/// Approves a waiting transfer with the money that actually arrived.
///
/// The money is credited to the balance as a `deposit`, then pays the transfer's project
/// as described in the module notes, and auto-pay runs. Approving again with the same
/// amount changes nothing. Money for the balance only credits it, so it needs an
/// authenticator code, as recording a payment that credits the balance does; more than was
/// claimed needs an Owner with a code. The caller checks the code and the role.
///
/// # Errors
///
/// `not_found`, `invalid_amount`, `already_decided`, `reference_used`, or `invalid_code`
/// when a code was needed and not given.
pub async fn approve(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    pid: Uuid,
    received: i64,
    confirmed: Confirmed,
) -> Result<()> {
    if !is_amount(received) {
        return Err(invalid("invalid_amount"));
    }
    let row = locked(txn, pid).await?;
    match row.status.as_str() {
        PENDING => {}
        APPROVED if row.received == Some(received) => return Ok(()),
        _ => return Err(conflict("already_decided")),
    }
    let needs_code = row.project_id.is_none() || received > row.claimed();
    if (needs_code && !confirmed.code) || (received > row.claimed() && !confirmed.above_claim) {
        return Err(invalid("invalid_code"));
    }
    keep_reference(txn, &row.reference_key).await?;
    let project = subject_of(txn, &row).await?;
    let source_key = format!("{BANK_TRANSFER}:{}", row.pid);
    let entry = post(
        txn,
        Posting {
            organization_id: row.organization_id,
            currency: &row.currency,
            kind: "deposit",
            amount: received,
            payment: None,
            subject: Some(row.reference.clone()),
            reason: None,
            actor: actor.staff,
            request_key: None,
            source_key: Some(source_key.clone()),
        },
    )
    .await?;
    let mut event = actor.event("transfer_approved", Some(row.organization_id));
    event.amount = Some(received);
    event.claimed = Some(row.claimed());
    event.currency = Some(row.currency.clone());
    with_balances(&mut event, &entry);
    event.target = Some(match &project {
        Some(project) => format!("{}; reference {}", project.name, row.reference),
        None => format!("balance; reference {}", row.reference),
    });
    audit_logs::Model::record_staff(txn, event).await?;

    // Only a project in the transfer's organization and currency is paid; otherwise the
    // money stays in the balance.
    let payment = match project
        .as_ref()
        .filter(|p| p.organization_id == row.organization_id && p.currency == row.currency)
    {
        Some(project) => {
            // This transfer's own reservation is what it pays.
            payments::from_balance(
                txn,
                project,
                row.instalment_id,
                &HashSet::new(),
                Spend {
                    method: BANK_TRANSFER,
                    reference: &row.reference,
                    source_key,
                    amount: received,
                    actor,
                    note: format!("{BANK_TRANSFER} {}", row.reference),
                },
            )
            .await?
        }
        None => None,
    };
    let organization_id = row.organization_id;
    let transfer_pid = row.pid;
    let mut active = decided(row, actor);
    active.status = Set(APPROVED.to_owned());
    active.received = Set(Some(received));
    active.balance_entry_id = Set(Some(entry.id));
    active.payment_id = Set(payment.as_ref().map(|payment| payment.id));
    active.update(txn).await?;
    // A project payment is mailed as received; money that only reached the balance gets
    // its own mail.
    if payment.is_none() {
        notices::transfer_decided(txn, organization_id, transfer_pid, APPROVED).await?;
    }
    settle(txn, organization_id).await
}

/// Rejects a waiting transfer. The client sees the reason. Rejecting again changes
/// nothing.
///
/// # Errors
///
/// `not_found`, `invalid_request` for a reason outside 3 to 500 characters, or
/// `already_decided` when it was approved.
pub async fn reject(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    pid: Uuid,
    reason: &str,
) -> Result<()> {
    let reason = reason.trim();
    if !(3..=500).contains(&reason.chars().count()) {
        return Err(invalid("invalid_request"));
    }
    let row = locked(txn, pid).await?;
    match row.status.as_str() {
        PENDING => {}
        REJECTED => return Ok(()),
        _ => return Err(conflict("already_decided")),
    }
    let project = subject_of(txn, &row).await?;
    let mut event = actor.event("transfer_rejected", Some(row.organization_id));
    event.reason = Some(reason.to_owned());
    event.claimed = Some(row.claimed());
    event.currency = Some(row.currency.clone());
    event.target = Some(match &project {
        Some(project) => format!("{}; reference {}", project.name, row.reference),
        None => format!("balance; reference {}", row.reference),
    });
    audit_logs::Model::record_staff(txn, event).await?;
    let (organization_id, row_id, public_id, claimed) =
        (row.organization_id, row.id, row.pid, row.claimed());
    let mut active = decided(row, actor);
    active.status = Set(REJECTED.to_owned());
    active.reason = Set(Some(reason.to_owned()));
    active.update(txn).await?;
    if let Some(project) = &project {
        notices::record(
            txn,
            project,
            Notice::TransferRejected {
                amount: claimed,
                transfer_id: row_id,
            },
        )
        .await?;
    }
    notices::transfer_decided(txn, organization_id, public_id, REJECTED).await
}

/// Keeps the bank reference of approved money, or refuses one already counted.
///
/// It is never released: the money stays in the balance even when a payment it made is
/// reversed, so the same bank money must not be recorded again.
async fn keep_reference(txn: &DatabaseTransaction, key: &str) -> Result<()> {
    if bank_references::Entity::find_by_id(key.to_owned())
        .one(txn)
        .await?
        .is_some()
    {
        return Err(conflict("reference_used"));
    }
    bank_references::ActiveModel {
        reference_key: Set(key.to_owned()),
        payment_id: Set(None),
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

/// Whether a waiting transfer's reference was already counted, or is claimed by another
/// transfer that is waiting or approved.
///
/// # Errors
///
/// On a database error.
pub async fn reference_seen<C: ConnectionTrait>(
    db: &C,
    row: &bank_transfers::Model,
) -> Result<bool> {
    if bank_references::Entity::find_by_id(row.reference_key.clone())
        .one(db)
        .await?
        .is_some()
    {
        return Ok(true);
    }
    Ok(bank_transfers::Entity::find()
        .filter(bank_transfers::Column::ReferenceKey.eq(row.reference_key.as_str()))
        .filter(bank_transfers::Column::Id.ne(row.id))
        .filter(bank_transfers::Column::Status.ne(REJECTED))
        .order_by_asc(bank_transfers::Column::Id)
        .one(db)
        .await?
        .is_some())
}
