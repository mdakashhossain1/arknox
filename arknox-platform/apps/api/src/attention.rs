//! What needs the attention of an organization's owners and admins.
//!
//! The server decides the items, their order and their dates
//! (`docs/specs/client-tour-and-attention-wireframe.md`); the panel only draws them. A
//! person's dismissal is kept per organization and per key.
//!
//! To add a kind: a variant of [`Kind`] with its name, order, severity and dismissal days,
//! and a function that returns its items from [`items`].

use std::collections::BTreeMap;

use chrono::{DateTime, Duration, FixedOffset, NaiveDate, Utc};
use loco_rs::prelude::*;
use sea_orm::{ColumnTrait, FromQueryResult, Statement};

use crate::{
    billing,
    dtos::{
        attention::AttentionItemResponse,
        billing::{PanelInstalmentResponse, PanelProjectResponse},
    },
    models::{_entities::recurring_services, balance_entries, billing_profiles, billing_settings},
    money::tax,
    staff_access::not_found,
    views::billing::{balances, panel_projects, Gateways},
};

/// A payment due within this many days is worth a reminder.
const DUE_SOON_DAYS: i64 = 3;
/// A service that ended, or ends, within this many days of today.
const ENDING_DAYS: i64 = 14;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Severity {
    Low = 1,
    Medium = 2,
    High = 3,
}

impl Severity {
    const fn name(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
        }
    }

    const fn rank(self) -> i16 {
        self as i16
    }
}

/// In the order the strip shows them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    InstalmentOverdue,
    PaymentDue,
    BalanceLow,
    ServiceEnding,
}

impl Kind {
    const fn name(self) -> &'static str {
        match self {
            Self::InstalmentOverdue => "instalment_overdue",
            Self::PaymentDue => "payment_due",
            Self::BalanceLow => "balance_low",
            Self::ServiceEnding => "service_ending",
        }
    }

    /// How long a dismissal lasts; `None` for an item that goes only when its cause does.
    const fn dismiss_days(self) -> Option<i64> {
        match self {
            Self::InstalmentOverdue => None,
            Self::PaymentDue => Some(1),
            Self::BalanceLow => Some(3),
            Self::ServiceEnding => Some(7),
        }
    }
}

struct Item {
    kind: Kind,
    key: String,
    severity: Severity,
    /// A size that, when it grows, ends a dismissal early: the shortfall of a low balance.
    weight: i64,
    on: NaiveDate,
    detail: AttentionItemResponse,
}

impl Item {
    fn new(kind: Kind, reference: &str, severity: Severity, on: NaiveDate) -> Self {
        let key = format!("{}:{reference}", kind.name());
        Self {
            kind,
            severity,
            weight: 0,
            on,
            detail: AttentionItemResponse {
                key: key.clone(),
                kind: kind.name().to_owned(),
                severity: severity.name().to_owned(),
                dismissible: kind.dismiss_days().is_some(),
                ..Default::default()
            },
            key,
        }
    }
}

fn day(value: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(value, "%Y-%m-%d").ok()
}

/// An instalment with money still to pay and a due day. One a waiting bank transfer would
/// pay is left out: the client has already acted.
struct Open<'a> {
    project: &'a PanelProjectResponse,
    instalment: &'a PanelInstalmentResponse,
    due_on: NaiveDate,
    remaining: i64,
}

impl Open<'_> {
    fn need(&self) -> i64 {
        self.remaining + tax(self.remaining, self.project.tax_basis_points)
    }
}

fn open(projects: &[PanelProjectResponse]) -> impl Iterator<Item = Open<'_>> {
    projects.iter().flat_map(|project| {
        project.instalments.iter().filter_map(move |instalment| {
            let due_on = day(instalment.due_on.as_deref()?)?;
            let remaining = instalment.amount - instalment.covered;
            let waiting = project
                .transfers
                .iter()
                .flat_map(|transfer| &transfer.parts)
                .any(|part| {
                    part.instalment_pid.as_deref() == Some(instalment.pid.as_str())
                        && part.amount > 0
                });
            (remaining > 0 && !waiting).then_some(Open {
                project,
                instalment,
                due_on,
                remaining,
            })
        })
    })
}

