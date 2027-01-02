//! The identity-verification API contract (`docs/specs/kyc-verification.md`). Amounts are in
//! minor units of their currency; times are UTC.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::kyc::service::{KycSettings, Verification};

/// One check as its owner sees it. A link is present only while the session waits.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ProofResponse {
    pub pid: String,
    /// `pending`, `verified`, `failed`, `expired` or `denied`.
    pub status: String,
    pub documents: Vec<String>,
    /// Why a check failed, as a code.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub error_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub masked_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub authorize_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(type = "string", optional)]
    pub session_expires_at: Option<DateTime<Utc>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(type = "string", optional)]
    pub verified_at: Option<DateTime<Utc>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(type = "string", optional)]
    pub valid_until: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct StatusResponse {
    pub available: bool,
    pub consent_version: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub proof: Option<ProofResponse>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartInput {
    pub consent_version: String,
}

/// A person's own document, checked by its number.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OwnCheckInput {
    pub consent_version: String,
    pub kind: String,
    #[serde(default)]
    pub number: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub dob: Option<String>,
}

/// One check as staff list it: status and what was asked, never the answer.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct VerificationResponse {
    pub pid: String,
    pub kind: String,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub subject: Option<String>,
    pub documents: Vec<String>,
    #[ts(type = "number")]
    pub cost_minor: i64,
    pub currency: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub error_code: Option<String>,
    pub by_name: String,
    pub by_staff: bool,
    #[ts(type = "string")]
    pub created_at: DateTime<Utc>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(type = "string", optional)]
    pub verified_at: Option<DateTime<Utc>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(type = "string", optional)]
    pub valid_until: Option<DateTime<Utc>>,
}

impl VerificationResponse {
    #[must_use]
    pub fn new(row: &Verification) -> Self {
        Self {
            pid: row.pid.to_string(),
            kind: row.kind.clone(),
            status: row.status.clone(),
            subject: row.subject_masked.clone(),
            documents: documents(row),
            cost_minor: row.cost_minor,
            currency: row.currency.clone(),
            error_code: row.error_code.clone(),
            by_name: row.by_name.clone(),
            by_staff: row.by_staff,
            created_at: row.created_at.with_timezone(&Utc),
            verified_at: row.verified_at.map(|at| at.with_timezone(&Utc)),
            valid_until: row.valid_until.map(|at| at.with_timezone(&Utc)),
        }
    }
}

#[must_use]
pub fn documents(row: &Verification) -> Vec<String> {
    row.documents
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct EvidenceResponse {
    #[serde(flatten)]
    pub verification: VerificationResponse,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(type = "unknown", optional)]
    pub result: Option<Value>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunCheckInput {
    pub kind: String,
    #[serde(default)]
    pub number: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub dob: Option<String>,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SettingsResponse {
    pub enabled: bool,
    pub key_set: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(type = "string", optional)]
    pub key_updated_at: Option<DateTime<Utc>>,
    pub daily_cap: i32,
    pub user_hourly_cap: i32,
    pub validity_months: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(type = "string", optional)]
    pub low_balance_at: Option<DateTime<Utc>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(type = "string", optional)]
    pub provider_failed_at: Option<DateTime<Utc>>,
    #[ts(type = "number")]
    pub used_today: u64,
    #[ts(type = "number")]
    pub spent_month_minor: i64,
    pub currency: String,
    pub consent_version: String,
}

impl SettingsResponse {
    #[must_use]
    pub fn new(row: &KycSettings, used_today: u64, spent_month_minor: i64) -> Self {
        Self {
            enabled: row.enabled,
            key_set: row.authkey_sealed.is_some(),
            key_updated_at: row.authkey_updated_at.map(|at| at.with_timezone(&Utc)),
            daily_cap: row.daily_cap,
            user_hourly_cap: row.user_hourly_cap,
            validity_months: row.validity_months,
            low_balance_at: row.low_balance_at.map(|at| at.with_timezone(&Utc)),
            provider_failed_at: row.provider_failed_at.map(|at| at.with_timezone(&Utc)),
            used_today,
            spent_month_minor,
            currency: crate::kyc::CURRENCY.to_owned(),
            consent_version: crate::kyc::CONSENT_VERSION.to_owned(),
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsInput {
    pub enabled: bool,
    pub daily_cap: i32,
    pub user_hourly_cap: i32,
    pub validity_months: i32,
    #[serde(default)]
    pub authkey: Option<String>,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct StaffKycResponse {
    pub available: bool,
    pub verifications: Vec<VerificationResponse>,
}
