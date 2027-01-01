//! Recurring services, such as the monthly SEO service. See `docs/specs/seo-service.md`.
//!
//! A service bills a client organization a monthly amount. Each month's bill is an
//! instalment of one project the service owns (created with the first bill), so a bill is
//! paid like any instalment: from the balance by auto-pay, through Razorpay, by a reported
//! bank transfer or a payment staff record. `service_bills` holds one row per service and
//! month, so a month is never billed twice; the daily job also bills months it missed.

use std::collections::HashMap;

use chrono::{Datelike, Months, NaiveDate, Utc};
use loco_rs::prelude::*;
use sea_orm::{ActiveValue::Set, DatabaseTransaction, QueryOrder, QuerySelect};
use uuid::Uuid;

use super::{
    conflict, invalid,
    notices::{self, Notice},
    payments, projects as project_commands, settle, Actor,
};
use crate::models::{
    _entities::{hosting_bills, project_changes, recurring_services, service_bills},
    audit_logs, billing_profiles, billing_settings, instalments, organizations,
    payment_allocations, projects,
};
use crate::{
    money::{gross, is_amount, minor_digits},
    pdf::labels::Language,
    staff_access::not_found,
};

pub use recurring_services::Model as Service;

pub const STATUSES: [&str; 3] = ["active", "paused", "ended"];
/// A bill is due this many days after it is made (legacy rule).
pub const DUE_DAYS: i16 = 7;
/// The earliest start date accepted, counted back from today, so that a new service never
/// back-bills more than one month.
const EARLIEST_START_DAYS: i64 = 31;
/// The latest start date accepted, counted ahead from today.
const LATEST_START_DAYS: i64 = 366;

/// The first day of `day`'s month that falls on the billing day and is not before `from`.
#[must_use]
pub fn bill_day_from(billing_day: i16, from: NaiveDate) -> NaiveDate {
    let day = u32::try_from(billing_day.clamp(1, 28)).unwrap_or(1);
    let this_month = from.with_day(day).unwrap_or(from);
    if this_month >= from {
        this_month
    } else {
        this_month
            .checked_add_months(Months::new(1))
            .unwrap_or(this_month)
    }
}

/// The first day of the month `day` falls in.
#[must_use]
pub fn period_of(day: NaiveDate) -> NaiveDate {
    day.with_day(1).unwrap_or(day)
}

fn service_name(name: &str) -> Result<&str> {
    let name = name.trim();
    if (2..=150).contains(&name.chars().count()) && !name.contains(['<', '>']) {
        Ok(name)
    } else {
        Err(invalid("invalid_name"))
    }
}

fn billing_day(day: i16) -> Result<i16> {
    if (1..=28).contains(&day) {
        Ok(day)
    } else {
        Err(invalid("invalid_request"))
    }
}

fn monthly_amount(amount: i64) -> Result<i64> {
    if is_amount(amount) {
        Ok(amount)
    } else {
        Err(invalid("invalid_amount"))
    }
}

pub struct NewService<'a> {
    pub client: Uuid,
    pub name: &'a str,
    pub currency: &'a str,
    pub monthly_amount: i64,
    pub starts_on: NaiveDate,
    pub billing_day: i16,
}

pub struct Edit<'a> {
    pub name: &'a str,
    pub monthly_amount: i64,
    pub billing_day: i16,
    /// Also re-price the latest bill when nothing of it is paid yet.
    pub apply_to_open_bill: bool,
}

async fn event(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    service: &Service,
    action: &str,
    change: &str,
    amount: Option<i64>,
) -> Result<()> {
    let mut event = actor.event(action, Some(service.organization_id));
    event.target = Some(if change.is_empty() {
        service.name.clone()
    } else {
        format!("{}; {change}", service.name)
    });
    event.currency = amount.map(|_| service.currency.clone());
    event.amount = amount;
    audit_logs::Model::record_staff(txn, event).await?;
    Ok(())
}