fn instalment_items(projects: &[PanelProjectResponse], today: NaiveDate) -> Vec<Item> {
    open(projects)
        .filter_map(|bill| {
            let (kind, severity) = if bill.instalment.overdue {
                (Kind::InstalmentOverdue, Severity::High)
            } else if bill.due_on <= today + Duration::days(DUE_SOON_DAYS) {
                (Kind::PaymentDue, Severity::Medium)
            } else {
                return None;
            };
            let mut item = Item::new(kind, &bill.instalment.pid, severity, bill.due_on);
            item.detail.project_pid = Some(bill.project.pid.clone());
            item.detail.project_name = Some(bill.project.name.clone());
            item.detail.instalment_pid = Some(bill.instalment.pid.clone());
            item.detail.amount = Some(bill.need());
            item.detail.currency = Some(bill.project.currency.clone());
            item.detail.due_on = Some(bill.due_on.to_string());
            Some(item)
        })
        .collect()
}

/// A bill the balance is expected to pay, as the panel's forecast works it out.
struct Bill<'a> {
    on: NaiveDate,
    currency: &'a str,
    need: i64,
    auto: bool,
}

/// What the balance is expected to pay, oldest first. A bill is paid only from the balance of
/// its own currency, and only if auto-pay will collect it.
fn forecast<'a>(
    projects: &'a [PanelProjectResponse],
    auto_pay_projects: bool,
    today: NaiveDate,
) -> Vec<Bill<'a>> {
    let mut bills: Vec<Bill<'a>> = open(projects)
        .filter_map(|bill| {
            let on_hold = bill.project.status == "on_hold";
            let auto = auto_pay_projects && !on_hold;
            if bill.due_on < today && !auto {
                return None;
            }
            Some(Bill {
                on: bill.due_on,
                currency: bill.project.currency.as_str(),
                need: bill.need(),
                auto: auto && !bill.instalment.held,
            })
        })
        .collect();
    bills.sort_by_key(|bill| bill.on);
    bills
}

