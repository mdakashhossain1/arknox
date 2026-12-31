use std::collections::{BTreeMap, HashMap, HashSet};

use chrono::{Months, NaiveDate};
use loco_rs::{environment::Environment, prelude::*};
use sea_orm::{FromQueryResult, QueryOrder, QuerySelect, Statement, Value};
use uuid::Uuid;

use crate::{
    billing::{deposits, projects::PENDING, services},
    controllers::contains_pattern,
    dtos::{
        billing::{
            ApplicationResponse, AutoPay, BalanceLineResponse, BalanceRangeResponse,
            BalanceSummaryResponse, BankTransferResponse, BillingOverviewResponse,
            BucketNetResponse, ChangeResponse, ChargedResponse, ClientBalanceResponse,
            ClientResponse, CurrencyRevenueResponse, DueItemResponse, DueTotalResponse,
            FromBalanceResponse, GatewayOffer, HistoryItemResponse, InstalmentResponse,
            MessageResponse, MonthNetResponse, NotificationResponse, PaidResponse,
            PanelChangeResponse, PanelInstalmentResponse, PanelProjectResponse, PaymentResponse,
            ProjectPageResponse, ProjectResponse, ProjectSummaryResponse, RevenueResponse,
            StatusCounts, WalletResponse,
        },
        staff::{timestamp, MoneyResponse},
    },
    models::{
        _entities::{memberships, project_changes, project_notices, store_orders, users},
        balance_entries, bank_transfers, billing_profiles, billing_settings, instalments,
        organizations, payment_allocations, payment_reminders, project_payments, projects,
        receipts,
    },
    range::{Bounds, Bucket, Range},
    settings::{Cashfree, Razorpay, Settings},
    store::orders::Paid,
};

pub(super) async fn directory<C: ConnectionTrait>(
    db: &C,
    ids: Option<Vec<i64>>,
) -> Result<BTreeMap<i64, ClientResponse>> {
    let mut wanted = organizations::Entity::find();
    let mut members = memberships::Entity::find().order_by_asc(memberships::Column::Id);
    if let Some(ids) = ids {
        wanted = wanted.filter(organizations::Column::Id.eq_any(ids.clone()));
        members = members.filter(memberships::Column::OrganizationId.eq_any(ids));
    }
    let members = members.all(db).await?;
    let owners: Vec<i64> = members
        .iter()
        .filter(|row| row.role == "owner")
        .map(|row| row.user_id)
        .collect();
    let emails: HashMap<i64, String> = users::Entity::find()
        .filter(users::Column::Id.eq_any(owners))
        .all(db)
        .await?
        .into_iter()
        .map(|user| (user.id, user.email))
        .collect();
    let mut owner_of = HashMap::new();
    let mut customers = HashSet::new();
    for row in members {
        customers.insert(row.organization_id);
        if let Some(email) = emails.get(&row.user_id) {
            owner_of
                .entry(row.organization_id)
                .or_insert_with(|| email.clone());
        }
    }
    Ok(wanted
        .all(db)
        .await?
        .into_iter()
        .map(|organization| {
            let client = ClientResponse {
                pid: organization.pid.to_string(),
                name: organization.name,
                email: owner_of
                    .remove(&organization.id)
                    .or(organization.billing_email)
                    .unwrap_or_default(),
                customer: customers.contains(&organization.id),
            };
            (organization.id, client)
        })
        .collect())
}

/// The clients of these organizations, by row id; for other server code only.
///
/// # Errors
///
/// On a database error.
pub async fn clients_by_id<C: ConnectionTrait>(
    db: &C,
    ids: Vec<i64>,
) -> Result<HashMap<i64, ClientResponse>> {
    Ok(directory(db, Some(ids)).await?.into_iter().collect())
}

async fn client_of<C: ConnectionTrait>(db: &C, organization_id: i64) -> Result<ClientResponse> {
    Ok(directory(db, Some(vec![organization_id]))
        .await?
        .remove(&organization_id)
        .ok_or(ModelError::EntityNotFound)?)
}

/// # Errors
///
/// On a database error.
pub async fn clients<C: ConnectionTrait>(db: &C) -> Result<Vec<ClientResponse>> {
    let mut clients: Vec<ClientResponse> = directory(db, None).await?.into_values().collect();
    clients.sort_by_cached_key(|client| client.name.to_lowercase());
    Ok(clients)
}

/// The latest balance of each currency, from entries newest first.
pub(crate) fn balances(history: &[balance_entries::Model]) -> Vec<MoneyResponse> {
    let mut latest: BTreeMap<&str, (i64, i64)> = BTreeMap::new();
    for entry in history {
        let slot = latest
            .entry(entry.currency.as_str())
            .or_insert((entry.seq, entry.balance_after));
        if entry.seq > slot.0 {
            *slot = (entry.seq, entry.balance_after);
        }
    }
    latest
        .into_iter()
        .map(|(currency, (_, amount))| MoneyResponse {
            currency: currency.to_owned(),
            amount,
        })
        .collect()
}

/// Per currency: the balance when the range began, the money in and out inside it, and the
/// balance when it ended. A currency shows when it had an entry by the end of the range.
fn balance_summary(
    history: &[balance_entries::Model],
    bounds: &Bounds,
) -> Vec<BalanceRangeResponse> {
    let mut by_currency: BTreeMap<&str, Vec<&balance_entries::Model>> = BTreeMap::new();
    for entry in history.iter().filter(|entry| {
        let created = entry.created_at.to_utc();
        created < bounds.end
    }) {
        by_currency
            .entry(entry.currency.as_str())
            .or_default()
            .push(entry);
    }
    by_currency
        .into_iter()
        .map(|(currency, mut entries)| {
            entries.sort_by_key(|entry| entry.seq);
            let before = |entry: &balance_entries::Model| {
                bounds
                    .start
                    .is_some_and(|start| entry.created_at.to_utc() < start)
            };
            let opening = entries
                .iter()
                .rev()
                .find(|entry| before(entry))
                .map_or(0, |entry| entry.balance_after);
            let inside = entries.iter().filter(|entry| !before(entry));
            let (mut money_in, mut out) = (0, 0);
            for entry in inside {
                if entry.amount >= 0 {
                    money_in += entry.amount;
                } else {
                    out -= entry.amount;
                }
            }
            BalanceRangeResponse {
                currency: currency.to_owned(),
                opening,
                money_in,
                out,
                closing: entries.last().map_or(0, |entry| entry.balance_after),
            }
        })
        .collect()
}

/// The entries inside the range, newest first as read.
fn entries_in(
    history: Vec<balance_entries::Model>,
    bounds: &Bounds,
) -> Vec<balance_entries::Model> {
    history
        .into_iter()
        .filter(|entry| bounds.holds(entry.created_at.to_utc()))
        .collect()
}