/// A service by its public id, its row locked.
///
/// # Errors
///
/// `not_found`, or on a database error.
pub async fn locked(txn: &DatabaseTransaction, pid: Uuid) -> Result<Service> {
    let service = recurring_services::Entity::find()
        .filter(recurring_services::Column::Pid.eq(pid))
        .one(txn)
        .await?
        .ok_or_else(not_found)?;
    billing_profiles::Model::lock(txn, service.organization_id).await?;
    recurring_services::Entity::find_by_id(service.id)
        .lock_exclusive()
        .one(txn)
        .await?
        .ok_or_else(not_found)
}

/// Creates a service and answers its public id. Its first bill is made by the daily job
/// on or after the first billing day from the start date.
///
/// # Errors
///
/// `invalid_name`, `invalid_amount`, `invalid_currency`, `invalid_date`,
/// `invalid_request`, `not_found` or `idempotency_mismatch`.
pub async fn create(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    new: NewService<'_>,
    key: Uuid,
) -> Result<Uuid> {
    let name = service_name(new.name)?;
    let amount = monthly_amount(new.monthly_amount)?;
    let day = billing_day(new.billing_day)?;
    if minor_digits(new.currency).is_none() {
        return Err(invalid("invalid_currency"));
    }
    let organization = organizations::Model::find_by_pid(txn, new.client)
        .await?
        .ok_or_else(not_found)?;
    if let Some(found) = recurring_services::Entity::find()
        .filter(recurring_services::Column::RequestKey.eq(key))
        .one(txn)
        .await?
    {
        let same_client = found.organization_id == organization.id;
        let same = same_client && found.currency == new.currency && found.monthly_amount == amount;
        return if same {
            Ok(found.pid)
        } else {
            Err(conflict("idempotency_mismatch"))
        };
    }
    let today = billing_settings::Model::today(txn).await?;
    let earliest = today - chrono::Duration::days(EARLIEST_START_DAYS);
    let latest = today + chrono::Duration::days(LATEST_START_DAYS);
    if new.starts_on < earliest || new.starts_on > latest {
        return Err(invalid("invalid_date"));
    }
    let person = actor.staff.ok_or_else(not_found)?;
    let service = recurring_services::ActiveModel {
        organization_id: Set(organization.id),
        name: Set(name.to_owned()),
        currency: Set(new.currency.to_owned()),
        monthly_amount: Set(amount),
        starts_on: Set(new.starts_on),
        billing_day: Set(day),
        due_days: Set(DUE_DAYS),
        next_bill_on: Set(bill_day_from(day, new.starts_on)),
        status: Set("active".to_owned()),
        request_key: Set(key),
        by_pid: Set(person.pid),
        by_name: Set(person.name.clone()),
        ..Default::default()
    }
    .insert(txn)
    .await?;
    event(
        txn,
        actor,
        &service,
        "service_created",
        &format!("day {day}"),
        Some(amount),
    )
    .await?;
    Ok(service.pid)
}

async fn latest_bill(
    txn: &DatabaseTransaction,
    service: &Service,
) -> Result<Option<service_bills::Model>> {
    Ok(service_bills::Entity::find()
        .filter(service_bills::Column::ServiceId.eq(service.id))
        .order_by_desc(service_bills::Column::Period)
        .one(txn)
        .await?)
}

async fn billed(txn: &DatabaseTransaction, service: &Service, period: NaiveDate) -> Result<bool> {
    Ok(service_bills::Entity::find()
        .filter(service_bills::Column::ServiceId.eq(service.id))
        .filter(service_bills::Column::Period.eq(period))
        .one(txn)
        .await?
        .is_some())
}

