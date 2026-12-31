//! The billing API contract; it mirrors the `projects` and `balance` types of the
//! panel and the admin app.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::staff::MoneyResponse;
use crate::range::RangeResponse;

#[derive(Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CreatedResponse {
    pub pid: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ClientResponse {
    pub pid: String,
    pub name: String,
    pub email: String,
    pub customer: bool,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AutoPay {
    pub hosting: bool,
    pub projects: bool,
}

#[derive(Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct BalanceLineResponse {
    pub pid: String,
    pub at: String,
    pub kind: String,
    pub currency: String,
    #[ts(type = "number")]
    pub amount: i64,
    #[ts(type = "number")]
    pub after: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub subject: Option<String>,
    /// The number of the store order (`SO-00001`) the project belongs to. The apps show their own
    /// translated name of it instead of the project's.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub store_order: Option<String>,
    /// The month (`2027-01`) of the monthly service bill this entry pays or reverses; the
    /// subject ends with it.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub bill_period: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub method: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub by: Option<String>,
}

/// One currency of a ledger over a range, in minor units: `opening + money_in - out = closing`.
#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct BalanceRangeResponse {
    pub currency: String,
    #[ts(type = "number")]
    pub opening: i64,
    #[ts(type = "number")]
    pub money_in: i64,
    /// Money taken out, as a positive number.
    #[ts(type = "number")]
    pub out: i64,
    #[ts(type = "number")]
    pub closing: i64,
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ClientBalanceResponse {
    pub client: ClientResponse,
    /// The balance now, whatever the range.
    pub balances: Vec<MoneyResponse>,
    pub range: RangeResponse,
    /// Opening, money in and out, and closing balance per currency over the range.
    pub summary: Vec<BalanceRangeResponse>,
    pub auto_pay: AutoPay,
    pub entries: Vec<BalanceLineResponse>,
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct BalanceSummaryResponse {
    pub client: ClientResponse,
    pub balances: Vec<MoneyResponse>,
    pub last_at: String,
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct WalletResponse {
    /// The balance now, whatever the range.
    pub balances: Vec<MoneyResponse>,
    pub range: RangeResponse,
    pub summary: Vec<BalanceRangeResponse>,
    pub auto_pay: AutoPay,
    pub gateways: Vec<String>,
    /// The currencies money can be added in through `gateways`.
    pub gateway_currencies: Vec<String>,
    /// Each gateway that is on, with the currencies it takes.
    pub gateway_offers: Vec<GatewayOffer>,
    pub international: bool,
    /// Bank transfers to the balance that wait for staff, and those rejected in the last
    /// 30 days.
    pub deposits: Vec<PanelDepositResponse>,
    pub entries: Vec<BalanceLineResponse>,
    /// Today in the company's billing time zone, so the screens judge "due" and "overdue" as
    /// the server does, not by the browser's date.
    pub billing_day: String,
}

#[derive(Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct GatewayOffer {
    pub gateway: String,
    pub currencies: Vec<String>,
    /// The most one order may be, in minor units of its currency.
    pub max_amount: i64,
}

#[derive(Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ProjectSummaryResponse {
    pub pid: String,
    pub name: String,
    /// The number of the store order (`SO-00001`) the project belongs to. The apps show their own
    /// translated name of it instead of the project's.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub store_order: Option<String>,
    pub currency: String,
    pub status: String,
    pub client: String,
    #[ts(type = "number")]
    pub total: i64,
    #[ts(type = "number")]
    pub paid: i64,
    /// Before tax; nothing for a cancelled or refunded store order.
    #[ts(type = "number")]
    pub pending: i64,
    #[ts(type = "number")]
    pub overdue: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub next_due: Option<String>,
}

