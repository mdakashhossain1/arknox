use axum::http::StatusCode;
use chrono::{DateTime, FixedOffset, NaiveDate, Utc};
use loco_rs::prelude::*;
use sea_orm::{ActiveValue::Set, DatabaseTransaction};
use uuid::Uuid;

use super::{
    conflict, invalid,
    notices::{self, Notice},
    payments::{self, PaymentEntry},
    settle, Actor,
};
use crate::{
    controllers::coded_error,
    identity::{clean_name, normalize_email},
    mailers::billing::store_order_label,
    models::{
        _entities::{project_changes, recurring_services, store_orders},
        audit_logs, billing_profiles, billing_settings, instalments, organizations,
        payment_allocations, project_totals,
        projects::{self, ActiveModel, Model},
        staff::is_email,
    },
    money::{is_amount, major, minor_digits, Covered, MAX_OPERATION},
    pdf::labels::Language,
    staff_access::not_found,
};

pub const STATUSES: [&str; 3] = ["ongoing", "on_hold", "completed"];
const DESCRIPTION_LIMIT: usize = 10_000;
/// What is still to be paid on project `p` with totals `t`, before tax. A store order that was
/// cancelled or refunded owes nothing, whatever its project's total says (`store.md`).
pub const PENDING: &str = "(CASE WHEN EXISTS (SELECT 1 FROM store_orders closed \
    WHERE closed.project_id = p.id AND closed.status <> 'open') THEN 0 ELSE t.total - t.paid END)";

#[derive(Clone, Copy)]
pub enum ClientRef<'a> {
    Existing(Uuid),
    New { name: &'a str, email: &'a str },
}

#[derive(Clone, Copy)]
pub struct Terms<'a> {
    pub title: &'a str,
    pub amount: i64,
    pub due: Option<NaiveDate>,
}

#[derive(Clone, Copy)]
pub struct Advance<'a> {
    pub amount: i64,
    pub method: &'a str,
    pub title: &'a str,
    pub reference: Option<&'a str>,
}

pub struct NewProject<'a> {
    pub client: ClientRef<'a>,
    pub name: &'a str,
    pub currency: &'a str,
    pub amount: i64,
    pub advance: Option<Advance<'a>>,
    pub instalments: Vec<Terms<'a>>,
    /// The tax rate an accepted quotation was issued with; `None` takes today's setting.
    pub tax_rate_bp: Option<i32>,
}

fn project_name(name: &str) -> Result<&str> {
    let name = name.trim();
    if (2..=150).contains(&name.chars().count()) && !name.contains(['<', '>']) {
        Ok(name)
    } else {
        Err(invalid("invalid_name"))
    }
}

fn check_terms(terms: Terms<'_>) -> Result<()> {
    payments::title(terms.title)?;
    if is_amount(terms.amount) {
        Ok(())
    } else {
        Err(invalid("invalid_amount"))
    }
}

const fn advance_entry(advance: Advance<'_>, date: NaiveDate) -> PaymentEntry<'_> {
    PaymentEntry {
        amount: advance.amount,
        date,
        method: advance.method,
        reference: advance.reference,
        instalment: None,
        title: Some(advance.title),
        charged: None,
        request_key: None,
        verified: false,
    }
}

impl NewProject<'_> {
    fn check(&self) -> Result<()> {
        project_name(self.name)?;
        if minor_digits(self.currency).is_none() {
            return Err(invalid("invalid_currency"));
        }
        if !is_amount(self.amount) {
            return Err(invalid("invalid_amount"));
        }
        for terms in &self.instalments {
            check_terms(*terms)?;
        }
        if let Some(advance) = self.advance {
            payments::title(advance.title)?;
            advance_entry(advance, NaiveDate::MIN).check(self.currency)?;
        }
        let planned = self
            .instalments
            .iter()
            .map(|terms| terms.amount)
            .chain(self.advance.map(|advance| advance.amount))
            .fold(0_i64, i64::saturating_add);
        if planned > self.amount {
            return Err(conflict("over_unscheduled"));
        }
        Ok(())
    }
}

