//! The staff API contract; it mirrors `apps/admin/src/data/types.ts`.

use chrono::{DateTime, FixedOffset, SecondsFormat};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::models::{
    staff,
    staff_sessions::{self, Step},
};
use crate::range::RangeResponse;

#[must_use]
pub fn timestamp(at: DateTime<FixedOffset>) -> String {
    at.to_utc().to_rfc3339_opts(SecondsFormat::Millis, true)
}

#[derive(Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct StaffResponse {
    pub pid: String,
    pub name: String,
    pub email: String,
    pub role: String,
    pub status: String,
    pub two_factor: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub last_sign_in_at: Option<String>,
    pub invited_at: String,
}

impl StaffResponse {
    #[must_use]
    pub fn new(person: &staff::Model) -> Self {
        Self {
            pid: person.pid.to_string(),
            name: person.name.clone(),
            email: person.email.clone(),
            role: person.role.clone(),
            status: person.status().as_str().to_owned(),
            two_factor: person.two_factor(),
            last_sign_in_at: person.last_sign_in_at.map(timestamp),
            invited_at: timestamp(person.invited_at),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SessionResponse {
    pub step: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub staff: Option<StaffResponse>,
    /// Epoch milliseconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub expires_at: Option<i64>,
}

impl SessionResponse {
    #[must_use]
    pub fn anonymous() -> Self {
        Self {
            step: "anonymous".to_owned(),
            staff: None,
            expires_at: None,
        }
    }

    #[must_use]
    pub fn new(person: &staff::Model, session: &staff_sessions::Model) -> Self {
        let ready = session.step() == Some(Step::Ready);
        Self {
            step: session.step.clone(),
            staff: ready.then(|| StaffResponse::new(person)),
            expires_at: ready.then(|| session.expires_at().timestamp_millis()),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, TS)]
pub struct InviteResponse {
    pub email: String,
}

#[derive(Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct VerifyResponse {
    pub session: SessionResponse,
    /// Present when a backup code was used.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub backup_codes_left: Option<u64>,
}

#[derive(Debug, Serialize, Deserialize, TS)]
pub struct AuthenticatorResponse {
    pub secret: String,
    pub uri: String,
}

#[derive(Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct BackupCodesResponse {
    pub backup_codes: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize, TS)]
pub struct MoneyResponse {
    pub currency: String,
    /// Minor units of `currency`.
    #[ts(type = "number")]
    pub amount: i64,
}

#[derive(Debug, Serialize, Deserialize, TS)]
pub struct ActorResponse {
    pub pid: String,
    pub name: String,
    pub kind: String,
}

#[derive(Debug, Serialize, Deserialize, TS)]
pub struct NamedResponse {
    pub pid: String,
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize, TS)]
pub struct AuditEventResponse {
    pub pid: String,
    pub at: String,
    pub actor: ActorResponse,
    pub action: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub organization: Option<NamedResponse>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub target: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub ip: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub amount: Option<MoneyResponse>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub claimed: Option<MoneyResponse>,
}

#[derive(Debug, Serialize, Deserialize, TS)]
pub struct AuditPageResponse {
    pub items: Vec<AuditEventResponse>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub next: Option<String>,
    /// What the range resolved to; left out when the request used RFC 3339 instants.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub range: Option<RangeResponse>,
}

#[derive(Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AccountResponse {
    #[ts(type = "number")]
    pub backup_codes_left: u64,
    pub password_changed_at: String,
    pub authenticator_since: String,
}