/// The keys are the status names, so they are not camel case.
#[derive(Debug, Default, Serialize, Deserialize, TS)]
pub struct StatusCounts {
    #[ts(type = "number")]
    pub ongoing: i64,
    #[ts(type = "number")]
    pub on_hold: i64,
    #[ts(type = "number")]
    pub completed: i64,
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ProjectPageResponse {
    pub items: Vec<ProjectSummaryResponse>,
    #[ts(type = "number")]
    pub total: i64,
    pub counts: StatusCounts,
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChargedResponse {
    #[ts(type = "number")]
    pub amount: i64,
    pub currency: String,
    pub rate: f64,
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PaymentResponse {
    pub pid: String,
    /// The receipt number, such as `RCT-00042`; a reversal has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub receipt: Option<String>,
    pub number: String,
    pub date: String,
    #[ts(type = "number")]
    pub amount: i64,
    #[ts(type = "number")]
    pub tax: i64,
    pub tax_rate: i32,
    pub method: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub reference: Option<String>,
    pub by: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub charged: Option<ChargedResponse>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub extra: Option<MoneyResponse>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub reverses: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub reversed_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub reason: Option<String>,
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ApplicationResponse {
    pub payment_pid: String,
    pub instalment_pid: String,
    #[ts(type = "number")]
    pub amount: i64,
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChangeResponse {
    pub pid: String,
    pub at: String,
    pub by: String,
    #[ts(type = "number")]
    pub delta: i64,
    pub reason: String,
    /// The month (`2027-01`) of the monthly service bill the server made the change for.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub bill_period: Option<String>,
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct InstalmentResponse {
    pub pid: String,
    pub title: String,
    /// For a monthly service bill, its month (`2027-01`); the title ends with it unless
    /// staff renamed the bill, and the apps write the month out in the reader's language.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub period: Option<String>,
    #[ts(type = "number")]
    pub amount: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub due: Option<String>,
    pub held: bool,
    /// Something is still owed and the due day is before the server's billing day.
    pub overdue: bool,
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MessageResponse {
    pub pid: String,
    pub at: String,
    pub channel: String,
    pub kind: String,
    pub to: String,
    pub status: String,
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ProjectResponse {
    pub pid: String,
    pub name: String,
    /// The number of the store order (`SO-00001`) the project belongs to. The apps show their own
    /// translated name of it instead of the project's.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub store_order: Option<String>,
    pub client: ClientResponse,
    pub currency: String,
    pub status: String,
    pub description: String,
    pub created_at: String,
    pub created_by: String,
    #[ts(type = "number")]
    pub agreed_amount: i64,
    /// What is still to be paid before tax; nothing for a cancelled or refunded store order.
    #[ts(type = "number")]
    pub pending: i64,
    pub tax_rate: i32,
    pub changes: Vec<ChangeResponse>,
    pub instalments: Vec<InstalmentResponse>,
    pub payments: Vec<PaymentResponse>,
    pub applications: Vec<ApplicationResponse>,
    pub messages: Vec<MessageResponse>,
    /// Today in the company's billing time zone; a payment may not be dated after it.
    pub billing_day: String,
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DueItemResponse {
    pub project_pid: String,
    pub project: String,
    /// The number of the store order (`SO-00001`) the project belongs to. The apps show their own
    /// translated name of it instead of the project's.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub store_order: Option<String>,
    pub client: String,
    pub currency: String,
    pub instalment_pid: String,
    pub title: String,
    /// For a monthly service bill, its month (`2027-01`); the title ends with it unless
    /// staff renamed the bill, and the apps write the month out in the reader's language.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub period: Option<String>,
    pub due: String,
    #[ts(type = "number")]
    pub remaining: i64,
    pub overdue: bool,
}

/// Money received on projects and still to collect, for the admin home page.
///
/// Each currency stands alone: amounts are never added across currencies.
#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RevenueResponse {
    pub range: RangeResponse,
    /// Currencies with a payment in the range, the one with most money moved first.
    pub currencies: Vec<CurrencyRevenueResponse>,
    /// Currencies with money still due on running projects.
    pub due: Vec<DueTotalResponse>,
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CurrencyRevenueResponse {
    pub currency: String,
    /// One point per month of the range, oldest first; a month without payments is 0.
    pub months: Vec<MonthNetResponse>,
    /// One point per bucket of the range (`range.bucket`), oldest first, zero filled.
    pub buckets: Vec<BucketNetResponse>,
    /// The net of the whole range.
    #[ts(type = "number")]
    pub total: i64,
    #[ts(type = "number")]
    pub this_month: i64,
    #[ts(type = "number")]
    pub last_month: i64,
}

/// Payments received in one bucket before tax, less reversals, in minor units.
#[derive(Serialize, TS)]
pub struct BucketNetResponse {
    /// The first day of the bucket, `YYYY-MM-DD`.
    pub start: String,
    #[ts(type = "number")]
    pub net: i64,
}

/// Payments received in one month before tax, less reversals, in minor units.
#[derive(Serialize, TS)]
pub struct MonthNetResponse {
    /// `YYYY-MM`.
    pub month: String,
    #[ts(type = "number")]
    pub net: i64,
}

/// What dated instalments of running projects still need, before tax, in minor units.
#[derive(Serialize, TS)]
pub struct DueTotalResponse {
    pub currency: String,
    /// Everything due, the late part included.
    #[ts(type = "number")]
    pub due: i64,
    /// The part whose due day has passed.
    #[ts(type = "number")]
    pub overdue: i64,
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct HistoryItemResponse {
    pub project_pid: String,
    pub project: String,
    /// The number of the store order (`SO-00001`) the project belongs to. The apps show their own
    /// translated name of it instead of the project's.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub store_order: Option<String>,
    pub client: String,
    pub currency: String,
    pub payment: PaymentResponse,
}

#[derive(Default, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct BankTransferResponse {
    pub on: bool,
    pub instructions: String,
    pub holder: String,
    pub bank_name: String,
    pub account_number: String,
    pub ifsc: String,
    pub upi_id: String,
    pub swift: String,
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct BillingOverviewResponse {
    /// What the range resolved to; it narrows `history` only.
    pub range: RangeResponse,
    pub due: Vec<DueItemResponse>,
    pub transfers: Vec<TransferResponse>,
    pub history: Vec<HistoryItemResponse>,
    pub bank_transfer: BankTransferResponse,
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TaxResponse {
    pub tax_rate: i32,
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PanelChangeResponse {
    pub pid: String,
    pub at: String,
    #[ts(type = "number")]
    pub delta: i64,
    pub reason: String,
    /// The month (`2027-01`) of the monthly service bill the server made the change for.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub bill_period: Option<String>,
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PaidResponse {
    pub at: String,
    pub method: String,
    pub charged: MoneyResponse,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub exchange_rate: Option<f64>,
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct FromBalanceResponse {
    #[ts(type = "number")]
    pub amount: i64,
    #[ts(type = "number")]
    pub charged: i64,
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PanelInstalmentResponse {
    pub pid: String,
    pub title: String,
    /// For a monthly service bill, its month (`2027-01`); the title ends with it unless
    /// staff renamed the bill, and the apps write the month out in the reader's language.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub period: Option<String>,
    #[ts(type = "number")]
    pub amount: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub due_on: Option<String>,
    #[ts(type = "number")]
    pub covered: i64,
    pub held: bool,
    /// Not fully paid and the due day is before the server's billing day.
    pub overdue: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub paid: Option<PaidResponse>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub from_balance: Option<FromBalanceResponse>,
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PanelProjectResponse {
    pub pid: String,
    pub name: String,
    /// The number of the store order (`SO-00001`) the project belongs to. The apps show their own
    /// translated name of it instead of the project's.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub store_order: Option<String>,
    pub status: String,
    pub currency: String,
    pub agreed_at: String,
    #[ts(type = "number")]
    pub initial_amount: i64,
    pub tax_basis_points: i32,
    pub gateways: Vec<String>,
    pub international: bool,
    /// Bank transfers for this project that wait for staff.
    pub transfers: Vec<PanelTransferResponse>,
    pub changes: Vec<PanelChangeResponse>,
    pub instalments: Vec<PanelInstalmentResponse>,
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct NotificationResponse {
    pub pid: String,
    pub at: String,
    pub read: bool,
    pub project_pid: String,
    pub project_name: String,
    /// The number of the store order (`SO-00001`) the project belongs to. The apps show their own
    /// translated name of it instead of the project's.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub store_order: Option<String>,
    /// That order's public id, for its page: a closed order's project is not shown any more.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub store_order_pid: Option<String>,
    pub currency: String,
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub from: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub to: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub amount: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub method: Option<String>,
    /// A payment reminder: the bill's due day.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub due_on: Option<String>,
    /// A rejected bank transfer: the reason staff gave and the client's reference.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub reference: Option<String>,
}

#[derive(Deserialize)]
pub struct ProjectQuery {
    pub status: Option<String>,
    pub search: Option<String>,
    pub sort: Option<String>,
    pub descending: Option<bool>,
    pub page: Option<u32>,
    #[serde(rename = "pageSize")]
    pub page_size: Option<u32>,
}

#[derive(Deserialize)]
#[serde(untagged)]
pub enum ClientInput {
    Existing { pid: String },
    New { name: String, email: String },
}

#[derive(Deserialize)]
pub struct AdvanceInput {
    pub amount: i64,
    pub method: String,
    pub title: String,
    pub reference: Option<String>,
}

#[derive(Deserialize)]
pub struct TermsInput {
    pub title: String,
    pub amount: i64,
    pub due: Option<String>,
}

#[derive(Deserialize)]
pub struct NewProjectInput {
    pub client: ClientInput,
    pub name: String,
    pub currency: String,
    pub amount: i64,
    pub advance: Option<AdvanceInput>,
    #[serde(default)]
    pub instalments: Vec<TermsInput>,
}

#[derive(Deserialize)]
pub struct DetailsInput {
    pub name: String,
    pub description: String,
}

#[derive(Deserialize)]
pub struct StatusInput {
    pub status: String,
}

#[derive(Deserialize)]
pub struct AmountChangeInput {
    pub delta: i64,
    pub reason: String,
}

#[derive(Deserialize)]
pub struct ChargedInput {
    pub amount: i64,
    pub currency: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PaymentInput {
    pub amount: i64,
    pub date: String,
    pub method: String,
    pub reference: Option<String>,
    pub instalment_pid: Option<String>,
    pub title: Option<String>,
    pub charged: Option<ChargedInput>,
    pub code: Option<String>,
}

#[derive(Deserialize)]
pub struct ReversalInput {
    pub reason: String,
    pub code: String,
}

#[derive(Deserialize)]
pub struct BalanceChangeInput {
    pub kind: String,
    pub currency: String,
    pub amount: i64,
    pub reason: String,
    pub code: String,
}

#[derive(Deserialize)]
pub struct TaxInput {
    pub rate: i64,
}

#[derive(Deserialize)]
pub struct FiscalYearInput {
    pub month: i64,
    pub code: String,
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct FiscalYearResponse {
    /// The month a financial year starts in, 1 to 12.
    pub month: i16,
    pub time_zone: String,
}

#[derive(Deserialize)]
pub struct ReadInput {
    pub pids: Vec<String>,
}

/// A client's request to add money through a gateway.
#[derive(Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct GatewayOrderInput {
    pub gateway: String,
    #[ts(type = "number")]
    pub amount: i64,
    pub currency: String,
}

/// A client's request to pay a project through a gateway. The amount includes tax; the
/// server works out what it covers. `instalment` is paid first when given.
#[derive(Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ProjectGatewayOrderInput {
    pub gateway: String,
    #[ts(type = "number")]
    pub amount: i64,
    pub currency: String,
    #[serde(default)]
    pub instalment: Option<String>,
}

/// An order opened at a gateway. `keyId` and `order` are what the gateway's checkout
/// needs; the money is credited only when the gateway confirms the payment to the
/// server, and `paid` turns true then.
#[derive(Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct GatewayOrderResponse {
    pub pid: String,
    pub gateway: String,
    pub key_id: String,
    pub order: String,
    #[ts(type = "number")]
    pub amount: i64,
    pub currency: String,
    pub paid: bool,
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paid_at: Option<String>,
    /// Cashfree's checkout session for an unpaid order; Razorpay's checkout needs none.
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
    /// `sandbox` or `production` for a Cashfree order, which its checkout needs.
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
}

/// A published exchange rate held for staff.
///
/// Rates are units of `currency` per US dollar in millionths. `previousRateMicros` is the rate it was measured against and
/// `changeBp` the move from it in basis points; both are missing for a currency's first
/// rate. `storedRateMicros` is what conversion would use after a rejection.
#[derive(Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RateHoldResponse {
    pub pid: String,
    pub currency: String,
    #[ts(type = "number")]
    pub rate_micros: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(type = "number | undefined")]
    pub previous_rate_micros: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(type = "number | undefined")]
    pub change_bp: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(type = "number | undefined")]
    pub stored_rate_micros: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stored_rated_at: Option<String>,
    pub source: String,
    pub rated_at: String,
    pub held_at: String,
    /// `pending`, `confirmed`, `rejected` or `superseded`.
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decided_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

#[derive(Deserialize)]
pub struct RateConfirmInput {
    pub code: String,
}

#[derive(Deserialize)]
pub struct RateRejectInput {
    pub reason: String,
    pub code: String,
}

/// Money a gateway took that no balance shows (`payments-razorpay.md`).
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct UncreditedPaymentResponse {
    pub pid: String,
    pub client: ClientResponse,
    #[ts(type = "number")]
    pub amount: i64,
    pub currency: String,
    /// `order_paid` or `amount_differs`.
    pub why: String,
    /// What the order asked for, and its currency.
    #[ts(type = "number")]
    pub asked: i64,
    pub asked_currency: String,
    /// The gateway's id of this payment.
    pub payment: String,
    /// The payment that paid the order, when one did.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub paid_by: Option<String>,
    pub arrived_at: String,
    /// What the gateway reported as refunded of it, and the newest refund.
    #[ts(type = "number")]
    pub refunded: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub refunded_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub refund: Option<String>,
    /// The gateway reported a dispute of it.
    pub disputed: bool,
    /// The client's balance in this currency now; only while waiting.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub balance: Option<i64>,
    /// `waiting`, `credited` or `refunded`.
    pub status: String,
    /// What was added to the balance.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub credited: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub decided_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub decided_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub note: Option<String>,
}

#[derive(Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CreditPaymentInput {
    #[serde(default)]
    #[ts(optional)]
    pub note: Option<String>,
    pub code: String,
}

#[derive(Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RefundedPaymentInput {
    /// The refund's id at the gateway, such as `rfnd_X`.
    pub refund: String,
    pub code: String,
}

/// A refund or dispute a gateway reported of money that was added to a balance
/// (`payments-razorpay.md`).
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct GatewayReversalResponse {
    pub pid: String,
    pub client: ClientResponse,
    /// `refund` or `dispute`.
    pub kind: String,
    /// What went back at the gateway.
    #[ts(type = "number")]
    pub amount: i64,
    pub currency: String,
    /// The gateway's id of the refund or dispute.
    pub reference: String,
    pub reported_at: String,
    /// The gateway's id of the payment, what it added to the balance and when.
    pub payment: String,
    #[ts(type = "number")]
    pub added: i64,
    pub added_at: String,
    /// `open` (a dispute not decided yet), `waiting`, `taken` or `closed`.
    pub status: String,
    /// What was taken back from the balance.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub taken: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub decided_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub decided_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub note: Option<String>,
}

/// What taking the money back would do now. Without `after` it cannot be taken back.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TakeBackPreviewResponse {
    /// What would be taken: never more than is left of what the payment added; zero when all
    /// of it was taken back already.
    #[ts(type = "number")]
    pub take: i64,
    #[ts(type = "number")]
    pub balance: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub after: Option<i64>,
    /// The balance's payments that would be reversed.
    pub bills: Vec<TakeBackBillResponse>,
    /// What staff took out of the balance since the money came. It may have been this money.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub staff_took: Option<StaffTookResponse>,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TakeBackBillResponse {
    #[serde(flatten)]
    pub line: BalanceLineResponse,
    /// Whether what it paid is owed again; not for a refunded store order.
    pub owed: bool,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct StaffTookResponse {
    #[ts(type = "number")]
    pub amount: i64,
    /// The newest of them.
    pub at: String,
}

/// `take`, `balance` and `bills` (their `pid`s) repeat the preview the Owner saw; when they no
/// longer hold, nothing is done (`changed`).
#[derive(Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TakeBackInput {
    #[ts(type = "number")]
    pub take: i64,
    #[ts(type = "number")]
    pub balance: i64,
    pub bills: Vec<String>,
    #[serde(default)]
    #[ts(optional)]
    pub note: Option<String>,
    pub code: String,
}

#[derive(Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CloseReversalInput {
    pub reason: String,
    pub code: String,
}

/// A part of a project a waiting transfer would pay; no instalment for the part not
/// scheduled yet. `amount` is before tax.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TransferPartResponse {
    pub instalment_pid: Option<String>,
    pub title: String,
    /// For a monthly service bill, its month (`2027-01`); the title ends with it unless
    /// staff renamed the bill, and the apps write the month out in the reader's language.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub period: Option<String>,
    #[ts(type = "number")]
    pub amount: i64,
    pub settles: bool,
}

/// A waiting bank transfer as the client sees it; `amount` is before tax.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PanelTransferResponse {
    pub pid: String,
    #[ts(type = "number")]
    pub amount: i64,
    pub reference: String,
    pub parts: Vec<TransferPartResponse>,
}

/// A bank transfer to the balance as the client sees it.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PanelDepositResponse {
    pub pid: String,
    #[ts(type = "number")]
    pub amount: i64,
    pub currency: String,
    pub reference: String,
    /// `pending` or `rejected`.
    pub status: String,
    pub at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub reason: Option<String>,
}

/// The file a client sent with a transfer.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TransferFileResponse {
    pub name: String,
    pub content_type: String,
}

/// What a client reported and what staff decided; the same for project transfers and
/// money to the balance.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TransferDecisionResponse {
    pub pid: String,
    pub currency: String,
    pub reference: String,
    pub submitted_at: String,
    pub status: String,
    /// Another transfer or recorded payment already has this reference.
    pub duplicate: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub received: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub decided_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub decided_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub file: Option<TransferFileResponse>,
}

/// A project transfer for staff. `amount` is before tax; `amount + tax` was claimed.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TransferResponse {
    #[serde(flatten)]
    pub decision: TransferDecisionResponse,
    pub project_pid: String,
    pub project: String,
    /// The number of the store order (`SO-00001`) the project belongs to. The apps show their own
    /// translated name of it instead of the project's.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub store_order: Option<String>,
    pub client: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub instalment_pid: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub instalment: Option<String>,
    /// For a monthly service bill, its month (`2027-01`), as on instalments.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub instalment_period: Option<String>,
    #[ts(type = "number")]
    pub amount: i64,
    #[ts(type = "number")]
    pub tax: i64,
}

/// Money to a client's balance by transfer, for staff.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DepositTransferResponse {
    #[serde(flatten)]
    pub decision: TransferDecisionResponse,
    pub client: ClientResponse,
    #[ts(type = "number")]
    pub amount: i64,
}

#[derive(Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ApproveTransferInput {
    #[ts(type = "number")]
    pub received: i64,
    #[serde(default)]
    pub code: Option<String>,
}

#[derive(Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RejectTransferInput {
    pub reason: String,
}