/// The online gateways that are turned on, with their settings. Listed Cashfree first: the
/// first one is the client's default.
#[derive(Clone, Copy, Default)]
pub struct Gateways<'a> {
    pub razorpay: Option<&'a Razorpay>,
    pub cashfree: Option<&'a Cashfree>,
}

impl<'a> Gateways<'a> {
    #[must_use]
    pub fn of(settings: &'a Settings, environment: &Environment) -> Self {
        Self {
            razorpay: settings.razorpay(environment),
            cashfree: settings.cashfree(environment),
        }
    }

    fn each(&self) -> Vec<(&'static str, Vec<String>, i64)> {
        let mut on = Vec::new();
        if let Some(settings) = self.cashfree {
            on.push((
                deposits::CASHFREE,
                settings.currencies().collect(),
                settings.max_amount,
            ));
        }
        if let Some(settings) = self.razorpay {
            on.push((
                deposits::RAZORPAY,
                settings.currencies().collect(),
                settings.max_amount,
            ));
        }
        on
    }

    fn names(&self) -> Vec<String> {
        self.each()
            .into_iter()
            .map(|(name, ..)| name.to_owned())
            .collect()
    }

    /// Every currency some gateway takes, once.
    fn currencies(&self) -> Vec<String> {
        let mut all: Vec<String> = Vec::new();
        for (_, currencies, _) in self.each() {
            for currency in currencies {
                if !all.contains(&currency) {
                    all.push(currency);
                }
            }
        }
        all
    }

    fn offers(&self) -> Vec<GatewayOffer> {
        self.each()
            .into_iter()
            .map(|(gateway, currencies, max_amount)| GatewayOffer {
                gateway: gateway.to_owned(),
                currencies,
                max_amount,
            })
            .collect()
    }

    /// The gateways that take `currency`.
    fn taking(&self, currency: &str) -> Vec<String> {
        self.each()
            .into_iter()
            .filter(|(_, currencies, _)| currencies.iter().any(|code| code == currency))
            .map(|(name, ..)| name.to_owned())
            .collect()
    }
}

/// The gateway that brought a deposit, read from its `source_key` (`razorpay:pay_X`).
fn gateway_of(entry: &balance_entries::Model) -> Option<String> {
    let (gateway, _) = entry.source_key.as_deref()?.split_once(':')?;
    Some(gateway.to_owned())
}

/// What the payment behind a balance entry was for, for screens that write names out in the
/// reader's language.
#[derive(FromQueryResult)]
struct PaidFor {
    payment_id: i64,
    method: String,
    store_order: Option<String>,
    /// The month (`2026-12`) when the payment is for one monthly service bill alone.
    bill_period: Option<String>,
}

/// By payment id, for every balance entry of the organization that has a payment.
async fn paid_for<C: ConnectionTrait>(
    db: &C,
    organization_id: i64,
) -> Result<HashMap<i64, PaidFor>> {
    let rows = PaidFor::find_by_statement(Statement::from_sql_and_values(
        db.get_database_backend(),
        "SELECT p.id AS payment_id, p.method, o.number AS store_order, ( \
             SELECT CASE WHEN count(*) = 1 THEN max(to_char(b.period, 'YYYY-MM')) END \
             FROM payment_allocations a \
             LEFT JOIN service_bills b ON b.instalment_id = a.instalment_id \
             WHERE a.payment_id = p.id \
         ) AS bill_period \
         FROM balance_entries e JOIN project_payments p ON p.id = e.payment_id \
         LEFT JOIN store_orders o ON o.project_id = p.project_id \
         WHERE e.organization_id = $1",
        [organization_id.into()],
    ))
    .all(db)
    .await?;
    Ok(rows.into_iter().map(|row| (row.payment_id, row)).collect())
}

fn balance_line(
    entry: balance_entries::Model,
    paid_for: &HashMap<i64, PaidFor>,
) -> BalanceLineResponse {
    let paid_for = entry.payment_id.and_then(|id| paid_for.get(&id));
    BalanceLineResponse {
        store_order: paid_for.and_then(|paid| paid.store_order.clone()),
        bill_period: paid_for.and_then(|paid| paid.bill_period.clone()),
        method: gateway_of(&entry),
        pid: entry.pid.to_string(),
        at: timestamp(entry.created_at),
        kind: entry.kind,
        currency: entry.currency,
        amount: entry.amount,
        after: entry.balance_after,
        subject: entry.subject,
        reason: None,
        by: None,
    }
}

/// Some of an organization's ledger entries, without staff names or reasons.
///
/// # Errors
///
/// On a database error.
pub async fn balance_lines<C: ConnectionTrait>(
    db: &C,
    organization_id: i64,
    entries: Vec<balance_entries::Model>,
) -> Result<Vec<BalanceLineResponse>> {
    if entries.is_empty() {
        return Ok(Vec::new());
    }
    let paid_for = paid_for(db, organization_id).await?;
    Ok(entries
        .into_iter()
        .map(|entry| balance_line(entry, &paid_for))
        .collect())
}

async fn auto_pay<C: ConnectionTrait>(db: &C, organization_id: i64) -> Result<AutoPay> {
    let (hosting, projects) = billing_profiles::Model::switches(db, organization_id).await?;
    Ok(AutoPay { hosting, projects })
}

/// # Errors
///
/// On a database error.
pub async fn client_balance<C: ConnectionTrait>(
    db: &C,
    organization_id: i64,
    range: &Range,
    bounds: &Bounds,
) -> Result<ClientBalanceResponse> {
    let history = balance_entries::Model::history(db, organization_id).await?;
    let paid_for = paid_for(db, organization_id).await?;
    Ok(ClientBalanceResponse {
        client: client_of(db, organization_id).await?,
        balances: balances(&history),
        range: range.response("created_at", None),
        summary: balance_summary(&history, bounds),
        auto_pay: auto_pay(db, organization_id).await?,
        entries: entries_in(history, bounds)
            .into_iter()
            .map(|entry| {
                let reason = entry.reason.clone();
                let by = Some(entry.by_name.clone()).filter(|name| !name.is_empty());
                BalanceLineResponse {
                    reason,
                    by,
                    ..balance_line(entry, &paid_for)
                }
            })
            .collect(),
    })
}

