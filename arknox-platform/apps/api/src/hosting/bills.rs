//! Hosting bills. See `docs/specs/hosting.md`.
//!
//! The monitor owns the invoices. Each finished month it lists as `unpaid` becomes an
//! instalment of the site's project, so it is paid like any instalment. When that instalment is
//! paid, a `hosting.mark_paid` job tells the monitor, and a daily reconcile lists what differs.

use std::collections::{BTreeMap, HashSet};

use chrono::{Datelike, Months, NaiveDate, Utc};
use loco_rs::prelude::*;
use sea_orm::{ActiveValue::Set, DatabaseTransaction, QueryOrder};
use serde_json::json;
use uuid::Uuid;

use super::{
    sites::{self, Site},
    usd_minor, Failure, InvoiceLine, InvoiceState,
};
use crate::{
    billing::{
        notices::{self, Notice},
        payments, settle, Actor,
    },
    jobs::{self, Kind, NewJob},
    models::{
        _entities::{hosting_bills, hosting_sites, project_changes},
        audit_logs, billing_profiles, billing_settings,
        exchange_rates::{self, FreshRate},
        instalments, payment_allocations, projects,
    },
    money::{gross, is_amount, minor_digits, Rate},
    staff_access,
};

pub use hosting_bills::Model as Bill;

/// Days of the next month a bill may be paid in before the monitor stops the site.
pub const GRACE_DAYS: i64 = 5;
const TITLE_LIMIT: usize = 120;
const REASON: &str = "Bill for ";
const USD_MICROS: i64 = 1_000_000;

/// A month the monitor lists as unpaid that has no bill here yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Due {
    pub year: i32,
    pub month: u32,
    pub usd_minor: i64,
}

impl Due {
    fn first_day(self) -> Option<NaiveDate> {
        NaiveDate::from_ymd_opt(self.year, self.month, 1)
    }
}

/// The months of `lines` to bill: finished, unpaid on the monitor, from the site's first
/// billable month on, not billed yet, with a total that is a sane positive amount. Oldest first,
/// each month once.
#[must_use]
pub fn due_months(
    lines: &[InvoiceLine],
    billed: &HashSet<(i32, u32)>,
    billing_from: NaiveDate,
    today: NaiveDate,
) -> Vec<Due> {
    let this_month = today.with_day(1).unwrap_or(today);
    let mut seen = HashSet::new();
    let mut due: Vec<Due> = lines
        .iter()
        .filter(|line| line.status == InvoiceState::Unpaid)
        .filter_map(|line| {
            let key = (line.period.year, line.period.month);
            let first = NaiveDate::from_ymd_opt(key.0, key.1, 1)?;
            let usd = usd_minor(line.total_usd.0).filter(|usd| is_amount(*usd))?;
            let billable = first >= billing_from && first < this_month && !billed.contains(&key);
            (billable && seen.insert(key)).then_some(Due {
                year: key.0,
                month: key.1,
                usd_minor: usd,
            })
        })
        .collect();
    due.sort_by_key(|due| (due.year, due.month));
    due
}

/// The last day a month's bill is due: the end of the grace days of the month after it, or
/// `today` when that has passed.
#[must_use]
pub fn due_on(period: NaiveDate, today: NaiveDate) -> NaiveDate {
    let next = period.checked_add_months(Months::new(1)).unwrap_or(period);
    (next + chrono::Duration::days(GRACE_DAYS - 1)).max(today)
}

/// A bill's month as written in its title and project change: `2027-01`.
#[must_use]
pub fn month_key(year: i32, month: u32) -> String {
    format!("{year:04}-{month:02}")
}

fn bill_title(site: &Site, year: i32, month: u32) -> String {
    let key = month_key(year, month);
    let room = TITLE_LIMIT - key.chars().count() - 1;
    let name: String = site.name.chars().take(room).collect();
    format!("{} {key}", name.trim())
}