/// The staff home page.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OverviewResponse {
    pub totals: OverviewTotals,
    pub last_day: OverviewLastDay,
    /// What the range resolved to, and the keys and sign-ups inside it.
    pub range: RangeResponse,
    pub range_totals: OverviewRangeTotals,
    /// One point per bucket (`range.bucket`) of the range, oldest first, in billing-zone days.
    pub sign_ups: Vec<DayCount>,
    pub attention: OverviewAttention,
    /// The latest staff actions this staff member may see in the audit log.
    pub recent: Vec<AuditEventResponse>,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OverviewTotals {
    #[ts(type = "number")]
    pub users: i64,
    /// Organizations with an account, not clients staff added without one.
    #[ts(type = "number")]
    pub organizations: i64,
    #[ts(type = "number")]
    pub active_keys: i64,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OverviewLastDay {
    #[ts(type = "number")]
    pub sign_ups: i64,
    #[ts(type = "number")]
    pub keys_created: i64,
    #[ts(type = "number")]
    pub keys_revoked: i64,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OverviewRangeTotals {
    #[ts(type = "number")]
    pub sign_ups: i64,
    #[ts(type = "number")]
    pub keys_created: i64,
    #[ts(type = "number")]
    pub keys_revoked: i64,
}

#[derive(Debug, Serialize, TS)]
pub struct DayCount {
    /// The first day of the bucket, `YYYY-MM-DD`.
    pub date: String,
    #[ts(type = "number")]
    pub count: i64,
}

/// Each count is the number of clients the matching client list filter shows.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OverviewAttention {
    #[ts(type = "number")]
    pub failed_sign_ins: i64,
    #[ts(type = "number")]
    pub unverified: i64,
    #[ts(type = "number")]
    pub suspended: i64,
    /// Online payments no balance shows; only for those who may see billing.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub uncredited: Option<i64>,
    /// Refunds and lost disputes whose money is still in a balance; for the same people.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub reversals: Option<i64>,
}

#[derive(Debug, Deserialize, TS)]
pub struct ReasonInput {
    pub reason: String,
}

/// A client's account as staff see it on the client page.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ClientAccountResponse {
    pub pid: String,
    /// The client's legal name, as the client page shows it.
    pub name: String,
    pub owner: OwnerResponse,
    #[ts(type = "number")]
    pub members: u64,
    #[ts(type = "number")]
    pub active_keys: u64,
    pub created_at: String,
    /// `active` or `suspended`.
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub suspension: Option<SuspensionResponse>,
    pub people: Vec<MemberResponse>,
    pub keys: Vec<ClientKeyResponse>,
}

#[derive(Debug, Serialize, TS)]
pub struct OwnerResponse {
    pub name: String,
    pub email: String,
}

#[derive(Debug, Serialize, TS)]
pub struct SuspensionResponse {
    pub reason: String,
    /// The staff member's name.
    pub by: String,
    pub at: String,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MemberResponse {
    pub pid: String,
    pub name: String,
    pub email: String,
    pub role: String,
    pub verified: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub last_sign_in_at: Option<String>,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ClientKeyResponse {
    pub pid: String,
    pub name: String,
    pub prefix: String,
    pub created_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub last_used_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub revoked_at: Option<String>,
}

/// How many jobs have each status.
#[derive(Debug, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct JobCounts {
    #[ts(type = "number")]
    pub failed: i64,
    #[ts(type = "number")]
    pub queued: i64,
    #[ts(type = "number")]
    pub running: i64,
    #[ts(type = "number")]
    pub done: i64,
}

/// The latest run of one schedule (`daily`, `monthly` or `sweep`).
#[derive(Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleRunResponse {
    pub name: String,
    pub started_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub finished_at: Option<String>,
    /// `ok` or `failed`; missing while the run has not ended.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outcome: Option<String>,
    pub jobs_started: i32,
}

#[derive(Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct JobsSummaryResponse {
    pub counts: JobCounts,
    /// Schedules that have run at least once, in the order daily, monthly, sweep.
    pub runs: Vec<ScheduleRunResponse>,
    /// No daily run finished well in the last 26 hours.
    #[serde(rename = "noDailyRun26h")]
    pub no_daily_run_26h: bool,
    /// Every job kind, for the filter.
    pub kinds: Vec<String>,
    pub activity: ActivityHealth,
}

/// What the Operations screen warns about in the activity log.
#[derive(Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ActivityHealth {
    /// Rows that could not be written today or yesterday (UTC).
    #[ts(type = "number")]
    pub write_failures: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub last_failure_at: Option<String>,
    /// Months whose archive or deletion failed and waits for another try.
    #[ts(type = "number")]
    pub failed_months: u64,
}

/// One job. Its arguments and unique key never leave the server.
#[derive(Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct JobResponse {
    pub pid: String,
    pub kind: String,
    pub status: String,
    pub attempts: i32,
    pub created_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub started_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub finished_at: Option<String>,
    /// The last error, cut to 300 characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_error: Option<String>,
}

/// Puts the oldest failed jobs back, of one kind when `kind` is set.
#[derive(Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RetryJobsInput {
    #[ts(optional)]
    pub kind: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RetryJobsResponse {
    /// How many went back to the queue.
    pub retried: usize,
}

#[derive(Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct JobPageResponse {
    pub items: Vec<JobResponse>,
    #[ts(type = "number")]
    pub total: u64,
    #[ts(type = "number")]
    pub page: u64,
    #[ts(type = "number")]
    pub page_size: u64,
}