/// Clients with a ledger, the latest movement first.
///
/// # Errors
///
/// On a database error.
pub async fn balance_summaries<C: ConnectionTrait>(db: &C) -> Result<Vec<BalanceSummaryResponse>> {
    // The last entry of each currency holds its balance, and the newest of them the client's
    // latest movement.
    let latest = balance_entries::Entity::find()
        .distinct_on([
            balance_entries::Column::OrganizationId,
            balance_entries::Column::Currency,
        ])
        .order_by_asc(balance_entries::Column::OrganizationId)
        .order_by_asc(balance_entries::Column::Currency)
        .order_by_desc(balance_entries::Column::Seq)
        .all(db)
        .await?;
    let mut ledgers: BTreeMap<i64, Vec<balance_entries::Model>> = BTreeMap::new();
    for entry in latest {
        ledgers
            .entry(entry.organization_id)
            .or_default()
            .push(entry);
    }
    let mut clients = directory(db, Some(ledgers.keys().copied().collect())).await?;
    let mut summaries: Vec<BalanceSummaryResponse> = ledgers
        .into_iter()
        .filter_map(|(organization, latest)| {
            Some(BalanceSummaryResponse {
                client: clients.remove(&organization)?,
                balances: balances(&latest),
                last_at: timestamp(latest.iter().max_by_key(|entry| entry.id)?.created_at),
            })
        })
        .collect();
    summaries.sort_by(|a, b| b.last_at.cmp(&a.last_at));
    Ok(summaries)
}

/// What a client sees: no staff names and no internal reasons.
///
/// # Errors
///
/// On a database error.
/// `gateways` are the online gateways that are on; the wallet offers them for adding money
/// in their currencies.
pub async fn wallet<C: ConnectionTrait>(
    db: &C,
    organization_id: i64,
    gateways: Gateways<'_>,
    range: &Range,
    bounds: &Bounds,
) -> Result<WalletResponse> {
    let history = balance_entries::Model::history(db, organization_id).await?;
    let paid_for = paid_for(db, organization_id).await?;
    Ok(WalletResponse {
        balances: balances(&history),
        range: range.response("created_at", None),
        summary: balance_summary(&history, bounds),
        auto_pay: auto_pay(db, organization_id).await?,
        gateways: gateways.names(),
        gateway_currencies: gateways.currencies(),
        gateway_offers: gateways.offers(),
        international: false,
        deposits: super::transfers::panel_deposits(db, organization_id).await?,
        billing_day: billing_settings::Model::today(db).await?.to_string(),
        entries: entries_in(history, bounds)
            .into_iter()
            .map(|entry| {
                let method = entry
                    .payment_id
                    .and_then(|id| paid_for.get(&id))
                    .map(|paid| paid.method.clone())
                    .or_else(|| gateway_of(&entry));
                BalanceLineResponse {
                    method,
                    ..balance_line(entry, &paid_for)
                }
            })
            .collect(),
    })
}

/// Due before the billing day. The caller decides whether anything is still owed.
fn is_late(instalment: &instalments::Model, today: NaiveDate) -> bool {
    instalment.due_on.is_some_and(|day| day < today)
}

struct Records {
    instalments: Vec<instalments::Model>,
    /// Oldest first.
    payments: Vec<project_payments::Model>,
    /// Where each payment is in `payments`, by its id.
    positions: HashMap<i64, usize>,
    /// The id of the reversal of a payment, by the payment's id.
    reversals: HashMap<i64, i64>,
    /// Oldest first.
    allocations: Vec<payment_allocations::Model>,
    /// What each instalment has received before tax, by its id.
    received: HashMap<i64, i64>,
    entries: HashMap<i64, balance_entries::Model>,
    changes: Vec<project_changes::Model>,
    /// Receipt numbers by payment id.
    receipts: HashMap<i64, receipts::Model>,
    /// The month of each monthly service bill, by instalment id.
    periods: HashMap<i64, NaiveDate>,
    /// The number of the store order each project belongs to, by project id.
    store_orders: HashMap<i64, String>,
}

impl Records {
    async fn load<C: ConnectionTrait>(db: &C, projects: &[projects::Model]) -> Result<Self> {
        let ids: Vec<i64> = projects.iter().map(|project| project.id).collect();
        let payments = project_payments::Model::of_projects(db, ids.clone()).await?;
        let entries = balance_entries::Entity::find()
            .filter(
                balance_entries::Column::PaymentId
                    .eq_any(payments.iter().map(|payment| payment.id)),
            )
            .all(db)
            .await?
            .into_iter()
            .filter_map(|entry| Some((entry.payment_id?, entry)))
            .collect();
        let receipts =
            receipts::Model::of_payments(db, payments.iter().map(|payment| payment.id).collect())
                .await?;
        let instalments = instalments::Model::live_of(db, ids.clone()).await?;
        let periods =
            services::bill_periods(db, instalments.iter().map(|row| row.id).collect()).await?;
        let allocations = payment_allocations::Entity::find()
            .filter(payment_allocations::Column::ProjectId.eq_any(ids.clone()))
            .order_by_asc(payment_allocations::Column::Id)
            .all(db)
            .await?;
        let mut received: HashMap<i64, i64> = HashMap::new();
        for row in &allocations {
            *received.entry(row.instalment_id).or_default() += row.amount;
        }
        Ok(Self {
            receipts,
            periods,
            instalments,
            store_orders: store_order_numbers(db, ids.clone()).await?,
            positions: payments
                .iter()
                .enumerate()
                .map(|(at, payment)| (payment.id, at))
                .collect(),
            reversals: payments
                .iter()
                .filter_map(|payment| Some((payment.reverses_id?, payment.id)))
                .collect(),
            allocations,
            received,
            changes: project_changes::Entity::find()
                .filter(project_changes::Column::ProjectId.eq_any(ids))
                .order_by_asc(project_changes::Column::Id)
                .all(db)
                .await?,
            payments,
            entries,
        })
    }

    fn period(&self, instalment_id: i64) -> Option<String> {
        self.periods
            .get(&instalment_id)
            .copied()
            .map(services::month_key)
    }

    fn covered(&self, instalment_id: i64) -> i64 {
        self.received.get(&instalment_id).copied().unwrap_or(0)
    }