fn balance_item(
    bills: &[Bill<'_>],
    balances: &BTreeMap<String, i64>,
    today: NaiveDate,
) -> Option<Item> {
    let mut left: BTreeMap<&str, i64> = balances
        .iter()
        .map(|(currency, amount)| (currency.as_str(), *amount))
        .collect();
    let covered: Vec<i64> = bills
        .iter()
        .map(|bill| {
            let money = left.get(bill.currency).copied().unwrap_or(0);
            let covered = if bill.auto {
                money.min(bill.need).max(0)
            } else {
                0
            };
            left.insert(bill.currency, money - covered);
            covered
        })
        .collect();
    let first = bills
        .iter()
        .zip(&covered)
        .find_map(|(bill, covered)| (bill.auto && *covered < bill.need).then_some(bill))?;
    let (needed, short) = bills
        .iter()
        .zip(&covered)
        .filter(|(bill, _)| bill.auto && bill.currency == first.currency && bill.on <= first.on)
        .fold((0, 0), |(needed, short), (bill, covered)| {
            (needed + bill.need, short + bill.need - covered)
        });
    let severity = if first.on < today {
        Severity::High
    } else {
        Severity::Medium
    };
    let mut item = Item::new(Kind::BalanceLow, first.currency, severity, first.on);
    item.weight = short;
    item.detail.currency = Some(first.currency.to_owned());
    item.detail.available = Some(balances.get(first.currency).copied().unwrap_or(0));
    item.detail.needed = Some(needed);
    item.detail.next_bill_on = Some(first.on.to_string());
    Some(item)
}

async fn service_items<C: ConnectionTrait>(
    db: &C,
    organization_id: i64,
    today: NaiveDate,
) -> Result<Vec<Item>> {
    let services = recurring_services::Entity::find()
        .filter(recurring_services::Column::OrganizationId.eq(organization_id))
        .filter(recurring_services::Column::EndedOn.gte(today - Duration::days(ENDING_DAYS)))
        .filter(recurring_services::Column::EndedOn.lte(today + Duration::days(ENDING_DAYS)))
        .all(db)
        .await?;
    Ok(services
        .into_iter()
        .filter_map(|service| {
            let ends_on = service.ended_on?;
            let mut item = Item::new(
                Kind::ServiceEnding,
                &service.pid.to_string(),
                Severity::Low,
                ends_on,
            );
            item.detail.service_pid = Some(service.pid.to_string());
            item.detail.name = Some(service.name);
            item.detail.ends_on = Some(ends_on.to_string());
            Some(item)
        })
        .collect())
}

/// Every item the organization has now, in the order to show them.
async fn items<C: ConnectionTrait>(db: &C, organization_id: i64) -> Result<Vec<Item>> {
    let today = billing_settings::Model::today(db).await?;
    let projects = panel_projects(db, organization_id, Gateways::default()).await?;
    let history = balance_entries::Model::history(db, organization_id).await?;
    let money: BTreeMap<String, i64> = balances(&history)
        .into_iter()
        .map(|money| (money.currency, money.amount))
        .collect();
    let (_, auto_pay_projects) = billing_profiles::Model::switches(db, organization_id).await?;

    let mut all = instalment_items(&projects, today);
    all.extend(balance_item(
        &forecast(&projects, auto_pay_projects, today),
        &money,
        today,
    ));
    all.extend(service_items(db, organization_id, today).await?);
    all.sort_by(|a, b| (a.kind, a.on, &a.key).cmp(&(b.kind, b.on, &b.key)));
    Ok(all)
}

#[derive(FromQueryResult)]
struct Dismissal {
    key: String,
    until: DateTime<FixedOffset>,
    at_severity: i16,
    at_weight: i64,
}

const DISMISSALS: &str = "SELECT key, until, at_severity, at_weight FROM attention_dismissals \
    WHERE user_id = $1 AND organization_id = $2";

const FORGET_OLD: &str = "DELETE FROM attention_dismissals \
    WHERE user_id = $1 AND organization_id = $2 AND until < now()";

const DISMISS: &str = r"
INSERT INTO attention_dismissals (user_id, organization_id, key, until, at_severity, at_weight)
VALUES ($1, $2, $3, $4, $5, $6)
ON CONFLICT (user_id, organization_id, key) DO UPDATE SET
    until = EXCLUDED.until,
    at_severity = EXCLUDED.at_severity,
    at_weight = EXCLUDED.at_weight,
    updated_at = now()";

/// A dismissal holds while it has not run out and the item is no worse than when it was
/// dismissed.
fn hidden(item: &Item, dismissals: &[Dismissal], now: DateTime<Utc>) -> bool {
    dismissals.iter().any(|dismissal| {
        dismissal.key == item.key
            && dismissal.until > now
            && item.severity.rank() <= dismissal.at_severity
            && item.weight <= dismissal.at_weight
    })
}

/// The items this person should see now; for an owner or admin of the organization.
///
/// # Errors
///
/// On a database error.
pub async fn list<C: ConnectionTrait>(
    db: &C,
    organization_id: i64,
    user_id: i64,
) -> Result<Vec<AttentionItemResponse>> {
    let dismissals = Dismissal::find_by_statement(Statement::from_sql_and_values(
        db.get_database_backend(),
        DISMISSALS,
        [user_id.into(), organization_id.into()],
    ))
    .all(db)
    .await?;
    let now = Utc::now();
    Ok(items(db, organization_id)
        .await?
        .into_iter()
        .filter(|item| !hidden(item, &dismissals, now))
        .map(|item| item.detail)
        .collect())
}

/// Hides one item of the organization from this person for the time its kind allows, or
/// until `until` when that is sooner. Answers when it may show again.
///
/// # Errors
///
/// `not_found` when the organization has no such item now, `not_dismissible`, or
/// `invalid_request` for an `until` that has passed.
pub async fn dismiss<C: ConnectionTrait>(
    db: &C,
    organization_id: i64,
    user_id: i64,
    key: &str,
    until: Option<DateTime<Utc>>,
) -> Result<DateTime<Utc>> {
    let item = items(db, organization_id)
        .await?
        .into_iter()
        .find(|item| item.key == key)
        .ok_or_else(not_found)?;
    let days = item
        .kind
        .dismiss_days()
        .ok_or_else(|| billing::conflict("not_dismissible"))?;
    let now = Utc::now();
    let mut until_at = now + Duration::days(days);
    if let Some(asked) = until {
        if asked <= now {
            return Err(billing::invalid("invalid_request"));
        }
        until_at = until_at.min(asked);
    }
    let backend = db.get_database_backend();
    db.execute_raw(Statement::from_sql_and_values(
        backend,
        FORGET_OLD,
        [user_id.into(), organization_id.into()],
    ))
    .await?;
    db.execute_raw(Statement::from_sql_and_values(
        backend,
        DISMISS,
        [
            user_id.into(),
            organization_id.into(),
            item.key.into(),
            until_at.into(),
            item.severity.rank().into(),
            item.weight.into(),
        ],
    ))
    .await?;
    Ok(until_at)
}