/// Re-prices the latest bill when nothing of it is paid, through the project commands,
/// so its project total, notices and audit follow the usual rules.
async fn reprice_open_bill(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    service: &Service,
    amount: i64,
) -> Result<()> {
    let (Some(bill), Some(project_id)) = (latest_bill(txn, service).await?, service.project_id)
    else {
        return Ok(());
    };
    let Some(instalment) = instalments::Entity::find_by_id(bill.instalment_id)
        .one(txn)
        .await?
        .filter(|row| row.removed_at.is_none())
    else {
        return Ok(());
    };
    let covered = payment_allocations::Model::covered(txn, instalment.id).await?;
    if covered.amount > 0 {
        return Err(conflict("already_paid"));
    }
    let delta = amount - instalment.amount;
    if delta == 0 {
        return Ok(());
    }
    let project = project_commands::locked(
        txn,
        projects::Entity::find_by_id(project_id)
            .one(txn)
            .await?
            .ok_or_else(not_found)?
            .pid,
    )
    .await?;
    let terms = project_commands::Terms {
        title: &instalment.title,
        amount,
        due: instalment.due_on,
    };
    let reason = format!("Monthly amount of {} changed", service.name);
    if delta > 0 {
        project_commands::change_amount(txn, actor, &project, delta, &reason, Uuid::new_v4())
            .await?;
        project_commands::edit_instalment(txn, actor, &project, instalment.pid, terms).await?;
    } else {
        project_commands::edit_instalment(txn, actor, &project, instalment.pid, terms).await?;
        project_commands::change_amount(txn, actor, &project, delta, &reason, Uuid::new_v4())
            .await?;
    }
    Ok(())
}

/// Changes the name, monthly amount and billing day. Months already billed keep their
/// amount unless `apply_to_open_bill` re-prices the latest bill that nothing has paid.
///
/// # Errors
///
/// `invalid_name`, `invalid_amount`, `invalid_request`, `already_paid` (the latest bill is
/// partly paid), `service_ended`.
pub async fn update(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    service: Service,
    edit: Edit<'_>,
) -> Result<()> {
    let name = service_name(edit.name)?.to_owned();
    let amount = monthly_amount(edit.monthly_amount)?;
    let day = billing_day(edit.billing_day)?;
    if service.status == "ended" {
        return Err(conflict("service_ended"));
    }
    if edit.apply_to_open_bill {
        reprice_open_bill(txn, actor, &service, amount).await?;
    }
    let mut next = service.next_bill_on;
    if day != service.billing_day {
        let candidate = bill_day_from(day, period_of(service.next_bill_on));
        next = if billed(txn, &service, period_of(candidate)).await? {
            bill_day_from(day, period_of(candidate) + Months::new(1))
        } else {
            candidate
        };
        next = next.max(bill_day_from(day, service.starts_on));
    }
    let change = format!(
        "{} {}>{} day {}>{}",
        service.currency, service.monthly_amount, amount, service.billing_day, day
    );
    let mut row = service.into_active_model();
    row.name = Set(name);
    row.monthly_amount = Set(amount);
    row.billing_day = Set(day);
    row.next_bill_on = Set(next);
    row.updated_at = Set(Utc::now().into());
    let service = row.update(txn).await?;
    event(
        txn,
        actor,
        &service,
        "service_updated",
        &change,
        Some(amount),
    )
    .await
}

/// Pauses, resumes or ends a service. Months whose billing day falls while it is paused
/// are not billed. Ending is final; bills already made stay owed.
///
/// # Errors
///
/// `invalid_request` for an unknown status, `service_ended` once ended.
pub async fn set_status(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    service: Service,
    status: &str,
) -> Result<()> {
    if !STATUSES.contains(&status) {
        return Err(invalid("invalid_request"));
    }
    if service.status == status {
        return Ok(());
    }
    if service.status == "ended" {
        return Err(conflict("service_ended"));
    }
    let today = billing_settings::Model::today(txn).await?;
    let was = service.status.clone();
    let mut row = service.clone().into_active_model();
    row.status = Set(status.to_owned());
    row.updated_at = Set(Utc::now().into());
    match status {
        "ended" => row.ended_on = Set(Some(today)),
        "active" => {
            // Skips the months that passed while paused.
            let next = service
                .next_bill_on
                .max(bill_day_from(service.billing_day, today));
            let next = if service.next_bill_on < today {
                next
            } else {
                service.next_bill_on
            };
            row.next_bill_on = Set(next);
        }
        _ => {}
    }
    let service = row.update(txn).await?;
    event(
        txn,
        actor,
        &service,
        "service_status_changed",
        &format!("{was}>{status}"),
        None,
    )
    .await?;
    if status == "active" {
        bill_due(txn, &service, today).await?;
    }
    Ok(())
}

