//! The activity log as Owners read it. See `docs/specs/activity-log.md`.

use serde::{Deserialize, Deserializer, Serialize};
use ts_rs::TS;

use super::staff::NamedResponse;
use crate::{activity::Device, range::RangeResponse};

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ActivityResponse {
    pub pid: String,
    pub event: String,
    pub count: i32,
    pub first_at: String,
    pub last_at: String,
    pub actor: ActivityActorResponse,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub organization: Option<NamedResponse>,
    /// What it was about: a payment, a file, a client, a lead or a known sign-in, by event.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub subject_pid: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub network: Option<String>,
    /// ISO 3166 alpha-2.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub country: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub device: Option<Device>,
    /// Counted only: the person was past their rows of the day.
    pub over_limit: bool,
}

/// Who acted. The name is read from the account now; the log itself holds none.
#[derive(Debug, Serialize, TS)]
pub struct ActivityActorResponse {
    pub pid: String,
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub name: Option<String>,
    /// The account is deleted, so there is no name to show.
    pub gone: bool,
}

/// What became of a month whose rows are not in the list.
#[derive(Debug, Serialize, TS)]
pub struct ActivityMarkResponse {
    pub month: String,
    /// `archived`, `running`, `failed`, `deleted`, `delete_incomplete` or `nothing`.
    pub mark: String,
}

#[derive(Debug, Serialize, TS)]
pub struct ActivityPageResponse {
    pub items: Vec<ActivityResponse>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub next: Option<String>,
    /// Only with the last page, newest first.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub months: Option<Vec<ActivityMarkResponse>>,
    /// What the range resolved to; left out when the request used RFC 3339 instants.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub range: Option<RangeResponse>,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ActivityMonthResponse {
    /// `2026-08`, in UTC.
    pub month: String,
    /// `none`, `running`, `copy_only`, `ready`, `failed`, `deleting`, `delete_incomplete` or
    /// `deleted`.
    pub status: String,
    /// Names the archive for a download, once it has a file.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub pid: Option<String>,
    /// Rows still in the database, and their size there in bytes.
    #[ts(type = "number")]
    pub rows_held: i64,
    #[ts(type = "number")]
    pub held_size: i64,
    /// The month's first and last row, wherever they are now.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub first_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub last_at: Option<String>,
    /// The file that was checked last. It stays here after a deletion, as history.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub file: Option<ActivityFileResponse>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub deleted_at: Option<String>,
    /// The day a month still in the database is due for its archive.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub archive_on: Option<String>,
    /// Old enough to be deleted, and nothing else is going on with it.
    pub deletable: bool,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ActivityFileResponse {
    /// 1 for the month's first file; one higher each time a new one takes its place.
    pub version: i32,
    pub archived_at: String,
    /// In bytes.
    #[ts(type = "number")]
    pub size: i64,
    pub sha256: String,
    #[ts(type = "number")]
    pub rows: i64,
}

/// `null` where a limit is off.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ActivitySettingsResponse {
    pub keep_days: i32,
    pub archive_keep_months: Option<i32>,
    pub audit_keep_years: Option<i32>,
    pub updated_at: String,
}

/// Both limits must be sent, as a number or `null`, so none is switched off by being left out.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ActivitySettingsInput {
    pub keep_days: i32,
    #[serde(deserialize_with = "given")]
    pub archive_keep_months: Option<i32>,
    #[serde(deserialize_with = "given")]
    pub audit_keep_years: Option<i32>,
    pub code: String,
}

fn given<'de, D: Deserializer<'de>>(input: D) -> Result<Option<i32>, D::Error> {
    Option::deserialize(input)
}

#[derive(Debug, Deserialize, TS)]
pub struct CodeInput {
    pub code: String,
}

#[derive(Debug, Deserialize, TS)]
pub struct ActivityDeletionInput {
    /// `2026-08`, in UTC.
    pub months: Vec<String>,
    pub code: String,
}