/// A project's name, for the sales pages that link to it.
///
/// # Errors
///
/// On a database error.
pub async fn name_of<C: ConnectionTrait>(db: &C, pid: Uuid) -> Result<Option<String>> {
    Ok(Model::find_by_pid(db, pid)
        .await?
        .map(|project| project.name))
}

/// The project's name as mail and documents show it: as staff typed it, or a store order's
/// in `language`.
///
/// # Errors
///
/// On a database error.
pub async fn shown_name<C: ConnectionTrait>(
    db: &C,
    project: &Model,
    language: Language,
) -> Result<String> {
    Ok(store_order(db, project.id).await?.map_or_else(
        || project.name.clone(),
        |order| store_order_label(&order.number, language),
    ))
}

/// The project, with the money lock of its organization taken.
///
/// # Errors
///
/// `not_found`, or on a database error.
pub async fn locked(txn: &DatabaseTransaction, pid: Uuid) -> Result<Model> {
    let project = Model::find_by_pid(txn, pid).await?.ok_or_else(not_found)?;
    billing_profiles::Model::lock(txn, project.organization_id).await?;
    projects::Entity::find_by_id(project.id)
        .one(txn)
        .await?
        .ok_or_else(not_found)
}

async fn replayed_project(
    txn: &DatabaseTransaction,
    new: &NewProject<'_>,
    key: Uuid,
) -> Result<Option<Uuid>> {
    let Some(project) = Model::find_by_request_key(txn, key).await? else {
        return Ok(None);
    };
    let client = organizations::Entity::find_by_id(project.organization_id)
        .one(txn)
        .await?
        .ok_or(ModelError::EntityNotFound)?;
    let same_client = match new.client {
        ClientRef::Existing(pid) => client.pid == pid,
        ClientRef::New { email, .. } => client.billing_email == Some(normalize_email(email)),
    };
    if same_client && project.currency == new.currency && project.initial_amount == new.amount {
        Ok(Some(project.pid))
    } else {
        Err(conflict("idempotency_mismatch"))
    }
}

async fn client(txn: &DatabaseTransaction, client: ClientRef<'_>) -> Result<organizations::Model> {
    match client {
        ClientRef::Existing(pid) => organizations::Model::find_by_pid(txn, pid)
            .await?
            .ok_or_else(not_found),
        ClientRef::New { name, email } => {
            let name = clean_name(name).ok_or_else(|| invalid("invalid_name"))?;
            let email = normalize_email(email);
            if !is_email(&email) {
                return Err(invalid("invalid_request"));
            }
            match organizations::Model::create_for_client(txn, &name, &email).await {
                Ok(organization) => Ok(organization),
                Err(ModelError::EntityAlreadyExists) => Err(coded_error(
                    StatusCode::CONFLICT,
                    "client_exists",
                    "client_exists",
                )),
                Err(err) => Err(err.into()),
            }
        }
    }
}

async fn record_event(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    project: &Model,
    action: &str,
    change: &str,
    amount: Option<i64>,
    reason: Option<String>,
) -> Result<()> {
    let mut event = actor.event(action, Some(project.organization_id));
    event.target = Some(if change.is_empty() {
        project.name.clone()
    } else {
        format!("{}; {change}", project.name)
    });
    event.currency = amount.map(|_| project.currency.clone());
    event.amount = amount;
    event.reason = reason;
    audit_logs::Model::record_staff(txn, event).await?;
    Ok(())
}

async fn insert_instalment(
    txn: &DatabaseTransaction,
    project: &Model,
    terms: Terms<'_>,
    request_key: Option<Uuid>,
    held_at: Option<DateTime<FixedOffset>>,
) -> Result<()> {
    instalments::ActiveModel {
        project_id: Set(project.id),
        title: Set(payments::title(terms.title)?.to_owned()),
        amount: Set(terms.amount),
        due_on: Set(terms.due),
        request_key: Set(request_key),
        held_at: Set(held_at),
        ..Default::default()
    }
    .insert(txn)
    .await?;
    Ok(())
}

