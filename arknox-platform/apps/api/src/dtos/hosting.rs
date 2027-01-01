//! The Hosting API contract (`docs/specs/hosting.md`). Amounts in US dollars are in cents;
//! bill amounts are in the site's currency, in minor units.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::billing::ClientResponse;

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct HealthResponse {
    /// `healthy`, `unhealthy` or `unknown`.
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub ping_ms: Option<f64>,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct UsageResponse {
    pub year: i32,
    pub month: u32,
    #[ts(type = "number")]
    pub request_count: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub avg_response_ms: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub total_time_ms: Option<f64>,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DayResponse {
    pub date: String,
    #[ts(type = "number")]
    pub request_count: u64,
}

/// What the monitor says about one month.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MonthResponse {
    pub year: i32,
    pub month: u32,
    /// The monitor's status: `accumulating`, `pending`, `unpaid`, `paid` or `other`.
    pub status: String,
    /// `not_billed`, `unpaid`, `partly_paid`, `paid` or `removed`: where the bill here stands.
    pub state: String,
    #[ts(type = "number")]
    pub total_usd: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(type = "number", optional)]
    pub base_rent_usd: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(type = "number", optional)]
    pub overage_usd: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(type = "number", optional)]
    pub storage_usd: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(type = "number", optional)]
    pub request_count: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub bill: Option<BillResponse>,
}

/// The bill made here for a month.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct BillResponse {
    pub pid: String,
    pub instalment_pid: String,
    pub currency: String,
    #[ts(type = "number")]
    pub amount: i64,
    pub tax_rate_bp: i32,
    #[ts(type = "number")]
    pub gross: i64,
    #[ts(type = "number")]
    pub paid: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub due_on: Option<String>,
    #[ts(type = "number")]
    pub usd: i64,
    #[ts(type = "number")]
    pub rate_micros: i64,
    pub rate_source: String,
    pub rated_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub remote_paid_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub mismatch: Option<String>,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DifferenceResponse {
    pub year: i32,
    pub month: u32,
    pub kind: String,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SiteResponse {
    pub pid: String,
    pub name: String,
    /// The site's host; staff also get the whole address in `monitor_url`.
    pub host: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub monitor_url: Option<String>,
    pub client: ClientResponse,
    pub currency: String,
    /// `active` or `paused`.
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub project_pid: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub health: Option<HealthResponse>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub usage: Option<UsageResponse>,
    /// The last 30 days, oldest first.
    pub daily: Vec<DayResponse>,
    /// The month in progress, with status `accumulating`.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub current: Option<MonthResponse>,
    /// Past months, newest first.
    pub history: Vec<MonthResponse>,
    /// When the answers above were read from the site.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub cached_at: Option<String>,
    /// Whether the site could not be reached at the last try.
    pub unreachable: bool,
    /// Staff only.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub billing_from: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub reconciled_at: Option<String>,
    pub differences: Vec<DifferenceResponse>,
}

#[derive(Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct NewSiteInput {
    pub client_pid: String,
    pub name: String,
    pub monitor_url: String,
    pub secret: String,
    pub currency: String,
    /// `YYYY-MM-01`; the first month to bill. The current month when left out.
    pub billing_from: Option<String>,
}

#[derive(Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SiteEditInput {
    pub name: String,
    pub monitor_url: String,
    pub status: String,
    /// Needed when the address moves to another origin.
    pub secret: Option<String>,
}

#[derive(Debug, Deserialize, TS)]
pub struct SecretInput {
    pub secret: String,
}

#[derive(Debug, Deserialize, TS)]
pub struct SiteQuery {
    pub client: Option<String>,
}