/// How a month's USD total was turned into the site's currency.
#[derive(Debug, Clone)]
pub struct Quote {
    pub rate_micros: i64,
    pub source: String,
    pub rated_at: chrono::DateTime<chrono::FixedOffset>,
}

impl Quote {
    fn usd() -> Self {
        Self {
            rate_micros: USD_MICROS,
            source: "usd".to_owned(),
            rated_at: Utc::now().fixed_offset(),
        }
    }

    fn of(rate: &FreshRate) -> Self {
        Self {
            rate_micros: rate.rate.micros(),
            source: rate.source.clone(),
            rated_at: rate.rated_at,
        }
    }

    /// The amount in the site's currency, in minor units, before tax.
    #[must_use]
    pub fn convert(&self, usd_minor: i64, currency: &str) -> Option<i64> {
        let digits = minor_digits(currency)?;
        let amount = Rate::from_micros(self.rate_micros)?.to_local(usd_minor, digits);
        is_amount(amount).then_some(amount)
    }
}

fn quote_for(currency: &str, rates: &BTreeMap<String, FreshRate>) -> Option<Quote> {
    if currency == "USD" {
        Some(Quote::usd())
    } else {
        rates.get(currency).map(Quote::of)
    }
}

async fn billed_months<C: ConnectionTrait>(db: &C, site: &Site) -> Result<HashSet<(i32, u32)>> {
    Ok(hosting_bills::Entity::find()
        .filter(hosting_bills::Column::SiteId.eq(site.id))
        .all(db)
        .await?
        .into_iter()
        .filter_map(|bill| Some((i32::from(bill.year), u32::try_from(bill.month).ok()?)))
        .collect())
}

