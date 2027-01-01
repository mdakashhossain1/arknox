//! What staff and clients see of hosted sites (`docs/specs/hosting.md`): the monitor's
//! kept answers next to the bills made here.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use chrono::{DateTime, FixedOffset};
use loco_rs::prelude::*;
use sea_orm::QueryOrder;

use super::billing::directory;
use crate::{
    dtos::{
        hosting::{
            BillResponse, DayResponse, DifferenceResponse, HealthResponse, InvoiceResponse,
            MonthResponse, SiteResponse, UsageResponse,
        },
        staff::timestamp,
    },
    hosting::{
        bills::GRACE_DAYS,
        cache::{Details, Kept},
        check_url, usd_minor, HealthState, Invoice, InvoiceLine, InvoiceState, Usd,
    },
    models::{
        _entities::{hosting_bills, hosting_sites},
        billing_settings,
        exchange_rates::{self, FreshRate},
        instalments, payment_allocations, projects,
    },
    money::{gross, Covered},
};

/// Which sites to show.
#[derive(Debug, Default, Clone, Copy)]
pub struct Filter {
    pub organization_id: Option<i64>,
    pub pid: Option<Uuid>,
    /// Staff see the whole address, the cutoff and what differs; a client does not.
    pub staff: bool,
}

/// The sites that match, newest first, each with its kept answers and its months.
///
/// # Errors
///
/// On a database error.
pub async fn sites<C: ConnectionTrait>(db: &C, filter: Filter) -> Result<Vec<SiteResponse>> {
    let mut query = hosting_sites::Entity::find()
        .order_by_desc(hosting_sites::Column::CreatedAt)
        .order_by_desc(hosting_sites::Column::Id);
    if let Some(id) = filter.organization_id {
        query = query.filter(hosting_sites::Column::OrganizationId.eq(id));
    }
    if let Some(pid) = filter.pid {
        query = query.filter(hosting_sites::Column::Pid.eq(pid));
    }
    let rows = query.all(db).await?;
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let ids: Vec<i64> = rows.iter().map(|row| row.id).collect();
    let mut clients = directory(
        db,
        Some(rows.iter().map(|row| row.organization_id).collect()),
    )
    .await?;
    let project_ids: Vec<i64> = rows.iter().filter_map(|row| row.project_id).collect();
    let project_pids: HashMap<i64, Uuid> = projects::Entity::find()
        .filter(projects::Column::Id.eq_any(project_ids))
        .all(db)
        .await?
        .into_iter()
        .map(|project| (project.id, project.pid))
        .collect();
    let bills = hosting_bills::Entity::find()
        .filter(hosting_bills::Column::SiteId.eq_any(ids))
        .all(db)
        .await?;
    let instalment_ids: Vec<i64> = bills.iter().map(|bill| bill.instalment_id).collect();
    let instalments: HashMap<i64, instalments::Model> = instalments::Entity::find()
        .filter(instalments::Column::Id.eq_any(instalment_ids.clone()))
        .all(db)
        .await?
        .into_iter()
        .map(|row| (row.id, row))
        .collect();
    let mut covered: HashMap<i64, Covered> = HashMap::new();
    let mut latest: HashMap<i64, DateTime<FixedOffset>> = HashMap::new();
    for row in payment_allocations::Entity::find()
        .filter(payment_allocations::Column::InstalmentId.eq_any(instalment_ids))
        .all(db)
        .await?
    {
        let at = latest.entry(row.instalment_id).or_insert(row.created_at);
        *at = (*at).max(row.created_at);
        let sum = covered.entry(row.instalment_id).or_default();
        *sum = sum.and(Covered {
            amount: row.amount,
            tax: row.tax,
        });
    }
    let rates = exchange_rates::Model::fresh(db).await?;
    let tax_rate_bp = billing_settings::Model::get(db).await?.tax_rate_bp;
    let mut answer = Vec::with_capacity(rows.len());
    for row in rows {
        let Some(client) = clients.remove(&row.organization_id) else {
            continue;
        };
        let own: Vec<&hosting_bills::Model> =
            bills.iter().filter(|bill| bill.site_id == row.id).collect();
        let months = Months {
            bills: &own,
            instalments: &instalments,
            covered: &covered,
            latest: &latest,
        };
        answer.push(site(
            &row,
            client,
            row.project_id.and_then(|id| project_pids.get(&id)).copied(),
            &months,
            Terms {
                rate_micros: quote_rate(&row.currency, &rates),
                tax_rate_bp,
            },
            filter.staff,
        ));
    }
    Ok(answer)
}