async fn totals(txn: &DatabaseTransaction, project: &Model) -> Result<project_totals::Model> {
    Ok(project_totals::Entity::find_by_id(project.id)
        .one(txn)
        .await?
        .ok_or(ModelError::EntityNotFound)?)
}

/// Creates a project, with its client and advance when given, and answers its public id.
///
/// # Errors
///
/// `invalid_name`, `invalid_amount`, `invalid_currency`, `over_unscheduled`,
/// `client_exists`, `reference_required`, `reference_used`, `not_found` or
/// `idempotency_mismatch`.
pub async fn create(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    new: NewProject<'_>,
    key: Uuid,
) -> Result<Uuid> {
    new.check()?;
    if let Some(pid) = replayed_project(txn, &new, key).await? {
        return Ok(pid);
    }
    let organization = client(txn, new.client).await?;
    billing_profiles::Model::lock(txn, organization.id).await?;
    let settings = billing_settings::Model::get(txn).await?;
    // A client accepting a quotation by its link has no staff actor: the nil public id with
    // an empty name, as server tasks write.
    let (by_pid, by_name) = actor.staff.map_or((Uuid::nil(), String::new()), |person| {
        (person.pid, person.name.clone())
    });
    let project = ActiveModel {
        organization_id: Set(organization.id),
        name: Set(project_name(new.name)?.to_owned()),
        currency: Set(new.currency.to_owned()),
        initial_amount: Set(new.amount),
        tax_rate_bp: Set(new.tax_rate_bp.unwrap_or(settings.tax_rate_bp)),
        status: Set("ongoing".to_owned()),
        request_key: Set(key),
        by_pid: Set(by_pid),
        by_name: Set(by_name),
        ..Default::default()
    }
    .insert(txn)
    .await?;
    notices::record(
        txn,
        &project,
        Notice::Created {
            amount: project.initial_amount,
        },
    )
    .await?;
    if let Some(advance) = new.advance {
        let today = billing_settings::Model::today(txn).await?;
        payments::record_only(txn, actor, &project, advance_entry(advance, today)).await?;
    }
    for terms in new.instalments {
        insert_instalment(txn, &project, terms, None, None).await?;
    }
    record_event(
        txn,
        actor,
        &project,
        "project_created",
        &format!("tax {}", project.tax_rate_bp),
        Some(project.initial_amount),
        None,
    )
    .await?;
    settle(txn, organization.id).await?;
    Ok(project.pid)
}

/// # Errors
///
/// `invalid_name`, or `invalid_request` for a description that is too long.
pub async fn update_details(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    project: Model,
    name: &str,
    description: &str,
) -> Result<()> {
    let name = project_name(name)?;
    if description.chars().count() > DESCRIPTION_LIMIT {
        return Err(invalid("invalid_request"));
    }
    let mut row = project.into_active_model();
    row.name = Set(name.to_owned());
    row.description = Set(description.trim().to_owned());
    row.updated_at = Set(Utc::now().into());
    let project = row.update(txn).await?;
    record_event(txn, actor, &project, "project_updated", "", None, None).await
}

/// Refuses to change the bill of a store order, whose one instalment is what the order costs
/// (`store.md`). The order is cancelled or refunded in the store instead.
async fn refuse_store_order(txn: &DatabaseTransaction, project: &Model) -> Result<()> {
    if store_order(txn, project.id).await?.is_some() {
        return Err(conflict("store_order_bill"));
    }
    Ok(())
}

/// The store order paid through this project, if any.
pub(super) async fn store_order<C: ConnectionTrait>(
    db: &C,
    project_id: i64,
) -> Result<Option<store_orders::Model>> {
    Ok(store_orders::Entity::find()
        .filter(store_orders::Column::ProjectId.eq(project_id))
        .one(db)
        .await?)
}