    /// Each dated instalment of a running project with money still to pay, with what is
    /// left before tax. This is the Billing > Due list.
    fn open_dated<'a>(
        &'a self,
        projects: &'a HashMap<i64, &'a projects::Model>,
    ) -> impl Iterator<Item = (&'a projects::Model, &'a instalments::Model, NaiveDate, i64)> + 'a
    {
        self.instalments.iter().filter_map(move |instalment| {
            let project = *projects.get(&instalment.project_id)?;
            let day = instalment.due_on?;
            let remaining = instalment.amount - self.covered(instalment.id);
            (project.status == "ongoing" && remaining > 0)
                .then_some((project, instalment, day, remaining))
        })
    }

    fn held(&self, instalment: &instalments::Model) -> bool {
        instalment.held_at.is_some() && self.covered(instalment.id) < instalment.amount
    }

    fn payment(&self, id: i64) -> Option<&project_payments::Model> {
        self.payments.get(*self.positions.get(&id)?)
    }

    fn reversal_of(&self, id: i64) -> Option<&project_payments::Model> {
        self.payment(*self.reversals.get(&id)?)
    }

    fn payment_response(&self, payment: &project_payments::Model) -> PaymentResponse {
        // A deduction's entry is the payment itself, not money kept aside.
        let extra = self
            .entries
            .get(&payment.id)
            .filter(|entry| entry.kind == "extra" || (entry.kind == "reversal" && entry.amount < 0))
            .map(|entry| MoneyResponse {
                currency: entry.currency.clone(),
                amount: entry.amount,
            });
        let charged = payment
            .charged_amount
            .zip(payment.charged_currency.clone())
            .zip(
                payment
                    .fx_rate
                    .and_then(|rate| rate.to_string().parse::<f64>().ok()),
            )
            .map(|((amount, currency), rate)| ChargedResponse {
                amount,
                currency,
                rate: rate.recip(),
            });
        PaymentResponse {
            pid: payment.pid.to_string(),
            number: format!("PAY-{}", payment.number),
            date: payment.paid_on.to_string(),
            amount: payment.amount,
            tax: payment.tax,
            tax_rate: payment.tax_rate_bp,
            method: payment.method.clone(),
            reference: payment.reference.clone(),
            by: payment.by_name.clone(),
            charged,
            extra,
            reverses: payment
                .reverses_id
                .and_then(|id| self.payment(id))
                .map(|original| original.pid.to_string()),
            reversed_by: self
                .reversal_of(payment.id)
                .map(|reversal| reversal.pid.to_string()),
            reason: payment.reason.clone(),
            receipt: self.receipts.get(&payment.id).map(receipts::Model::label),
        }
    }

    fn panel_instalment(
        &self,
        project: &projects::Model,
        instalment: &instalments::Model,
        today: NaiveDate,
    ) -> PanelInstalmentResponse {
        let covered = self.covered(instalment.id);
        let mut live: Vec<(&project_payments::Model, &payment_allocations::Model)> = self
            .allocations
            .iter()
            .filter(|row| row.instalment_id == instalment.id)
            .filter_map(|row| Some((self.payment(row.payment_id)?, row)))
            .filter(|(payment, _)| {
                payment.reverses_id.is_none() && self.reversal_of(payment.id).is_none()
            })
            .collect();
        live.sort_by_key(|(payment, _)| payment.id);
        let full = covered >= instalment.amount;
        let paid = live
            .last()
            .filter(|_| full)
            .map(|(last, _)| self.paid(project, last, &live));
        let from_balance = (!full)
            .then(|| {
                live.iter()
                    .filter(|(payment, _)| payment.method == "balance")
                    .fold((0, 0), |(amount, charged), (_, row)| {
                        (amount + row.amount, charged + row.amount + row.tax)
                    })
            })
            .filter(|(amount, _)| *amount > 0)
            .map(|(amount, charged)| FromBalanceResponse { amount, charged });
        PanelInstalmentResponse {
            pid: instalment.pid.to_string(),
            title: instalment.title.clone(),
            period: self.period(instalment.id),
            amount: instalment.amount,
            due_on: instalment.due_on.map(|day| day.to_string()),
            covered,
            held: self.held(instalment),
            overdue: !full && is_late(instalment, today),
            paid,
            from_balance,
        }
    }

    /// The part of `money`, what a payment took in another currency, that paid for `part` of
    /// it. The shares of a payment's parts add up to all of it: the last one takes the rest.
    fn share(
        &self,
        money: i64,
        payment: &project_payments::Model,
        part: &payment_allocations::Model,
    ) -> i64 {
        let whole = i128::from(payment.amount + payment.tax).max(1);
        let share = |row: &payment_allocations::Model| {
            let share = i128::from(money) * i128::from(row.amount + row.tax) / whole;
            i64::try_from(share).unwrap_or(i64::MAX)
        };
        let mut rows = self
            .allocations
            .iter()
            .filter(|row| row.payment_id == payment.id)
            .peekable();
        let mut left = money;
        while let Some(row) = rows.next() {
            if rows.peek().is_none() {
                break;
            }
            let part_share = share(row);
            if row.id == part.id {
                return part_share;
            }
            left -= part_share;
        }
        left
    }

    /// The money in the currency it came in when all of it came in one, else in the
    /// project's currency.
    fn paid(
        &self,
        project: &projects::Model,
        last: &project_payments::Model,
        live: &[(&project_payments::Model, &payment_allocations::Model)],
    ) -> PaidResponse {
        let currency = last
            .charged_currency
            .clone()
            .unwrap_or_else(|| project.currency.clone());
        let same = live.iter().all(|(payment, _)| {
            payment
                .charged_currency
                .as_ref()
                .unwrap_or(&project.currency)
                == &currency
        });
        let charged = if same {
            live.iter()
                .map(|(payment, row)| {
                    payment
                        .charged_amount
                        .map_or(row.amount + row.tax, |charged| {
                            let kept = self
                                .entries
                                .get(&payment.id)
                                .filter(|entry| entry.kind == "extra")
                                .map_or(0, |entry| entry.amount);
                            self.share(charged - kept, payment, row)
                        })
                })
                .sum()
        } else {
            live.iter().map(|(_, row)| row.amount + row.tax).sum()
        };
        let currency = if same {
            currency
        } else {
            project.currency.clone()
        };
        let exchange_rate = last
            .fx_rate
            .filter(|_| currency != project.currency)
            .and_then(|rate| rate.to_string().parse().ok());
        PaidResponse {
            at: last.paid_on.to_string(),
            method: last.method.clone(),
            charged: MoneyResponse {
                currency,
                amount: charged,
            },
            exchange_rate,
        }
    }
}

/// The numbers of the store orders paid through these projects, by project id.
pub(crate) async fn store_order_numbers<C: ConnectionTrait>(
    db: &C,
    project_ids: Vec<i64>,
) -> Result<HashMap<i64, String>> {
    Ok(store_orders::Entity::find()
        .filter(store_orders::Column::ProjectId.eq_any(project_ids))
        .all(db)
        .await?
        .into_iter()
        .map(|order| (order.project_id, order.number))
        .collect())
}

#[derive(FromQueryResult)]
struct PendingRow {
    pending: i64,
}

/// What is still to be paid on a project before tax, as the lists show it.
async fn pending<C: ConnectionTrait>(db: &C, project_id: i64) -> Result<i64> {
    let row = PendingRow::find_by_statement(Statement::from_sql_and_values(
        db.get_database_backend(),
        format!(
            "SELECT {PENDING} AS pending FROM projects p \
             JOIN project_totals t ON t.project_id = p.id WHERE p.id = $1"
        ),
        [project_id.into()],
    ))
    .one(db)
    .await?
    .ok_or(ModelError::EntityNotFound)?;
    Ok(row.pending)
}

async fn notices<C: ConnectionTrait>(
    db: &C,
    project_ids: Vec<i64>,
) -> Result<Vec<project_notices::Model>> {
    Ok(project_notices::Entity::find()
        .filter(project_notices::Column::ProjectId.eq_any(project_ids))
        .order_by_desc(project_notices::Column::CreatedAt)
        .order_by_desc(project_notices::Column::Id)
        .all(db)
        .await?)
}