struct Months<'a> {
    bills: &'a [&'a hosting_bills::Model],
    instalments: &'a HashMap<i64, instalments::Model>,
    covered: &'a HashMap<i64, Covered>,
    latest: &'a HashMap<i64, DateTime<FixedOffset>>,
}

impl Months<'_> {
    fn bill(&self, year: i32, month: u32) -> Option<&hosting_bills::Model> {
        self.bills
            .iter()
            .find(|bill| i32::from(bill.year) == year && u32::try_from(bill.month) == Ok(month))
            .copied()
    }

    /// The bill of a month as shown, with where it stands.
    fn billed(&self, year: i32, month: u32) -> Option<(&'static str, BillResponse)> {
        let bill = self.bill(year, month)?;
        let instalment = self.instalments.get(&bill.instalment_id)?;
        let paid = self
            .covered
            .get(&instalment.id)
            .copied()
            .unwrap_or_default();
        let state = if instalment.removed_at.is_some() {
            "removed"
        } else if paid.amount >= instalment.amount {
            "paid"
        } else if paid.amount > 0 {
            "partly_paid"
        } else {
            "unpaid"
        };
        Some((
            state,
            BillResponse {
                pid: bill.pid.to_string(),
                instalment_pid: instalment.pid.to_string(),
                currency: bill.currency.clone(),
                amount: instalment.amount,
                tax_rate_bp: bill.tax_rate_bp,
                gross: gross(instalment.amount, bill.tax_rate_bp),
                paid: paid.amount,
                paid_gross: paid.cost(),
                paid_at: (paid.amount > 0)
                    .then(|| self.latest.get(&instalment.id).copied().map(timestamp))
                    .flatten(),
                due_on: instalment.due_on.map(|day| day.to_string()),
                usd: bill.usd_minor,
                rate_micros: bill.rate_micros,
                rate_source: bill.rate_source.clone(),
                rated_at: timestamp(bill.rated_at),
                remote_paid_at: bill.remote_paid_at.map(timestamp),
                mismatch: bill.mismatch.clone(),
            },
        ))
    }
}

fn cents(value: Option<Usd>) -> Option<i64> {
    value.and_then(|usd| usd_minor(usd.0))
}

fn month_of_line(line: &InvoiceLine, months: &Months<'_>) -> MonthResponse {
    let billed = months.billed(line.period.year, line.period.month);
    MonthResponse {
        year: line.period.year,
        month: line.period.month,
        status: line.status.name().to_owned(),
        state: billed
            .as_ref()
            .map_or("not_billed", |(state, _)| *state)
            .to_owned(),
        total_usd: usd_minor(line.total_usd.0).unwrap_or_default(),
        base_rent_usd: cents(line.base_rent_usd),
        overage_usd: cents(line.overage_amount),
        storage_usd: cents(line.r2_overage_amount),
        request_count: line.request_count,
        bill: billed.map(|(_, bill)| bill),
    }
}

/// A month's invoice in full; a figure the monitor left out is zero.
#[must_use]
pub fn invoice(invoice: &Invoice) -> InvoiceResponse {
    let dollars = |value: Option<Usd>| cents(value).unwrap_or_default();
    InvoiceResponse {
        year: invoice.period.year,
        month: invoice.period.month,
        status: invoice.status.name().to_owned(),
        paid_at: invoice.paid_at.clone(),
        total_usd: usd_minor(invoice.total_usd.0).unwrap_or_default(),
        base_rent_usd: dollars(invoice.base_rent_usd),
        request_count: invoice.request_count.unwrap_or_default(),
        free_quota: invoice.free_quota.unwrap_or_default(),
        overage_requests: invoice.overage_requests.unwrap_or_default(),
        overage_usd: dollars(invoice.overage_amount),
        total_time_ms: invoice.total_time_ms.unwrap_or_default(),
        avg_response_ms: invoice.avg_response_ms.unwrap_or_default(),
        storage_usd: dollars(invoice.r2_overage_amount),
        storage_cost_usd: dollars(invoice.r2_storage_cost),
        class_a_usd: dollars(invoice.r2_class_a_cost),
        class_b_usd: dollars(invoice.r2_class_b_cost),
        cache_usd: dollars(invoice.redis_amount),
        cache_commands_usd: dollars(invoice.redis_command_cost),
        cache_storage_usd: dollars(invoice.redis_storage_cost),
    }
}

