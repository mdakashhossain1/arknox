//! The attention API contract: what needs an organization's owner or admin, decided by the
//! server. Amounts are minor units of `currency`; days are `YYYY-MM-DD` in the billing time zone.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// One item. `kind` says which of the optional fields are present:
///
/// - `instalment_overdue`, `payment_due`: `projectPid`, `projectName`, `instalmentPid`,
///   `amount` (still to pay, with tax), `currency`, `dueOn`
/// - `balance_low`: `currency`, `available`, `needed`, `nextBillOn`
/// - `service_ending`: `servicePid`, `name`, `endsOn`
#[derive(Debug, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AttentionItemResponse {
    /// Names the item for a dismissal; stable while the cause stays.
    pub key: String,
    pub kind: String,
    /// `high`, `medium` or `low`.
    pub severity: String,
    pub dismissible: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub project_pid: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub project_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub instalment_pid: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub service_pid: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub amount: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub available: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub needed: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub currency: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub due_on: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub next_bill_on: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub ends_on: Option<String>,
}

/// `until` may only shorten the time the server would hide the item for.
#[derive(Debug, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DismissInput {
    /// An RFC 3339 time.
    #[serde(default)]
    #[ts(optional)]
    pub until: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DismissResponse {
    pub key: String,
    /// When the item may show again (UTC).
    pub until: String,
}