/// # Errors
///
/// On a database error.
pub async fn project<C: ConnectionTrait>(
    db: &C,
    project: projects::Model,
) -> Result<ProjectResponse> {
    let records = Records::load(db, std::slice::from_ref(&project)).await?;
    let client = client_of(db, project.organization_id).await?;
    let today = billing_settings::Model::today(db).await?;
    let pending = pending(db, project.id).await?;
    let notices = notices(db, vec![project.id]).await?;
    let delivery = Delivery::load(db, &notices).await?;
    let messages = notices
        .into_iter()
        .map(|notice| {
            let (channel, status) = delivery.of(&notice);
            MessageResponse {
                pid: notice.pid.to_string(),
                at: timestamp(notice.created_at),
                channel: channel.to_owned(),
                kind: notice.kind,
                to: client.email.clone(),
                status: status.to_owned(),
            }
        })
        .collect();
    let applications = records
        .allocations
        .iter()
        .filter_map(|row| {
            let instalment = records
                .instalments
                .iter()
                .find(|instalment| instalment.id == row.instalment_id)?;
            Some(ApplicationResponse {
                payment_pid: records.payment(row.payment_id)?.pid.to_string(),
                instalment_pid: instalment.pid.to_string(),
                amount: row.amount,
            })
        })
        .collect();
    // A client's name is not kept with their store order; it is read while the account exists.
    let created_by = if project.by_name.is_empty() {
        users::Entity::find()
            .filter(users::Column::Pid.eq(project.by_pid))
            .one(db)
            .await?
            .map_or_default(|user| user.name)
    } else {
        project.by_name
    };
    Ok(ProjectResponse {
        pid: project.pid.to_string(),
        name: project.name,
        store_order: records.store_orders.get(&project.id).cloned(),
        billing_day: today.to_string(),
        client,
        currency: project.currency,
        status: project.status,
        description: project.description,
        created_at: timestamp(project.created_at),
        created_by,
        agreed_amount: project.initial_amount,
        pending,
        tax_rate: project.tax_rate_bp,
        changes: records
            .changes
            .iter()
            .map(|change| ChangeResponse {
                pid: change.pid.to_string(),
                at: timestamp(change.created_at),
                by: change.by_name.clone(),
                delta: change.delta,
                reason: change.reason.clone(),
                bill_period: services::changed_for(change),
            })
            .collect(),
        instalments: records
            .instalments
            .iter()
            .map(|instalment| InstalmentResponse {
                pid: instalment.pid.to_string(),
                title: instalment.title.clone(),
                period: records.period(instalment.id),
                amount: instalment.amount,
                due: instalment.due_on.map(|day| day.to_string()),
                held: records.held(instalment),
                overdue: records.covered(instalment.id) < instalment.amount
                    && is_late(instalment, today),
            })
            .collect(),
        payments: records
            .payments
            .iter()
            .map(|payment| records.payment_response(payment))
            .collect(),
        applications,
        messages,
    })
}

/// What became of the mail of each notice, read from its mail jobs.
struct Delivery {
    /// Job statuses by the public id a job names: a notice, a reminder or a transfer.
    statuses: HashMap<String, Vec<String>>,
    reminders: HashMap<i64, Uuid>,
    transfers: HashMap<i64, Uuid>,
}

#[derive(FromQueryResult)]
struct MailJob {
    named: Option<String>,
    status: String,
}

impl Delivery {
    async fn load<C: ConnectionTrait>(db: &C, notices: &[project_notices::Model]) -> Result<Self> {
        let reminder_ids: Vec<i64> = notices.iter().filter_map(|n| n.reminder_id).collect();
        let reminders: HashMap<i64, Uuid> = payment_reminders::Entity::find()
            .filter(payment_reminders::Column::Id.eq_any(reminder_ids))
            .all(db)
            .await?
            .into_iter()
            .map(|row| (row.id, row.pid))
            .collect();
        let transfer_ids: Vec<i64> = notices.iter().filter_map(|n| n.transfer_id).collect();
        let transfers: HashMap<i64, Uuid> = bank_transfers::Entity::find()
            .filter(bank_transfers::Column::Id.eq_any(transfer_ids))
            .all(db)
            .await?
            .into_iter()
            .map(|row| (row.id, row.pid))
            .collect();
        let named: Vec<String> = notices
            .iter()
            .map(|notice| notice.pid.to_string())
            .chain(reminders.values().map(ToString::to_string))
            .chain(transfers.values().map(ToString::to_string))
            .collect();
        let jobs = MailJob::find_by_statement(Statement::from_sql_and_values(
            db.get_database_backend(),
            "SELECT coalesce(args->>'notice', args->>'reminder', args->>'transfer') AS named, status              FROM jobs WHERE kind IN ('mail.project_notice', 'mail.payment_reminder', 'mail.bank_transfer')              AND coalesce(args->>'notice', args->>'reminder', args->>'transfer') = ANY($1)",
            [Value::from(named)],
        ))
        .all(db)
        .await?;
        let mut statuses: HashMap<String, Vec<String>> = HashMap::new();
        for job in jobs {
            if let Some(named) = job.named {
                statuses.entry(named).or_default().push(job.status);
            }
        }
        Ok(Self {
            statuses,
            reminders,
            transfers,
        })
    }

    /// The channel and delivery state of a notice: by mail when a mail job was written,
    /// `failed` when one failed, `sending` while one waits, else `delivered`; only the
    /// panel notice (`not_sent`) when no mail was written.
    fn of(&self, notice: &project_notices::Model) -> (&'static str, &'static str) {
        let named = notice
            .reminder_id
            .and_then(|id| self.reminders.get(&id))
            .or_else(|| notice.transfer_id.and_then(|id| self.transfers.get(&id)))
            .map_or_else(|| notice.pid.to_string(), ToString::to_string);
        let Some(statuses) = self.statuses.get(&named) else {
            return ("notification", "not_sent");
        };
        let status = if statuses.iter().any(|status| status == "failed") {
            "failed"
        } else if statuses.iter().any(|status| status != "done") {
            "sending"
        } else {
            "delivered"
        };
        ("email", status)
    }
}

#[derive(Clone, Copy)]
pub enum SortKey {
    Name,
    Client,
    Total,
    Paid,
    Pending,
    NextDue,
}

impl SortKey {
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        Some(match value {
            "name" => Self::Name,
            "client" => Self::Client,
            "total" => Self::Total,
            "paid" => Self::Paid,
            "pending" => Self::Pending,
            "nextDue" => Self::NextDue,
            _ => return None,
        })
    }

    const fn column(self) -> &'static str {
        match self {
            Self::Name => "lower(p.name)",
            Self::Client => "lower(o.name)",
            Self::Total => "t.total",
            Self::Paid => "t.paid",
            Self::Pending => PENDING,
            Self::NextDue => "t.next_due",
        }
    }
}