fn current_month(invoice: &Invoice) -> MonthResponse {
    MonthResponse {
        year: invoice.period.year,
        month: invoice.period.month,
        status: InvoiceState::Accumulating.name().to_owned(),
        state: "not_billed".to_owned(),
        total_usd: usd_minor(invoice.total_usd.0).unwrap_or_default(),
        base_rent_usd: cents(invoice.base_rent_usd),
        overage_usd: cents(invoice.overage_amount),
        storage_usd: cents(invoice.r2_overage_amount),
        request_count: invoice.request_count,
        bill: None,
    }
}

/// What a month not billed yet would cost: today's rate and tax.
struct Terms {
    rate_micros: Option<i64>,
    tax_rate_bp: i32,
}

fn quote_rate(currency: &str, rates: &BTreeMap<String, FreshRate>) -> Option<i64> {
    if currency == "USD" {
        Some(1_000_000)
    } else {
        rates.get(currency).map(|fresh| fresh.rate.micros())
    }
}

fn site(
    row: &hosting_sites::Model,
    client: crate::dtos::billing::ClientResponse,
    project: Option<Uuid>,
    months: &Months<'_>,
    terms: Terms,
    staff: bool,
) -> SiteResponse {
    let kept = Kept::of(row);
    let lines: &[InvoiceLine] = kept
        .invoices
        .as_ref()
        .map_or(&[], |invoices| invoices.invoices.as_slice());
    let mut history: Vec<MonthResponse> = lines
        .iter()
        .map(|line| month_of_line(line, months))
        .collect();
    let listed: BTreeSet<(i32, u32)> = history
        .iter()
        .map(|month| (month.year, month.month))
        .collect();
    for bill in months.bills {
        let key = (
            i32::from(bill.year),
            u32::try_from(bill.month).unwrap_or_default(),
        );
        if let (false, Some((state, billed))) = (listed.contains(&key), months.billed(key.0, key.1))
        {
            history.push(MonthResponse {
                year: key.0,
                month: key.1,
                status: InvoiceState::Unpaid.name().to_owned(),
                state: state.to_owned(),
                total_usd: bill.usd_minor,
                base_rent_usd: None,
                overage_usd: None,
                storage_usd: None,
                request_count: None,
                bill: Some(billed),
            });
        }
    }
    history.sort_by_key(|month| std::cmp::Reverse((month.year, month.month)));
    let Kept {
        health, details, ..
    } = kept;
    let (usage, mut daily, current) = match details {
        Some(Details {
            year,
            month,
            usage,
            daily,
            current,
        }) => (
            Some(UsageResponse {
                year,
                month,
                request_count: usage.request_count,
                avg_response_ms: usage.avg_response_ms,
                total_time_ms: usage.total_time_ms,
            }),
            daily
                .into_iter()
                .map(|day| DayResponse {
                    date: day.date,
                    request_count: day.request_count,
                })
                .collect::<Vec<_>>(),
            current.as_ref().map(current_month),
        ),
        None => (None, Vec::new(), None),
    };
    daily.sort_by(|a, b| a.date.cmp(&b.date));
    let host = check_url(&row.monitor_url)
        .ok()
        .and_then(|url| url.host_str().map(str::to_owned))
        .unwrap_or_default();
    let differences = row
        .mismatches
        .as_array()
        .map(|list| {
            list.iter()
                .filter_map(|found| {
                    Some(DifferenceResponse {
                        year: i32::try_from(found.get("year")?.as_i64()?).ok()?,
                        month: u32::try_from(found.get("month")?.as_u64()?).ok()?,
                        kind: found.get("kind")?.as_str()?.to_owned(),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    SiteResponse {
        pid: row.pid.to_string(),
        name: row.name.clone(),
        host,
        monitor_url: staff.then(|| row.monitor_url.clone()),
        client,
        currency: row.currency.clone(),
        rate_micros: terms.rate_micros,
        tax_rate_bp: terms.tax_rate_bp,
        grace_days: GRACE_DAYS,
        status: row.status.clone(),
        project_pid: project.map(|pid| pid.to_string()),
        health: health.map(|health| HealthResponse {
            status: match health.status {
                HealthState::Healthy => "healthy",
                HealthState::Unhealthy => "unhealthy",
                HealthState::Unknown => "unknown",
            }
            .to_owned(),
            ping_ms: health.ping_ms,
        }),
        usage,
        daily,
        current,
        history,
        cached_at: row.cached_at.map(timestamp),
        unreachable: row
            .cache_failed_at
            .is_some_and(|failed| row.cached_at.is_none_or(|cached| failed > cached)),
        billing_from: staff.then(|| row.billing_from.to_string()),
        reconciled_at: row.reconciled_at.filter(|_| staff).map(timestamp),
        differences: if staff { differences } else { Vec::new() },
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use chrono::{NaiveDate, Utc};
    use serde_json::json;
    use uuid::Uuid;

    use super::{site, Months, Terms};
    use crate::{
        dtos::billing::ClientResponse,
        models::{
            _entities::{hosting_bills, hosting_sites},
            instalments,
        },
        money::Covered,
    };

    fn row() -> hosting_sites::Model {
        let now = Utc::now().fixed_offset();
        hosting_sites::Model {
            created_at: now,
            updated_at: now,
            id: 1,
            pid: Uuid::new_v4(),
            organization_id: 1,
            name: "Shop".into(),
            monitor_url: "https://shop.example.com/arknox-monitor".into(),
            secret_sealed: vec![1, 2, 3],
            currency: "INR".into(),
            status: "active".into(),
            billing_from: NaiveDate::from_ymd_opt(2027, 1, 1).unwrap(),
            project_id: None,
            health: Some(json!({"status": "healthy", "ping_ms": 4.0})),
            usage: None,
            invoices: Some(json!({"invoices": [
                {"period": {"year": 2026, "month": 12}, "status": "unpaid", "total_usd": 8.5},
                {"period": {"year": 2026, "month": 11}, "status": "paid", "total_usd": 7}
            ]})),
            cached_at: Some(now),
            cache_failed_at: None,
            mismatches: json!([{"year": 2026, "month": 12, "kind": "paid_here_unpaid_there"}]),
            reconciled_at: Some(now),
            by_pid: Uuid::nil(),
            by_name: "Staff".into(),
        }
    }

    fn terms() -> Terms {
        Terms {
            rate_micros: Some(95_000_000),
            tax_rate_bp: 1800,
        }
    }

    fn client() -> ClientResponse {
        ClientResponse {
            pid: Uuid::new_v4().to_string(),
            name: "Client".into(),
            email: "c@example.com".into(),
            customer: true,
        }
    }

    fn bill(instalment_id: i64, month: i16) -> hosting_bills::Model {
        let now = Utc::now().fixed_offset();
        hosting_bills::Model {
            created_at: now,
            updated_at: now,
            id: i64::from(month),
            pid: Uuid::new_v4(),
            site_id: 1,
            year: 2026,
            month,
            usd_minor: 850,
            currency: "INR".into(),
            rate_micros: 95_000_000,
            rate_source: "test".into(),
            rated_at: now,
            amount: 80_750,
            tax_rate_bp: 1800,
            instalment_id,
            remote_paid_at: None,
            mismatch: None,
        }
    }

    fn instalment(id: i64) -> instalments::Model {
        let now = Utc::now().fixed_offset();
        instalments::Model {
            created_at: now,
            updated_at: now,
            id,
            pid: Uuid::new_v4(),
            project_id: 1,
            title: "Shop 2026-12".into(),
            amount: 80_750,
            due_on: NaiveDate::from_ymd_opt(2027, 1, 5),
            removed_at: None,
            request_key: None,
            held_at: None,
            unscheduled: false,
        }
    }

    #[test]
    fn a_client_sees_neither_the_address_nor_staff_details() {
        let months = Months {
            bills: &[],
            instalments: &HashMap::new(),
            covered: &HashMap::new(),
            latest: &HashMap::new(),
        };
        let client_view = site(&row(), client(), None, &months, terms(), false);
        assert_eq!(client_view.host, "shop.example.com");
        assert!(client_view.monitor_url.is_none());
        assert!(client_view.billing_from.is_none());
        assert!(client_view.differences.is_empty());
        let staff_view = site(&row(), client(), None, &months, terms(), true);
        assert_eq!(
            staff_view.monitor_url.as_deref(),
            Some("https://shop.example.com/arknox-monitor")
        );
        assert_eq!(staff_view.differences.len(), 1);
    }

    #[test]
    fn no_answer_carries_the_secret() {
        let months = Months {
            bills: &[],
            instalments: &HashMap::new(),
            covered: &HashMap::new(),
            latest: &HashMap::new(),
        };
        let shown =
            serde_json::to_string(&site(&row(), client(), None, &months, terms(), true)).unwrap();
        assert!(!shown.to_lowercase().contains("secret"));
        assert!(!shown.contains("sealed"));
    }

    #[test]
    fn a_month_shows_where_its_bill_stands() {
        let (paid, part, open) = (bill(10, 12), bill(11, 11), bill(12, 10));
        let bills = [&paid, &part, &open];
        let instalments: HashMap<i64, _> = [10, 11, 12]
            .into_iter()
            .map(|id| (id, instalment(id)))
            .collect();
        let covered = HashMap::from([
            (
                10,
                Covered {
                    amount: 80_750,
                    tax: 14_535,
                },
            ),
            (
                11,
                Covered {
                    amount: 1_000,
                    tax: 180,
                },
            ),
        ]);
        let months = Months {
            bills: &bills,
            instalments: &instalments,
            covered: &covered,
            latest: &HashMap::new(),
        };
        let shown = site(&row(), client(), None, &months, terms(), false);
        let state = |year, month| {
            shown
                .history
                .iter()
                .find(|entry| (entry.year, entry.month) == (year, month))
                .map(|entry| entry.state.as_str())
        };
        assert_eq!(state(2026, 12), Some("paid"));
        assert_eq!(state(2026, 11), Some("partly_paid"));
        assert_eq!(state(2026, 10), Some("unpaid"));
        let order: Vec<_> = shown.history.iter().map(|entry| entry.month).collect();
        assert_eq!(order, [12, 11, 10]);
        let december = &shown.history[0];
        assert_eq!(december.total_usd, 850);
        assert_eq!(december.bill.as_ref().unwrap().gross, 95_285);
    }

    #[test]
    fn a_month_without_a_bill_is_not_billed() {
        let months = Months {
            bills: &[],
            instalments: &HashMap::new(),
            covered: &HashMap::new(),
            latest: &HashMap::new(),
        };
        let shown = site(&row(), client(), None, &months, terms(), false);
        assert!(shown
            .history
            .iter()
            .all(|entry| entry.state == "not_billed"));
        assert!(shown.history.iter().all(|entry| entry.bill.is_none()));
    }

    #[test]
    fn a_site_that_failed_after_its_last_answer_is_unreachable() {
        let months = Months {
            bills: &[],
            instalments: &HashMap::new(),
            covered: &HashMap::new(),
            latest: &HashMap::new(),
        };
        let mut failing = row();
        failing.cache_failed_at = Some(Utc::now().fixed_offset() + chrono::Duration::seconds(5));
        assert!(site(&failing, client(), None, &months, terms(), false).unreachable);
        assert!(!site(&row(), client(), None, &months, terms(), false).unreachable);
    }

    #[test]
    fn an_invoice_in_full_is_in_cents_with_gaps_as_zero() {
        let parsed: crate::hosting::Invoice = serde_json::from_value(json!({
            "status": "unpaid",
            "period": {"year": 2026, "month": 12},
            "total_usd": "8.50",
            "base_rent_usd": 7,
            "overage_amount": 1.5,
            "request_count": 300000
        }))
        .unwrap();
        let shown = super::invoice(&parsed);
        assert_eq!(shown.status, "unpaid");
        assert_eq!(shown.total_usd, 850);
        assert_eq!(shown.base_rent_usd, 700);
        assert_eq!(shown.overage_usd, 150);
        assert_eq!(shown.storage_usd, 0);
        assert_eq!(shown.request_count, 300_000);
    }
}