/// Removes a service that has never been billed.
///
/// # Errors
///
/// `service_billed` once a bill exists.
pub async fn delete(txn: &DatabaseTransaction, actor: Actor<'_>, service: Service) -> Result<()> {
    if service.project_id.is_some() || latest_bill(txn, &service).await?.is_some() {
        return Err(conflict("service_billed"));
    }
    event(txn, actor, &service, "service_deleted", "", None).await?;
    recurring_services::Entity::delete_by_id(service.id)
        .exec(txn)
        .await?;
    Ok(())
}

/// A bill's month as stored in its title and given next to it by the API: `2027-01`.
#[must_use]
pub fn month_key(period: NaiveDate) -> String {
    period.format("%Y-%m").to_string()
}

/// Starts the reason of the amount change that makes room for a month's bill.
const BILL_REASON: &str = "Bill for ";

/// The month (`2027-01`) of the bill the server changed a project's amount for. A change by
/// staff has none, whatever its reason says.
#[must_use]
pub fn changed_for(change: &project_changes::Model) -> Option<String> {
    let month = change
        .reason
        .strip_prefix(BILL_REASON)
        .filter(|_| change.by_pid.is_nil())?;
    NaiveDate::parse_from_str(&format!("{month}-01"), "%Y-%m-%d")
        .ok()
        .map(month_key)
}

/// The month each service or hosting bill among `instalment_ids` is for.
///
/// # Errors
///
/// On a database error.
pub async fn bill_periods<C: ConnectionTrait>(
    db: &C,
    instalment_ids: Vec<i64>,
) -> Result<HashMap<i64, NaiveDate>> {
    if instalment_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let mut periods: HashMap<i64, NaiveDate> = service_bills::Entity::find()
        .filter(service_bills::Column::InstalmentId.eq_any(instalment_ids.clone()))
        .all(db)
        .await?
        .into_iter()
        .map(|bill| (bill.instalment_id, bill.period))
        .collect();
    let hosting = hosting_bills::Entity::find()
        .filter(hosting_bills::Column::InstalmentId.eq_any(instalment_ids))
        .all(db)
        .await?;
    for bill in hosting {
        let month = u32::try_from(bill.month).unwrap_or(1);
        if let Some(first) = NaiveDate::from_ymd_opt(i32::from(bill.year), month, 1) {
            periods.insert(bill.instalment_id, first);
        }
    }
    Ok(periods)
}

/// A service bill's title as people read it, with its month written out in `language`.
///
/// The stored, language-neutral `Monthly SEO 2027-01` becomes `Monthly SEO January 2027`.
/// Any other title, and a bill whose title staff changed, is kept as it is.
#[must_use]
pub fn shown_title(title: &str, period: Option<NaiveDate>, language: Language) -> String {
    period
        .and_then(|period| {
            let name = title.strip_suffix(&month_key(period))?.strip_suffix(' ')?;
            Some(format!("{name} {}", language.mail_month(period)))
        })
        .unwrap_or_else(|| title.to_owned())
}

/// The instalment title of a month's bill, such as `Monthly SEO 2027-01`. Stored without a
/// language; [`shown_title`] writes the month out for people.
fn bill_title(service: &Service, period: NaiveDate) -> String {
    let month = month_key(period);
    let room = 120 - month.chars().count() - 1;
    let name: String = service.name.chars().take(room).collect();
    format!("{} {month}", name.trim())
}