pub struct PageQuery<'a> {
    pub status: &'a str,
    pub search: &'a str,
    pub sort: SortKey,
    pub descending: bool,
    pub page: u32,
    pub size: u32,
}

#[derive(FromQueryResult)]
struct SummaryRow {
    pid: Uuid,
    name: String,
    currency: String,
    status: String,
    client: String,
    total: i64,
    paid: i64,
    pending: i64,
    overdue: i64,
    next_due: Option<NaiveDate>,
    store_order: Option<String>,
}

impl SummaryRow {
    fn response(self) -> ProjectSummaryResponse {
        ProjectSummaryResponse {
            pid: self.pid.to_string(),
            name: self.name,
            currency: self.currency,
            status: self.status,
            client: self.client,
            total: self.total,
            paid: self.paid,
            pending: self.pending,
            overdue: self.overdue,
            next_due: self.next_due.map(|day| day.to_string()),
            store_order: self.store_order,
        }
    }
}

#[derive(FromQueryResult)]
struct StatusRow {
    status: String,
    count: i64,
}

#[derive(FromQueryResult)]
struct CountRow {
    count: i64,
}

/// The number of the store order paid through project `p`.
const STORE_ORDER: &str =
    "(SELECT s.number FROM store_orders s WHERE s.project_id = p.id) AS store_order";

const LISTED: &str = "FROM projects p JOIN organizations o ON o.id = p.organization_id \
    JOIN project_totals t ON t.project_id = p.id \
    WHERE p.status = $1 AND (p.name ILIKE $2 OR o.name ILIKE $2)";

/// # Errors
///
/// On a database error.
pub async fn project_page<C: ConnectionTrait>(
    db: &C,
    query: PageQuery<'_>,
) -> Result<ProjectPageResponse> {
    let backend = db.get_database_backend();
    let filter: [Value; 2] = [
        query.status.into(),
        contains_pattern(query.search.trim()).into(),
    ];
    let direction = if query.descending { "DESC" } else { "ASC" };
    let sql = format!(
        "SELECT p.pid, p.name, p.currency, p.status, o.name AS client, t.total, t.paid, \
         {PENDING} AS pending, t.overdue, t.next_due, {STORE_ORDER} {LISTED} \
         ORDER BY {} {direction} NULLS LAST, p.id LIMIT $3 OFFSET $4",
        query.sort.column()
    );
    let offset = i64::from(query.page - 1) * i64::from(query.size);
    let mut values = filter.to_vec();
    values.extend([i64::from(query.size).into(), offset.into()]);
    let rows = SummaryRow::find_by_statement(Statement::from_sql_and_values(backend, sql, values))
        .all(db)
        .await?;
    let total = CountRow::find_by_statement(Statement::from_sql_and_values(
        backend,
        format!("SELECT count(*) AS count {LISTED}"),
        filter,
    ))
    .one(db)
    .await?
    .map_or(0, |row| row.count);
    let mut counts = StatusCounts::default();
    for row in StatusRow::find_by_statement(Statement::from_string(
        backend,
        "SELECT status, count(*) AS count FROM projects GROUP BY status",
    ))
    .all(db)
    .await?
    {
        match row.status.as_str() {
            "ongoing" => counts.ongoing = row.count,
            "on_hold" => counts.on_hold = row.count,
            "completed" => counts.completed = row.count,
            _ => {}
        }
    }
    Ok(ProjectPageResponse {
        items: rows.into_iter().map(SummaryRow::response).collect(),
        total,
        counts,
    })
}

/// Every project of one client, running ones first and the newest first within a status.
///
/// # Errors
///
/// On a database error.
pub async fn client_projects<C: ConnectionTrait>(
    db: &C,
    organization_id: i64,
) -> Result<Vec<ProjectSummaryResponse>> {
    let sql = format!(
        "SELECT p.pid, p.name, p.currency, p.status, o.name AS client, t.total, t.paid, \
         {PENDING} AS pending, t.overdue, t.next_due, {STORE_ORDER} \
         FROM projects p JOIN organizations o ON o.id = p.organization_id \
         JOIN project_totals t ON t.project_id = p.id WHERE p.organization_id = $1 \
         ORDER BY CASE p.status WHEN 'ongoing' THEN 0 WHEN 'on_hold' THEN 1 ELSE 2 END, p.id DESC"
    );
    let rows = SummaryRow::find_by_statement(Statement::from_sql_and_values(
        db.get_database_backend(),
        sql,
        [organization_id.into()],
    ))
    .all(db)
    .await?;
    Ok(rows.into_iter().map(SummaryRow::response).collect())
}

#[derive(FromQueryResult)]
struct DayNet {
    currency: String,
    day: NaiveDate,
    net: i64,
}

/// Payments received per currency over a range, in buckets of days, weeks or months, and
/// what is still due per currency.
///
/// Revenue is every project payment of any method, a balance payment included, before tax
/// and less reversals, by its payment day (`paid_on`, a billing-zone day). Money put on a
/// balance is not revenue until it pays a bill, so balance entries are not read. The months
/// shown are those of the range; "this month" and "last month" are the month of the range's
/// last day and the one before it. Only currencies with a payment in the range are listed.
///
/// # Errors
///
/// On a database error.
pub async fn revenue<C: ConnectionTrait>(
    db: &C,
    range: &Range,
    bucket: Bucket,
) -> Result<RevenueResponse> {
    let today = billing_settings::Model::today(db).await?;
    let from = range.from.unwrap_or(range.to);
    let last_month_start = services::period_of(range.to)
        .checked_sub_months(Months::new(1))
        .unwrap_or(from);
    let read_from = from.min(last_month_start);
    let rows = DayNet::find_by_statement(Statement::from_sql_and_values(
        db.get_database_backend(),
        "SELECT currency, paid_on AS day, sum(amount)::bigint AS net \
         FROM project_payments WHERE paid_on >= $1 AND paid_on <= $2 \
         GROUP BY currency, paid_on",
        [read_from.into(), range.to.into()],
    ))
    .all(db)
    .await?;

    let mut by_currency: BTreeMap<String, Vec<(NaiveDate, i64)>> = BTreeMap::new();
    for row in rows {
        by_currency
            .entry(row.currency)
            .or_default()
            .push((row.day, row.net));
    }
    let month_key = |day: NaiveDate| day.format("%Y-%m").to_string();
    let this_month = services::period_of(range.to);
    let mut currencies: Vec<(i64, CurrencyRevenueResponse)> = by_currency
        .into_iter()
        .filter_map(|(currency, days)| {
            let inside: Vec<(NaiveDate, i64)> = days
                .iter()
                .copied()
                .filter(|(day, _)| *day >= from)
                .collect();
            if inside.is_empty() {
                return None;
            }
            let in_month = |start: NaiveDate| -> i64 {
                days.iter()
                    .filter(|(day, _)| services::period_of(*day) == start)
                    .map(|(_, net)| net)
                    .sum()
            };
            let series = |bucket: Bucket| {
                let mut nets: BTreeMap<NaiveDate, i64> = BTreeMap::new();
                let mut start = bucket.start(from);
                while start <= range.to {
                    nets.insert(start, 0);
                    start = bucket.next(start);
                }
                for (day, net) in &inside {
                    *nets.entry(bucket.start(*day)).or_insert(0) += net;
                }
                nets
            };
            let moved: i64 = inside.iter().map(|(_, net)| net.abs()).sum();
            let response = CurrencyRevenueResponse {
                months: series(Bucket::Month)
                    .into_iter()
                    .map(|(start, net)| MonthNetResponse {
                        month: month_key(start),
                        net,
                    })
                    .collect(),
                buckets: series(bucket)
                    .into_iter()
                    .map(|(start, net)| BucketNetResponse {
                        start: start.to_string(),
                        net,
                    })
                    .collect(),
                total: inside.iter().map(|(_, net)| net).sum(),
                this_month: in_month(this_month),
                last_month: in_month(
                    this_month
                        .checked_sub_months(Months::new(1))
                        .unwrap_or(this_month),
                ),
                currency,
            };
            Some((moved, response))
        })
        .collect();
    currencies.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.currency.cmp(&b.1.currency)));

    Ok(RevenueResponse {
        range: range.response("paid_on", Some(bucket)),
        currencies: currencies.into_iter().map(|(_, item)| item).collect(),
        due: due_totals(db, today).await?,
    })
}