/// Ends the bill of a store order that is cancelled, or refunded with its money returned:
/// nothing stays owed on the project, and it is completed.
///
/// An instalment nothing covers is removed; one still partly covered, whose other payments
/// were not returned, is cut to what covers it. Safe to repeat.
///
/// # Errors
///
/// On a database error.
pub async fn close_store_bill(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    project_id: i64,
) -> Result<()> {
    let project = projects::Entity::find_by_id(project_id)
        .one(txn)
        .await?
        .ok_or(ModelError::EntityNotFound)?;
    for instalment in instalments::Model::live_of(txn, vec![project.id]).await? {
        let covered = payment_allocations::Model::covered(txn, instalment.id)
            .await?
            .amount;
        if covered == 0 {
            take_off(txn, actor, &project, instalment).await?;
        } else if covered < instalment.amount {
            let change = format!(
                "cut {} to {}",
                label(
                    &project,
                    &instalment.title,
                    instalment.amount,
                    instalment.due_on
                ),
                major(covered, &project.currency)
            );
            let mut row = instalment.into_active_model();
            row.amount = Set(covered);
            row.updated_at = Set(Utc::now().into());
            row.update(txn).await?;
            instalments_changed(txn, actor, &project, &change, covered).await?;
        }
    }
    // The project total cannot drop to zero; what is pending counts as nothing instead (see
    // [`PENDING`]). Auto-pay is not run: this may be the middle of a reversal, whose money is
    // not back out of the balance yet.
    if project.status == "completed" {
        return Ok(());
    }
    write_status(txn, actor, project, "completed").await
}

/// Refuses to complete the project of a monthly service that still bills: the next bill
/// would be made on a completed project, which takes no online payment.
async fn refuse_running_service(txn: &DatabaseTransaction, project: &Model) -> Result<()> {
    let running = recurring_services::Entity::find()
        .filter(recurring_services::Column::ProjectId.eq(project.id))
        .filter(recurring_services::Column::Status.ne("ended"))
        .one(txn)
        .await?;
    if running.is_some() {
        return Err(conflict("service_project"));
    }
    Ok(())
}

/// # Errors
///
/// `invalid_request` for an unknown status, `service_project` to complete the project of a
/// monthly service that has not ended, or `store_order_bill` to reopen the project of a
/// cancelled or refunded store order.
pub async fn set_status(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    project: Model,
    status: &str,
) -> Result<()> {
    if !STATUSES.contains(&status) {
        return Err(invalid("invalid_request"));
    }
    if project.status == status {
        return Ok(());
    }
    if status == "completed" {
        refuse_running_service(txn, &project).await?;
    }
    if project.status == "completed"
        && store_order(txn, project.id)
            .await?
            .is_some_and(|order| order.status != "open")
    {
        return Err(conflict("store_order_bill"));
    }
    let (held, organization_id) = (project.status == "on_hold", project.organization_id);
    write_status(txn, actor, project, status).await?;
    if held {
        settle(txn, organization_id).await?;
    }
    Ok(())
}

/// Writes a project's new status with its audit row, and nothing else.
async fn write_status(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    project: Model,
    status: &str,
) -> Result<()> {
    let change = format!("{}>{status}", project.status);
    let mut row = project.into_active_model();
    row.status = Set(status.to_owned());
    row.updated_at = Set(Utc::now().into());
    let project = row.update(txn).await?;
    record_event(
        txn,
        actor,
        &project,
        "project_status_changed",
        &change,
        None,
        None,
    )
    .await
}