#[derive(Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ClientTransfersInput {
    pub on: bool,
    pub code: String,
}

/// Automatic payment reminders: on or off, every how many days, and how many days before a
/// due day a bill is listed.
#[derive(Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ReminderSettingsDto {
    pub on: bool,
    pub every_days: i32,
    pub days_before: i32,
}

/// One row of the client's payment report: a project payment (or its reversal), or money
/// added to the balance. `amount` includes tax and is negative for a reversal.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PaymentReportRow {
    /// `payment`, `reversal` or `deposit`.
    pub kind: String,
    pub pid: String,
    pub date: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub project_pid: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub project: Option<String>,
    /// The number of the store order (`SO-00001`) the project belongs to. The apps show their own
    /// translated name of it instead of the project's.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub store_order: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub receipt: Option<String>,
    pub method: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub reference: Option<String>,
    #[ts(type = "number")]
    pub amount: i64,
    #[ts(type = "number")]
    pub tax: i64,
    pub currency: String,
    pub reversed: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PaymentReportQuery {
    pub range: Option<String>,
    pub from: Option<String>,
    pub to: Option<String>,
    pub project: Option<String>,
    /// The page, from 1.
    pub page: Option<u64>,
    /// Rows to a page; up to 500, which is also the default.
    pub per_page: Option<u64>,
}