#[derive(FromQueryResult)]
struct DueTotal {
    currency: String,
    due: i64,
    overdue: i64,
}

/// The Billing > Due list summed per currency.
async fn due_totals<C: ConnectionTrait>(db: &C, today: NaiveDate) -> Result<Vec<DueTotalResponse>> {
    let rows = DueTotal::find_by_statement(Statement::from_sql_and_values(
        db.get_database_backend(),
        "SELECT p.currency, sum(i.amount - c.covered)::bigint AS due, \
         coalesce(sum(i.amount - c.covered) FILTER (WHERE i.due_on < $1), 0)::bigint AS overdue \
         FROM instalments i JOIN projects p ON p.id = i.project_id \
         CROSS JOIN LATERAL (SELECT coalesce(sum(a.amount), 0) AS covered \
             FROM payment_allocations a WHERE a.instalment_id = i.id) c \
         WHERE p.status = 'ongoing' AND i.removed_at IS NULL AND i.due_on IS NOT NULL \
         AND i.amount > c.covered GROUP BY p.currency ORDER BY p.currency",
        [today.into()],
    ))
    .all(db)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| DueTotalResponse {
            currency: row.currency,
            due: row.due,
            overdue: row.overdue,
        })
        .collect())
}

/// What is due on running projects and everything paid so far.
///
/// # Errors
///
/// On a database error.
/// `full_bank` is for those who may manage settings; others see only the account's ending.
pub async fn overview<C: ConnectionTrait>(
    db: &C,
    full_bank: bool,
    range: &Range,
) -> Result<BillingOverviewResponse> {
    let all = projects::Entity::find().all(db).await?;
    let records = Records::load(db, &all).await?;
    let clients = directory(db, Some(all.iter().map(|p| p.organization_id).collect())).await?;
    let today = billing_settings::Model::today(db).await?;
    let projects: HashMap<i64, &projects::Model> = all.iter().map(|p| (p.id, p)).collect();
    let client_name = |project: &projects::Model| {
        clients
            .get(&project.organization_id)
            .map_or_else(String::new, |client| client.name.clone())
    };

    let mut due: Vec<DueItemResponse> = records
        .open_dated(&projects)
        .map(|(project, instalment, day, remaining)| DueItemResponse {
            project_pid: project.pid.to_string(),
            project: project.name.clone(),
            store_order: records.store_orders.get(&project.id).cloned(),
            client: client_name(project),
            currency: project.currency.clone(),
            instalment_pid: instalment.pid.to_string(),
            title: instalment.title.clone(),
            period: records.period(instalment.id),
            due: day.to_string(),
            remaining,
            overdue: day < today,
        })
        .collect();
    due.sort_by(|a, b| a.due.cmp(&b.due));

    let mut payments: Vec<&project_payments::Model> = records.payments.iter().collect();
    payments.sort_by_key(|payment| (payment.paid_on, payment.id));
    let history = payments
        .into_iter()
        .rev()
        .filter(|payment| range.from.is_none_or(|from| payment.paid_on >= from))
        .filter(|payment| payment.paid_on <= range.to)
        .filter_map(|payment| {
            let project = projects.get(&payment.project_id)?;
            Some(HistoryItemResponse {
                project_pid: project.pid.to_string(),
                project: project.name.clone(),
                store_order: records.store_orders.get(&project.id).cloned(),
                client: client_name(project),
                currency: project.currency.clone(),
                payment: records.payment_response(payment),
            })
        })
        .collect();
    let bank = crate::company::bank_transfer(db).await?;
    Ok(BillingOverviewResponse {
        range: range.response("paid_on", None),
        due,
        transfers: super::transfers::project_transfers(db).await?,
        history,
        bank_transfer: BankTransferResponse {
            on: bank.on,
            instructions: bank.instructions,
            holder: bank.holder,
            bank_name: bank.bank_name,
            account_number: if full_bank {
                bank.account_number
            } else {
                let count = bank.account_number.chars().count();
                bank.account_number
                    .chars()
                    .skip(count.saturating_sub(4))
                    .collect()
            },
            ifsc: bank.ifsc,
            upi_id: bank.upi_id,
            swift: bank.swift,
        },
    })
}