/// Makes one month's bill and answers the site as it stands after.
async fn bill_one(
    txn: &DatabaseTransaction,
    site: Site,
    due: Due,
    quote: &Quote,
    today: NaiveDate,
) -> Result<Site> {
    let first = due.first_day().ok_or(ModelError::EntityNotFound)?;
    let amount = quote
        .convert(due.usd_minor, &site.currency)
        .ok_or_else(|| Error::Message("hosting bill amount out of range".to_owned()))?;
    let settings = billing_settings::Model::get(txn).await?;
    let (project, site) = if let Some(project_id) = site.project_id {
        let project = projects::Entity::find_by_id(project_id)
            .one(txn)
            .await?
            .ok_or(ModelError::EntityNotFound)?;
        project_changes::ActiveModel {
            project_id: Set(project.id),
            delta: Set(amount),
            reason: Set(format!("{REASON}{}", month_key(due.year, due.month))),
            request_key: Set(Uuid::new_v4()),
            by_pid: Set(Uuid::nil()),
            by_name: Set(String::new()),
            ..Default::default()
        }
        .insert(txn)
        .await?;
        (project, site)
    } else {
        let project = projects::ActiveModel {
            organization_id: Set(site.organization_id),
            name: Set(site.name.clone()),
            currency: Set(site.currency.clone()),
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
        let mut row = site.into_active_model();
        row.project_id = Set(Some(project.id));
        let site = row.update(txn).await?;
        (project, site)
    };
    let due_on = due_on(first, today);
    let title = bill_title(&site, due.year, due.month);
    let instalment = instalments::ActiveModel {
        project_id: Set(project.id),
        title: Set(payments::title(&title)?.to_owned()),
        amount: Set(amount),
        due_on: Set(Some(due_on)),
        ..Default::default()
    }
    .insert(txn)
    .await?;
    hosting_bills::ActiveModel {
        site_id: Set(site.id),
        year: Set(i16::try_from(due.year).map_err(|_| ModelError::EntityNotFound)?),
        month: Set(i16::try_from(due.month).map_err(|_| ModelError::EntityNotFound)?),
        usd_minor: Set(due.usd_minor),
        currency: Set(site.currency.clone()),
        rate_micros: Set(quote.rate_micros),
        rate_source: Set(quote.source.clone()),
        rated_at: Set(quote.rated_at),
        amount: Set(amount),
        tax_rate_bp: Set(project.tax_rate_bp),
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
    let mut event = Actor::default().event("hosting_billed", Some(site.organization_id));
    event.target = Some(format!("{}; {}", site.name, month_key(due.year, due.month)));
    event.currency = Some(site.currency.clone());
    event.amount = Some(amount);
    audit_logs::Model::record_staff(txn, event).await?;
    Ok(site)
}

/// Makes the bills of `due` for one site, once per month, then lets auto-pay collect what is
/// due. Safe to repeat: a month that already has a bill is left alone. Answers how many
/// bills were made.
///
/// # Errors
///
/// On a database error.
pub async fn bill_site(
    txn: &DatabaseTransaction,
    site: &Site,
    due: &[Due],
    quote: &Quote,
    today: NaiveDate,
) -> Result<usize> {
    billing_profiles::Model::lock(txn, site.organization_id).await?;
    let mut site = hosting_sites::Entity::find_by_id(site.id)
        .lock_exclusive()
        .one(txn)
        .await?
        .ok_or(ModelError::EntityNotFound)?;
    let mut billed = billed_months(txn, &site).await?;
    let mut made = 0;
    for month in due {
        if billed.insert((month.year, month.month)) {
            site = bill_one(txn, site, *month, quote, today).await?;
            made += 1;
        }
    }
    if made > 0 {
        settle(txn, site.organization_id).await?;
    }
    Ok(made)
}

fn monitor_failed(failure: Failure) -> Error {
    Error::Message(format!("monitor call failed: {failure}"))
}

/// Bills one site: reads its invoices, and bills the finished unpaid months it has no bill
/// for. Answers how many bills were made.
async fn bill_one_site(
    ctx: &AppContext,
    keys: &crate::secrets::Keyring,
    site: Site,
    today: NaiveDate,
) -> Result<usize> {
    let monitor = sites::monitor(keys, &site).map_err(monitor_failed)?;
    let lines = monitor.invoices().await.map_err(monitor_failed)?;
    let billed = billed_months(&ctx.db, &site).await?;
    let due = due_months(&lines.invoices, &billed, site.billing_from, today);
    if due.is_empty() {
        return Ok(0);
    }
    let rates = exchange_rates::Model::fresh(&ctx.db).await?;
    let quote = quote_for(&site.currency, &rates)
        .ok_or_else(|| Error::Message(format!("no usable rate for {}", site.currency)))?;
    let txn = ctx.db.begin().await?;
    let made = bill_site(&txn, &site, &due, &quote, today).await?;
    txn.commit().await?;
    Ok(made)
}

/// Bills every active site, one after the other, so that one dead site does not hold back
/// the rest. Answers how many sites failed.
///
/// # Errors
///
/// When the sites cannot be listed or the staff key is missing.
pub async fn bill_all(ctx: &AppContext) -> Result<usize> {
    let keys = staff_access::keys(ctx)?;
    let today = billing_settings::Model::today(&ctx.db).await?;
    let active = hosting_sites::Entity::find()
        .filter(hosting_sites::Column::Status.eq("active"))
        .order_by_asc(hosting_sites::Column::Id)
        .all(&ctx.db)
        .await?;
    let mut failed = 0;
    for site in active {
        let pid = site.pid;
        if let Err(err) = bill_one_site(ctx, &keys, site, today).await {
            tracing::error!(error = %err, site = %pid, "a hosted site was not billed");
            failed += 1;
        }
    }
    Ok(failed)
}

/// The daily job `hosting.bills`: bills every site's finished months and hands over the bill
/// mails.
///
/// # Errors
///
/// When any site failed; the next run bills it.
pub async fn run(ctx: &AppContext) -> Result<()> {
    notices::sending(ctx, async {
        let failed = bill_all(ctx).await?;
        if failed == 0 {
            Ok(())
        } else {
            Err(Error::Message(format!(
                "hosting billing failed for {failed} site(s)"
            )))
        }
    })
    .await
}

/// Whether the bill's instalment has received all of its amount.
///
/// # Errors
///
/// On a database error.
pub async fn is_paid<C: ConnectionTrait>(db: &C, bill: &Bill) -> Result<bool> {
    let covered = payment_allocations::Model::covered(db, bill.instalment_id).await?;
    Ok(covered.amount >= bill.amount)
}

impl NewJob {
    /// Tells a site's monitor that a bill was paid, named by the bill.
    #[must_use]
    pub fn hosting_mark_paid(bill: Uuid, repeat: Option<NaiveDate>) -> Self {
        let key = repeat.map_or_else(
            || format!("hosting.mark_paid:{bill}"),
            |day| format!("hosting.mark_paid:{bill}:{day}"),
        );
        Self {
            args: json!({ "bill": bill }),
            ..Self::new(Kind::HostingMarkPaid).unique(key)
        }
    }
}

/// Called with the instalments a payment was recorded on: queues `hosting.mark_paid` for each
/// hosting bill that is now paid in full, in the payment's own transaction.
///
/// # Errors
///
/// On a database error.
pub async fn payment_recorded(txn: &DatabaseTransaction, instalment_ids: &[i64]) -> Result<()> {
    if instalment_ids.is_empty() {
        return Ok(());
    }
    let bills = hosting_bills::Entity::find()
        .filter(hosting_bills::Column::InstalmentId.is_in(instalment_ids.iter().copied()))
        .filter(hosting_bills::Column::RemotePaidAt.is_null())
        .all(txn)
        .await?;
    for bill in bills {
        if is_paid(txn, &bill).await? {
            let job = jobs::enqueue(txn, NewJob::hosting_mark_paid(bill.pid, None)).await?;
            notices::remember(job);
        }
    }
    Ok(())
}

/// The job `hosting.mark_paid`: tells the monitor a paid bill is paid, and records when it
/// said so. A month the monitor already lists as paid is recorded without asking again.
/// Fails, so the job is tried again, until the monitor answers.
///
/// # Errors
///
/// When the monitor cannot be reached or does not confirm.
pub async fn mark_paid(ctx: &AppContext, bill: Uuid) -> Result<()> {
    let Some(bill) = hosting_bills::Entity::find()
        .filter(hosting_bills::Column::Pid.eq(bill))
        .one(&ctx.db)
        .await?
    else {
        return Ok(());
    };
    if bill.remote_paid_at.is_some() || !is_paid(&ctx.db, &bill).await? {
        return Ok(());
    }
    let site = hosting_sites::Entity::find_by_id(bill.site_id)
        .one(&ctx.db)
        .await?
        .ok_or(ModelError::EntityNotFound)?;
    let keys = staff_access::keys(ctx)?;
    let monitor = sites::monitor(&keys, &site).map_err(monitor_failed)?;
    let (year, month) = (
        i32::from(bill.year),
        u32::try_from(bill.month).unwrap_or_default(),
    );
    let already = monitor
        .invoice(year, month)
        .await
        .is_ok_and(|invoice| invoice.status == InvoiceState::Paid);
    if !already {
        monitor
            .mark_paid(year, month)
            .await
            .map_err(monitor_failed)?;
    }
    let mut row = bill.into_active_model();
    row.remote_paid_at = Set(Some(Utc::now().into()));
    row.mismatch = Set(None);
    row.updated_at = Set(Utc::now().into());
    row.update(&ctx.db).await?;
    Ok(())
}

/// A month as this platform knows it, for comparing with the monitor's list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Local {
    pub year: i32,
    pub month: u32,
    pub paid_here: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mismatch {
    PaidHereUnpaidThere,
    PaidThereUnpaidHere,
    PaidThereNoBill,
}

impl Mismatch {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::PaidHereUnpaidThere => "paid_here_unpaid_there",
            Self::PaidThereUnpaidHere => "paid_there_unpaid_here",
            Self::PaidThereNoBill => "paid_there_no_bill",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Difference {
    pub year: i32,
    pub month: u32,
    pub kind: Mismatch,
}

/// What differs between the months billed here and the monitor's list. A month the monitor
/// lists as paid with no bill here counts only from `billing_from` on; earlier ones were paid
/// before the port.
#[must_use]
pub fn compare(lines: &[InvoiceLine], local: &[Local], billing_from: NaiveDate) -> Vec<Difference> {
    let mut found = Vec::new();
    for bill in local {
        let remote = lines
            .iter()
            .find(|line| line.period.year == bill.year && line.period.month == bill.month);
        let kind = match (bill.paid_here, remote.map(|line| line.status)) {
            (true, Some(status)) if status != InvoiceState::Paid => Mismatch::PaidHereUnpaidThere,
            (false, Some(InvoiceState::Paid)) => Mismatch::PaidThereUnpaidHere,
            _ => continue,
        };
        found.push(Difference {
            year: bill.year,
            month: bill.month,
            kind,
        });
    }
    for line in lines
        .iter()
        .filter(|line| line.status == InvoiceState::Paid)
    {
        let known = local
            .iter()
            .any(|bill| bill.year == line.period.year && bill.month == line.period.month);
        let counts = NaiveDate::from_ymd_opt(line.period.year, line.period.month, 1)
            .is_some_and(|first| first >= billing_from);
        if !known && counts {
            found.push(Difference {
                year: line.period.year,
                month: line.period.month,
                kind: Mismatch::PaidThereNoBill,
            });
        }
    }
    found.sort_by_key(|difference| (difference.year, difference.month));
    found
}

async fn reconcile_site(
    ctx: &AppContext,
    keys: &crate::secrets::Keyring,
    site: Site,
    today: NaiveDate,
) -> Result<usize> {
    let monitor = sites::monitor(keys, &site).map_err(monitor_failed)?;
    let lines = monitor.invoices().await.map_err(monitor_failed)?;
    let bills = hosting_bills::Entity::find()
        .filter(hosting_bills::Column::SiteId.eq(site.id))
        .all(&ctx.db)
        .await?;
    let mut local = Vec::with_capacity(bills.len());
    for bill in &bills {
        local.push(Local {
            year: i32::from(bill.year),
            month: u32::try_from(bill.month).unwrap_or_default(),
            paid_here: is_paid(&ctx.db, bill).await?,
        });
    }
    let differences = compare(&lines.invoices, &local, site.billing_from);
    let mut queued = Vec::new();
    for bill in bills {
        let (year, month) = (
            i32::from(bill.year),
            u32::try_from(bill.month).unwrap_or_default(),
        );
        let kind = differences
            .iter()
            .find(|found| found.year == year && found.month == month)
            .map(|found| found.kind);
        let resend = kind == Some(Mismatch::PaidHereUnpaidThere);
        let unchanged = bill.mismatch.as_deref() == kind.map(Mismatch::name) && !resend;
        if unchanged {
            continue;
        }
        let pid = bill.pid;
        let mut row = bill.into_active_model();
        row.mismatch = Set(kind
            .filter(|kind| *kind != Mismatch::PaidThereNoBill)
            .map(|kind| kind.name().to_owned()));
        if resend {
            row.remote_paid_at = Set(None);
        }
        row.updated_at = Set(Utc::now().into());
        row.update(&ctx.db).await?;
        if resend {
            queued.push(pid);
        }
    }
    let listed: Vec<_> = differences
        .iter()
        .map(|found| json!({ "year": found.year, "month": found.month, "kind": found.kind.name() }))
        .collect();
    let mut row = site.into_active_model();
    row.mismatches = Set(json!(listed));
    row.reconciled_at = Set(Some(Utc::now().into()));
    row.update(&ctx.db).await?;
    let mut pids = Vec::new();
    for bill in queued {
        pids.push(jobs::enqueue(&ctx.db, NewJob::hosting_mark_paid(bill, Some(today))).await?);
    }
    jobs::dispatch_all_soon(ctx, pids).await;
    Ok(differences.len())
}

/// The daily job `hosting.reconcile`: lists, per site, the months paid here and not there,
/// there and not here, or there with no bill, and sends again what the monitor missed.
///
/// # Errors
///
/// When any site could not be checked; the next run checks it.
pub async fn reconcile(ctx: &AppContext) -> Result<()> {
    let keys = staff_access::keys(ctx)?;
    let today = billing_settings::Model::today(&ctx.db).await?;
    let all = hosting_sites::Entity::find()
        .order_by_asc(hosting_sites::Column::Id)
        .all(&ctx.db)
        .await?;
    let mut failed = 0;
    for site in all {
        let pid = site.pid;
        if let Err(err) = reconcile_site(ctx, &keys, site, today).await {
            tracing::error!(error = %err, site = %pid, "a hosted site was not reconciled");
            failed += 1;
        }
    }
    if failed == 0 {
        Ok(())
    } else {
        Err(Error::Message(format!(
            "hosting reconcile failed for {failed} site(s)"
        )))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use chrono::NaiveDate;

    use super::{compare, due_months, due_on, month_key, Difference, Due, Local, Mismatch, Quote};
    use crate::hosting::{InvoiceLine, InvoiceState, Period, Usd};

    fn day(text: &str) -> NaiveDate {
        NaiveDate::parse_from_str(text, "%Y-%m-%d").unwrap()
    }

    fn line(year: i32, month: u32, status: InvoiceState, total: f64) -> InvoiceLine {
        InvoiceLine {
            period: Period { year, month },
            status,
            request_count: None,
            base_rent_usd: None,
            overage_amount: None,
            r2_overage_amount: None,
            total_usd: Usd(total),
        }
    }

    #[test]
    fn only_finished_unpaid_months_are_billed() {
        let lines = [
            line(2026, 11, InvoiceState::Paid, 7.0),
            line(2026, 12, InvoiceState::Unpaid, 8.5),
            line(2027, 1, InvoiceState::Accumulating, 7.0),
            line(2027, 1, InvoiceState::Unpaid, 7.0),
            line(2026, 10, InvoiceState::Pending, 7.0),
        ];
        let due = due_months(
            &lines,
            &HashSet::new(),
            day("2026-12-01"),
            day("2027-01-01"),
        );
        assert_eq!(
            due,
            [Due {
                year: 2026,
                month: 12,
                usd_minor: 850
            }]
        );
    }

    #[test]
    fn a_billed_month_is_not_billed_again() {
        let lines = [line(2026, 12, InvoiceState::Unpaid, 8.5)];
        let billed = HashSet::from([(2026, 12)]);
        assert!(due_months(&lines, &billed, day("2026-01-01"), day("2027-01-15")).is_empty());
    }

    #[test]
    fn months_before_the_cutoff_are_left_to_the_old_record() {
        let lines = [
            line(2026, 11, InvoiceState::Unpaid, 7.0),
            line(2026, 12, InvoiceState::Unpaid, 7.0),
        ];
        let due = due_months(
            &lines,
            &HashSet::new(),
            day("2026-12-01"),
            day("2027-02-01"),
        );
        assert_eq!(due.len(), 1);
        assert_eq!((due[0].year, due[0].month), (2026, 12));
    }

    #[test]
    fn bad_totals_and_repeated_months_are_skipped() {
        let lines = [
            line(2026, 12, InvoiceState::Unpaid, -5.0),
            line(2026, 11, InvoiceState::Unpaid, f64::NAN),
            line(2026, 10, InvoiceState::Unpaid, 0.0),
            line(2026, 9, InvoiceState::Unpaid, 1e12),
            line(2026, 8, InvoiceState::Unpaid, 7.0),
            line(2026, 8, InvoiceState::Unpaid, 99.0),
        ];
        let due = due_months(
            &lines,
            &HashSet::new(),
            day("2026-01-01"),
            day("2027-01-01"),
        );
        assert_eq!(
            due,
            [Due {
                year: 2026,
                month: 8,
                usd_minor: 700
            }]
        );
    }

    #[test]
    fn several_missed_months_come_oldest_first() {
        let lines = [
            line(2027, 2, InvoiceState::Unpaid, 7.0),
            line(2026, 12, InvoiceState::Unpaid, 7.0),
            line(2027, 1, InvoiceState::Unpaid, 7.0),
        ];
        let due = due_months(
            &lines,
            &HashSet::new(),
            day("2026-01-01"),
            day("2027-03-01"),
        );
        let months: Vec<_> = due.iter().map(|due| (due.year, due.month)).collect();
        assert_eq!(months, [(2026, 12), (2027, 1), (2027, 2)]);
    }

    #[test]
    fn a_bill_is_due_on_the_fifth_of_the_next_month() {
        assert_eq!(
            due_on(day("2026-12-01"), day("2027-01-01")),
            day("2027-01-05")
        );
        assert_eq!(
            due_on(day("2026-12-01"), day("2027-01-20")),
            day("2027-01-20")
        );
        assert_eq!(
            due_on(day("2026-11-01"), day("2026-12-01")),
            day("2026-12-05")
        );
    }

    #[test]
    fn a_month_key_is_zero_padded() {
        assert_eq!(month_key(2027, 1), "2027-01");
    }

    #[test]
    fn dollars_convert_at_the_rate_in_whole_minor_units() {
        let quote = Quote {
            rate_micros: 95_000_000,
            source: "test".into(),
            rated_at: chrono::Utc::now().fixed_offset(),
        };
        assert_eq!(quote.convert(850, "INR"), Some(80_750));
        assert_eq!(quote.convert(850, "JPY"), Some(808));
        assert_eq!(quote.convert(850, "XXX"), None);
        assert_eq!(quote.convert(0, "INR"), None);
        let usd = Quote::usd();
        assert_eq!(usd.convert(850, "USD"), Some(850));
    }

    #[test]
    fn differences_are_listed_both_ways() {
        let lines = [
            line(2026, 12, InvoiceState::Unpaid, 7.0),
            line(2027, 1, InvoiceState::Paid, 7.0),
            line(2027, 2, InvoiceState::Paid, 7.0),
            line(2026, 6, InvoiceState::Paid, 7.0),
        ];
        let local = [
            Local {
                year: 2026,
                month: 12,
                paid_here: true,
            },
            Local {
                year: 2027,
                month: 1,
                paid_here: false,
            },
        ];
        let found = compare(&lines, &local, day("2026-12-01"));
        assert_eq!(
            found,
            [
                Difference {
                    year: 2026,
                    month: 12,
                    kind: Mismatch::PaidHereUnpaidThere
                },
                Difference {
                    year: 2027,
                    month: 1,
                    kind: Mismatch::PaidThereUnpaidHere
                },
                Difference {
                    year: 2027,
                    month: 2,
                    kind: Mismatch::PaidThereNoBill
                },
            ]
        );
    }

    #[test]
    fn agreeing_records_differ_in_nothing() {
        let lines = [line(2026, 12, InvoiceState::Paid, 7.0)];
        let local = [Local {
            year: 2026,
            month: 12,
            paid_here: true,
        }];
        assert!(compare(&lines, &local, day("2026-12-01")).is_empty());
    }
}