#[derive(Debug, Deserialize)]
pub struct ReceiptQuery {
    pub lang: Option<String>,
}

/// Settings › Payments, read only (`payments-razorpay.md`, "Settings › Payments").
#[derive(Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PaymentSettingsResponse {
    pub cashfree: CashfreeStatus,
    pub razorpay: RazorpayStatus,
}

/// What the API host has set for Cashfree. Never a secret or a secret's length.
#[derive(Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CashfreeStatus {
    pub on: bool,
    /// `sandbox` or `production`; missing while off.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    pub live_allowed: bool,
    /// The app id's last four characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app_id_end: Option<String>,
    pub secret_key_set: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
    pub webhook_path: String,
    pub events: Vec<String>,
    pub currencies: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(type = "number")]
    pub max_amount: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_credited: Option<String>,
}

/// What the API host has set for Razorpay. Never a secret or a secret's length.
#[derive(Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RazorpayStatus {
    pub on: bool,
    /// `test` or `live`, from the key id's prefix; missing while off.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    pub live_allowed: bool,
    /// The key id's last four characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key_id_end: Option<String>,
    pub webhook_secret_set: bool,
    /// The full webhook address, when the API's public address is known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
    pub webhook_path: String,
    pub events: Vec<String>,
    pub currencies: Vec<String>,
    /// The largest single payment, in minor units of any currency.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(type = "number")]
    pub max_amount: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_credited: Option<String>,
    /// Payments taken that no balance shows and staff have not decided yet.
    #[ts(type = "number")]
    pub uncredited: i64,
    #[serde(rename = "projectUnpaid30d")]
    #[ts(type = "number")]
    pub project_unpaid_30d: i64,
}