/// # Errors
///
/// On a database error.
/// `gateways` are the online gateways that are on; a project offers each only in the
/// currencies it takes.
pub async fn panel_projects<C: ConnectionTrait>(
    db: &C,
    organization_id: i64,
    gateways: Gateways<'_>,
) -> Result<Vec<PanelProjectResponse>> {
    let projects = projects::Model::of_organization(db, organization_id).await?;
    let records = Records::load(db, &projects).await?;
    // Nothing is owed on a store order that was cancelled or refunded; unless it is still paid
    // in full, its project would show the money returned as owed and is left out (`store.md`).
    let closed: HashSet<i64> = store_orders::Entity::find()
        .filter(store_orders::Column::OrganizationId.eq(organization_id))
        .filter(store_orders::Column::Status.ne("open"))
        .all(db)
        .await?
        .into_iter()
        .filter(|order| {
            let rows = records.allocations.iter();
            let rows = rows.filter(|row| row.project_id == order.project_id);
            Paid::of(order, rows).at.is_none()
        })
        .map(|order| order.project_id)
        .collect();
    let projects: Vec<projects::Model> = projects
        .into_iter()
        .filter(|project| !closed.contains(&project.id))
        .collect();
    let today = billing_settings::Model::today(db).await?;
    let mut transfers = super::transfers::panel_transfers(db, &projects).await?;
    Ok(projects
        .iter()
        .map(|project| PanelProjectResponse {
            pid: project.pid.to_string(),
            name: project.name.clone(),
            store_order: records.store_orders.get(&project.id).cloned(),
            status: project.status.clone(),
            currency: project.currency.clone(),
            agreed_at: timestamp(project.created_at),
            initial_amount: project.initial_amount,
            tax_basis_points: project.tax_rate_bp,
            gateways: if project.status == "completed" {
                Vec::new()
            } else {
                gateways.taking(&project.currency)
            },
            international: false,
            transfers: transfers.remove(&project.id).unwrap_or_default(),
            changes: records
                .changes
                .iter()
                .filter(|change| change.project_id == project.id)
                .map(|change| PanelChangeResponse {
                    pid: change.pid.to_string(),
                    at: timestamp(change.created_at),
                    delta: change.delta,
                    reason: change.reason.clone(),
                    bill_period: services::changed_for(change),
                })
                .collect(),
            instalments: records
                .instalments
                .iter()
                .filter(|instalment| instalment.project_id == project.id)
                .map(|instalment| records.panel_instalment(project, instalment, today))
                .collect(),
        })
        .collect())
}

/// # Errors
///
/// On a database error.
pub async fn notifications<C: ConnectionTrait>(
    db: &C,
    organization_id: i64,
) -> Result<Vec<NotificationResponse>> {
    let projects: HashMap<i64, projects::Model> =
        projects::Model::of_organization(db, organization_id)
            .await?
            .into_iter()
            .map(|project| (project.id, project))
            .collect();
    let orders: HashMap<i64, store_orders::Model> = store_orders::Entity::find()
        .filter(store_orders::Column::ProjectId.eq_any(projects.keys().copied()))
        .all(db)
        .await?
        .into_iter()
        .map(|order| (order.project_id, order))
        .collect();
    let notices = notices(db, projects.keys().copied().collect()).await?;
    let transfer_ids: Vec<i64> = notices.iter().filter_map(|n| n.transfer_id).collect();
    let transfers: HashMap<i64, bank_transfers::Model> = bank_transfers::Entity::find()
        .filter(bank_transfers::Column::Id.eq_any(transfer_ids))
        .all(db)
        .await?
        .into_iter()
        .map(|row| (row.id, row))
        .collect();
    Ok(notices
        .into_iter()
        .filter_map(|notice| {
            let transfer = notice.transfer_id.and_then(|id| transfers.get(&id));
            let project = projects.get(&notice.project_id)?;
            let kind = match notice.kind.as_str() {
                "amount_changed" => "amountChanged",
                "payment_received" => "paymentReceived",
                "payment_reversed" => "paymentReversed",
                "project_created" => "projectCreated",
                "transfer_rejected" => "transferRejected",
                "payment_due" => "paymentDue",
                "service_bill" => "serviceBill",
                _ => return None,
            };
            let order = orders.get(&project.id);
            Some(NotificationResponse {
                pid: notice.pid.to_string(),
                at: timestamp(notice.created_at),
                read: notice.read_at.is_some(),
                project_pid: project.pid.to_string(),
                project_name: project.name.clone(),
                store_order: order.map(|order| order.number.clone()),
                store_order_pid: order.map(|order| order.pid.to_string()),
                currency: project.currency.clone(),
                kind: kind.to_owned(),
                from: notice.from_amount,
                to: notice.to_amount,
                amount: notice.amount,
                method: notice.method,
                due_on: notice.due_on.map(|day| day.to_string()),
                reason: transfer.and_then(|row| row.reason.clone()),
                reference: transfer.map(|row| row.reference.clone()),
            })
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use chrono::{DateTime, Utc};
    use uuid::Uuid;

    use super::*;

    fn entry(
        currency: &str,
        seq: i64,
        at: &str,
        amount: i64,
        after: i64,
    ) -> balance_entries::Model {
        balance_entries::Model {
            created_at: at.parse::<DateTime<Utc>>().unwrap().into(),
            id: seq,
            pid: Uuid::new_v4(),
            organization_id: 1,
            currency: currency.to_owned(),
            seq,
            amount,
            balance_after: after,
            kind: "adjustment".to_owned(),
            payment_id: None,
            subject: None,
            reason: None,
            by_pid: None,
            by_name: String::new(),
            request_key: None,
            source_key: None,
        }
    }

    fn bounds(start: Option<&str>, end: &str) -> Bounds {
        Bounds {
            start: start.map(|at| at.parse().unwrap()),
            end: end.parse().unwrap(),
        }
    }

    #[test]
    fn a_range_shows_the_balance_before_it_and_after_it() {
        let history = vec![
            entry("INR", 4, "2027-03-20T10:00:00Z", -300, 1_700),
            entry("INR", 3, "2027-03-10T10:00:00Z", 500, 2_000),
            entry("INR", 2, "2027-02-10T10:00:00Z", 1_000, 1_500),
            entry("INR", 1, "2027-01-10T10:00:00Z", 500, 500),
            entry("USD", 1, "2027-03-11T10:00:00Z", 70, 70),
            entry("EUR", 1, "2027-05-01T10:00:00Z", 10, 10),
        ];
        let march = bounds(Some("2027-03-01T00:00:00Z"), "2027-04-01T00:00:00Z");
        let summary = balance_summary(&history, &march);
        let line = |currency: &str| {
            summary
                .iter()
                .find(|line| line.currency == currency)
                .unwrap()
        };
        let inr = line("INR");
        assert_eq!(
            (inr.opening, inr.money_in, inr.out, inr.closing),
            (1_500, 500, 300, 1_700)
        );
        let usd = line("USD");
        assert_eq!((usd.opening, usd.money_in, usd.closing), (0, 70, 70));
        assert!(summary.iter().all(|line| line.currency != "EUR"));
        assert_eq!(entries_in(history.clone(), &march).len(), 3);

        let february = bounds(Some("2027-02-01T00:00:00Z"), "2027-03-01T00:00:00Z");
        let inr = &balance_summary(&history, &february)[0];
        assert_eq!(
            (inr.opening, inr.money_in, inr.closing),
            (500, 1_000, 1_500)
        );

        let all = bounds(None, "2027-12-31T00:00:00Z");
        let inr = balance_summary(&history, &all).remove(1);
        assert_eq!((inr.opening, inr.closing), (0, 1_700));
        assert_eq!(entries_in(history, &all).len(), 6);
    }
}
