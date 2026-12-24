//! The tour API contract.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TourResponse {
    /// The newest release whose steps the person has seen; `0` for a person with no record,
    /// who gets the whole tour.
    pub seen_version: i16,
    /// The ids of the steps seen, in tour order.
    pub steps: Vec<String>,
    /// When the person left the tour early (UTC); a skip counts as done.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub dismissed_at: Option<String>,
}

/// Exactly one of the three fields is given.
#[derive(Debug, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TourInput {
    #[serde(default)]
    #[ts(optional)]
    pub step_id: Option<String>,
    #[serde(default)]
    #[ts(optional)]
    pub skip: Option<bool>,
    #[serde(default)]
    #[ts(optional)]
    pub mark_all_seen: Option<bool>,
}