/// Adds to or takes from the agreed amount; the first amount stays as it was.
///
/// # Errors
///
/// `store_order_bill`, `invalid_amount`, `below_paid`, `below_scheduled` or
/// `idempotency_mismatch`.
pub async fn change_amount(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    project: &Model,
    delta: i64,
    reason: &str,
    key: Uuid,
) -> Result<()> {
    refuse_store_order(txn, project).await?;
    if let Some(change) = project_changes::Model::find_by_request_key(txn, key).await? {
        return if change.project_id == project.id && change.delta == delta {
            Ok(())
        } else {
            Err(conflict("idempotency_mismatch"))
        };
    }
    let totals = totals(txn, project).await?;
    let total = totals.total.saturating_add(delta);
    if delta == 0 || delta.unsigned_abs() > MAX_OPERATION.unsigned_abs() || !is_amount(total) {
        return Err(invalid("invalid_amount"));
    }
    if total < totals.paid {
        return Err(conflict("below_paid"));
    }
    if total < totals.scheduled {
        return Err(conflict("below_scheduled"));
    }
    let person = actor.staff.ok_or_else(not_found)?;
    project_changes::ActiveModel {
        project_id: Set(project.id),
        delta: Set(delta),
        reason: Set(reason.to_owned()),
        request_key: Set(key),
        by_pid: Set(person.pid),
        by_name: Set(person.name.clone()),
        ..Default::default()
    }
    .insert(txn)
    .await?;
    notices::record(
        txn,
        project,
        Notice::AmountChanged {
            from: totals.total,
            to: total,
        },
    )
    .await?;
    record_event(
        txn,
        actor,
        project,
        "amount_changed",
        "",
        Some(delta),
        Some(reason.to_owned()),
    )
    .await
}

async fn replayed_instalment(
    txn: &DatabaseTransaction,
    project: &Model,
    amount: i64,
    key: Uuid,
) -> Result<bool> {
    match instalments::Model::find_by_request_key(txn, key).await? {
        None => Ok(false),
        Some(row) if row.project_id == project.id && row.amount == amount => Ok(true),
        Some(_) => Err(conflict("idempotency_mismatch")),
    }
}

async fn open_instalment(
    txn: &DatabaseTransaction,
    project: &Model,
    pid: Uuid,
) -> Result<(instalments::Model, Covered)> {
    let instalment = instalments::Model::find_live(txn, project.id, pid)
        .await?
        .ok_or_else(not_found)?;
    let covered = payment_allocations::Model::covered(txn, instalment.id).await?;
    if covered.amount >= instalment.amount {
        return Err(conflict("already_paid"));
    }
    Ok((instalment, covered))
}

async fn instalments_changed(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    project: &Model,
    change: &str,
    amount: i64,
) -> Result<()> {
    record_event(
        txn,
        actor,
        project,
        "instalments_changed",
        change,
        Some(amount),
        None,
    )
    .await
}

fn label(project: &Model, title: &str, amount: i64, due: Option<NaiveDate>) -> String {
    let due = due.map_or_else(|| "-".to_owned(), |day| day.to_string());
    let currency = &project.currency;
    format!("{title} {currency} {} {due}", major(amount, currency))
}

/// # Errors
///
/// `store_order_bill`, `invalid_amount`, `over_unscheduled` or `idempotency_mismatch`.
pub async fn add_instalment(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    project: &Model,
    terms: Terms<'_>,
    key: Uuid,
) -> Result<()> {
    refuse_store_order(txn, project).await?;
    check_terms(terms)?;
    if replayed_instalment(txn, project, terms.amount, key).await? {
        return Ok(());
    }
    let totals = totals(txn, project).await?;
    if terms.amount > totals.total - totals.scheduled {
        return Err(conflict("over_unscheduled"));
    }
    insert_instalment(txn, project, terms, Some(key), None).await?;
    let change = format!(
        "added {}",
        label(project, terms.title.trim(), terms.amount, terms.due)
    );
    instalments_changed(txn, actor, project, &change, terms.amount).await?;
    settle(txn, project.organization_id).await
}