/// A new monthly service for a client organization (`seo-service.md`).
#[derive(Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct NewServiceInput {
    pub client_pid: String,
    pub name: String,
    pub currency: String,
    #[ts(type = "number")]
    pub monthly_amount: i64,
    /// `YYYY-MM-DD`.
    pub starts_on: String,
    pub billing_day: i16,
}

#[derive(Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ServiceEditInput {
    pub name: String,
    #[ts(type = "number")]
    pub monthly_amount: i64,
    pub billing_day: i16,
    /// Also re-price the latest bill when nothing of it is paid yet.
    #[serde(default)]
    pub apply_to_open_bill: bool,
}

#[derive(Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ServiceQuery {
    pub client: Option<String>,
    pub status: Option<String>,
}

/// One month's bill of a service. Amounts are in the service's currency, in minor units;
/// `amount` and `paid` are before tax, `gross` with it.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ServiceBillResponse {
    pub pid: String,
    /// The first day of the month billed, `YYYY-MM-DD`.
    pub period: String,
    pub bill_on: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub due_on: Option<String>,
    #[ts(type = "number")]
    pub amount: i64,
    #[ts(type = "number")]
    pub gross: i64,
    #[ts(type = "number")]
    pub paid: i64,
    /// `open`, `paid` or `removed` (taken off the project by staff).
    pub status: String,
    pub instalment_pid: String,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ServiceResponse {
    pub pid: String,
    pub name: String,
    pub client: ClientResponse,
    pub currency: String,
    #[ts(type = "number")]
    pub monthly_amount: i64,
    pub tax_rate_bp: i32,
    pub billing_day: i16,
    pub due_days: i16,
    pub starts_on: String,
    /// The next bill date while the service is active or paused.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub next_bill_on: Option<String>,
    /// `active`, `paused` or `ended`.
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub ended_on: Option<String>,
    /// The project that holds the bills, once the first bill is made.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub project_pid: Option<String>,
    /// What the open bills still cost, with tax.
    #[ts(type = "number")]
    pub owed: i64,
    pub open_bills: u32,
    pub created_at: String,
    pub by: String,
    pub bills: Vec<ServiceBillResponse>,
}