/// Makes one month's bill. Answers the service as it stands after.
async fn bill_one(
    txn: &DatabaseTransaction,
    service: Service,
    bill_on: NaiveDate,
) -> Result<Service> {
    let period = period_of(bill_on);
    let amount = service.monthly_amount;
    let (project, service) = if let Some(project_id) = service.project_id {
        let project = projects::Entity::find_by_id(project_id)
            .one(txn)
            .await?
            .ok_or(ModelError::EntityNotFound)?;
        project_changes::ActiveModel {
            project_id: Set(project.id),
            delta: Set(amount),
            reason: Set(format!("{BILL_REASON}{}", month_key(period))),
            request_key: Set(Uuid::new_v4()),
            by_pid: Set(Uuid::nil()),
            by_name: Set(String::new()),
            ..Default::default()
        }
        .insert(txn)
        .await?;
        (project, service)
    } else {
        let settings = billing_settings::Model::get(txn).await?;
        let project = projects::ActiveModel {
            organization_id: Set(service.organization_id),
            name: Set(service.name.clone()),
            currency: Set(service.currency.clone()),
            initial_amount: Set(amount),
            tax_rate_bp: Set(settings.tax_rate_bp),
            status: Set("ongoing".to_owned()),
            request_key: Set(Uuid::new_v4()),
            by_pid: Set(Uuid::nil()),
            by_name: Set(String::new()),
            ..Default::default()
        }
        .insert(txn)
        .await?;
        let mut row = service.into_active_model();
        row.project_id = Set(Some(project.id));
        let service = row.update(txn).await?;
        (project, service)
    };
    let due_on = bill_on + chrono::Duration::days(i64::from(service.due_days));
    let title = bill_title(&service, period);
    let instalment = instalments::ActiveModel {
        project_id: Set(project.id),
        title: Set(payments::title(&title)?.to_owned()),
        amount: Set(amount),
        due_on: Set(Some(due_on)),
        ..Default::default()
    }
    .insert(txn)
    .await?;
    service_bills::ActiveModel {
        service_id: Set(service.id),
        period: Set(period),
        bill_on: Set(bill_on),
        instalment_id: Set(instalment.id),
        ..Default::default()
    }
    .insert(txn)
    .await?;
    notices::record(
        txn,
        &project,
        Notice::ServiceBill {
            amount: gross(amount, project.tax_rate_bp),
            due_on,
        },
    )
    .await?;
    event(
        txn,
        Actor::default(),
        &service,
        "service_billed",
        &period.format("%Y-%m").to_string(),
        Some(amount),
    )
    .await?;
    Ok(service)
}

/// Makes every bill of the service that is due by `today`, once per month, then lets
/// auto-pay collect what is due. Answers how many bills were made. Safe to repeat.
///
/// # Errors
///
/// On a database error.
pub async fn bill_due(
    txn: &DatabaseTransaction,
    service: &Service,
    today: NaiveDate,
) -> Result<usize> {
    billing_profiles::Model::lock(txn, service.organization_id).await?;
    let mut service = recurring_services::Entity::find_by_id(service.id)
        .lock_exclusive()
        .one(txn)
        .await?
        .ok_or(ModelError::EntityNotFound)?;
    let mut made = 0;
    while service.status == "active" && service.next_bill_on <= today {
        let bill_on = service.next_bill_on;
        if !billed(txn, &service, period_of(bill_on)).await? {
            service = bill_one(txn, service, bill_on).await?;
            made += 1;
        }
        let next = bill_day_from(service.billing_day, period_of(bill_on) + Months::new(1));
        let mut row = service.into_active_model();
        row.next_bill_on = Set(next);
        row.updated_at = Set(Utc::now().into());
        service = row.update(txn).await?;
    }
    if made > 0 {
        settle(txn, service.organization_id).await?;
    }
    Ok(made)
}