/// # Errors
///
/// `store_order_bill`, `invalid_amount`, `already_paid`, `below_paid`, `over_unscheduled` or
/// `not_found`.
pub async fn edit_instalment(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    project: &Model,
    pid: Uuid,
    terms: Terms<'_>,
) -> Result<()> {
    refuse_store_order(txn, project).await?;
    check_terms(terms)?;
    let (instalment, covered) = open_instalment(txn, project, pid).await?;
    if terms.amount < covered.amount {
        return Err(conflict("below_paid"));
    }
    let totals = totals(txn, project).await?;
    if terms.amount - instalment.amount > totals.total - totals.scheduled {
        return Err(conflict("over_unscheduled"));
    }
    let title = payments::title(terms.title)?;
    let change = format!(
        "{}>{}",
        label(
            project,
            &instalment.title,
            instalment.amount,
            instalment.due_on
        ),
        label(project, title, terms.amount, terms.due)
    );
    let mut row = instalment.into_active_model();
    row.title = Set(title.to_owned());
    row.amount = Set(terms.amount);
    row.due_on = Set(terms.due);
    row.updated_at = Set(Utc::now().into());
    row.update(txn).await?;
    instalments_changed(txn, actor, project, &change, terms.amount).await?;
    settle(txn, project.organization_id).await
}

/// Moves `part` of an instalment into a new one, so the schedule adds up as before.
///
/// # Errors
///
/// `store_order_bill`, `invalid_amount`, `already_paid`, `below_paid`, `not_found` or
/// `idempotency_mismatch`.
pub async fn split_instalment(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    project: &Model,
    pid: Uuid,
    part: Terms<'_>,
    key: Uuid,
) -> Result<()> {
    refuse_store_order(txn, project).await?;
    check_terms(part)?;
    if replayed_instalment(txn, project, part.amount, key).await? {
        return Ok(());
    }
    let (instalment, covered) = open_instalment(txn, project, pid).await?;
    let left = instalment.amount - part.amount;
    if left <= 0 {
        return Err(invalid("invalid_amount"));
    }
    if left < covered.amount {
        return Err(conflict("below_paid"));
    }
    let change = format!(
        "split {} into {} {} and {}",
        label(
            project,
            &instalment.title,
            instalment.amount,
            instalment.due_on
        ),
        project.currency,
        major(left, &project.currency),
        label(project, part.title.trim(), part.amount, part.due)
    );
    let held_at = instalment.held_at;
    let mut row = instalment.into_active_model();
    row.amount = Set(left);
    row.updated_at = Set(Utc::now().into());
    row.update(txn).await?;
    insert_instalment(txn, project, part, Some(key), held_at).await?;
    instalments_changed(txn, actor, project, &change, part.amount).await?;
    settle(txn, project.organization_id).await
}

/// # Errors
///
/// `store_order_bill`, `already_paid`, `below_paid` or `not_found`.
pub async fn remove_instalment(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    project: &Model,
    pid: Uuid,
) -> Result<()> {
    refuse_store_order(txn, project).await?;
    let (instalment, covered) = open_instalment(txn, project, pid).await?;
    if covered.amount > 0 {
        return Err(conflict("below_paid"));
    }
    take_off(txn, actor, project, instalment).await
}

/// Takes an instalment nothing covers off the schedule.
async fn take_off(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    project: &Model,
    instalment: instalments::Model,
) -> Result<()> {
    let amount = instalment.amount;
    let change = format!(
        "removed {}",
        label(project, &instalment.title, amount, instalment.due_on)
    );
    let mut row = instalment.into_active_model();
    row.removed_at = Set(Some(Utc::now().into()));
    row.updated_at = Set(Utc::now().into());
    row.update(txn).await?;
    instalments_changed(txn, actor, project, &change, amount).await
}

/// Lets auto-pay collect a bill that a reversal held, starting now.
///
/// # Errors
///
/// `already_paid` or `not_found`.
pub async fn release_instalment(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    project: &Model,
    pid: Uuid,
) -> Result<()> {
    let (instalment, _) = open_instalment(txn, project, pid).await?;
    if instalment.held_at.is_none() {
        return Ok(());
    }
    let change = format!("released {}", instalment.title);
    let amount = instalment.amount;
    let mut row = instalment.into_active_model();
    row.held_at = Set(None);
    row.updated_at = Set(Utc::now().into());
    row.update(txn).await?;
    instalments_changed(txn, actor, project, &change, amount).await?;
    settle(txn, project.organization_id).await
}