/// Bills every active service that is due, one transaction each, so that one failure does
/// not hold back the others. Answers how many services failed.
///
/// # Errors
///
/// When the due list cannot be read.
pub async fn bill_all(db: &DatabaseConnection) -> Result<usize> {
    let today = billing_settings::Model::today(db).await?;
    let due = recurring_services::Entity::find()
        .filter(recurring_services::Column::Status.eq("active"))
        .filter(recurring_services::Column::NextBillOn.lte(today))
        .order_by_asc(recurring_services::Column::Id)
        .all(db)
        .await?;
    let mut failed = 0;
    for service in due {
        let made = async {
            let txn = db.begin().await?;
            bill_due(&txn, &service, today).await?;
            txn.commit().await?;
            Ok::<_, Error>(())
        };
        if let Err(err) = made.await {
            tracing::error!(error = %err, service = %service.pid, "a service was not billed");
            failed += 1;
        }
    }
    Ok(failed)
}

/// The daily job: bills every service that is due and hands over the bill mails.
///
/// # Errors
///
/// When the due list cannot be read, or any service failed; the next run bills it.
pub async fn run(ctx: &AppContext) -> Result<()> {
    notices::sending(ctx, async {
        let failed = bill_all(&ctx.db).await?;
        if failed == 0 {
            Ok(())
        } else {
            Err(Error::Message(format!(
                "billing failed for {failed} service(s)"
            )))
        }
    })
    .await
}

/// The month a service bill notice is for: the bill of the project's service that is due
/// on `due_on`, else the month of `due_on`.
///
/// # Errors
///
/// On a database error.
pub async fn period_of_notice<C: ConnectionTrait>(
    db: &C,
    project: &projects::Model,
    due_on: NaiveDate,
) -> Result<NaiveDate> {
    let Some(service) = recurring_services::Entity::find()
        .filter(recurring_services::Column::ProjectId.eq(project.id))
        .one(db)
        .await?
    else {
        return Ok(period_of(due_on));
    };
    let bill_on = due_on - chrono::Duration::days(i64::from(service.due_days));
    Ok(service_bills::Entity::find()
        .filter(service_bills::Column::ServiceId.eq(service.id))
        .filter(service_bills::Column::BillOn.eq(bill_on))
        .one(db)
        .await?
        .map_or_else(|| period_of(bill_on), |bill| bill.period))
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;

    use super::{bill_day_from, period_of};
    use crate::pdf::labels::Language;

    fn day(text: &str) -> NaiveDate {
        NaiveDate::parse_from_str(text, "%Y-%m-%d").unwrap()
    }

    #[test]
    fn the_billing_day_on_or_after_a_date() {
        assert_eq!(bill_day_from(10, day("2027-01-05")), day("2027-01-10"));
        assert_eq!(bill_day_from(10, day("2027-01-10")), day("2027-01-10"));
        assert_eq!(bill_day_from(10, day("2027-01-11")), day("2027-02-10"));
        assert_eq!(bill_day_from(28, day("2027-12-29")), day("2028-01-28"));
        assert_eq!(bill_day_from(1, day("2027-02-01")), day("2027-02-01"));
    }

    #[test]
    fn a_bill_title_shows_its_month_in_the_language() {
        let period = Some(day("2026-12-01"));
        assert_eq!(
            super::shown_title("Monthly SEO 2026-12", period, Language::En),
            "Monthly SEO December 2026"
        );
        assert_ne!(
            super::shown_title("Monthly SEO 2026-12", period, Language::Ar),
            "Monthly SEO 2026-12"
        );
        assert!(
            super::shown_title("Monthly SEO 2026-12", period, Language::Hi)
                .starts_with("Monthly SEO ")
        );
        // Edited by staff, or not a bill: kept as it is.
        assert_eq!(
            super::shown_title("SEO for December", period, Language::En),
            "SEO for December"
        );
        assert_eq!(
            super::shown_title("Monthly SEO 2026-12", None, Language::En),
            "Monthly SEO 2026-12"
        );
        assert_eq!(
            super::shown_title("Monthly SEO2026-12", period, Language::En),
            "Monthly SEO2026-12"
        );
    }

    #[test]
    fn a_period_is_its_month() {
        assert_eq!(period_of(day("2027-03-17")), day("2027-03-01"));
    }
}
