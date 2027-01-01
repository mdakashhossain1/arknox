//! The last answers of a site's monitor, kept so staff overviews and client pages survive a
//! slow or dead site and can say how old they are.

use chrono::{Datelike, NaiveDate, Utc};
use loco_rs::prelude::*;
use sea_orm::ActiveValue::Set;
use serde::{Deserialize, Serialize};

use super::{
    sites::{monitor, Site},
    DailyCount, Health, Invoice, Invoices, Usage,
};
use crate::{models::_entities::hosting_sites, secrets::Keyring};

/// Days of requests kept for the chart.
pub const CHART_DAYS: u32 = 30;
/// A client page refreshes answers older than this.
pub const FRESH_SECONDS: i64 = 300;
/// A site that failed is not asked again by a page view for this long.
pub const RETRY_SECONDS: i64 = 60;

/// The current month's numbers and the chart, as kept in `hosting_sites.usage`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Details {
    pub year: i32,
    pub month: u32,
    pub usage: Usage,
    pub daily: Vec<DailyCount>,
    pub current: Option<Invoice>,
}

/// Whether a site's kept answers are too old to show as they are.
#[must_use]
pub fn is_stale(site: &Site) -> bool {
    site.cached_at
        .is_none_or(|at| (Utc::now() - at.with_timezone(&Utc)).num_seconds() > FRESH_SECONDS)
}

/// Whether a page view should read the site again: its answers are old, and it did not fail
/// a moment ago.
#[must_use]
pub fn due_for_refresh(site: &Site) -> bool {
    let tried_lately = site
        .cache_failed_at
        .is_some_and(|at| (Utc::now() - at.with_timezone(&Utc)).num_seconds() < RETRY_SECONDS);
    site.status == "active" && is_stale(site) && !tried_lately
}

/// Asks the site's monitor and keeps what it answers. A part that fails keeps its earlier
/// answer; when nothing answers the failure time is recorded and the failure returned.
///
/// # Errors
///
/// The first [`Failure`] when no part answered, or a database error.
pub async fn refresh<C: ConnectionTrait>(
    db: &C,
    keys: &Keyring,
    site: Site,
    today: NaiveDate,
) -> Result<Site> {
    let (year, month) = (today.year(), today.month());
    let answers = match monitor(keys, &site) {
        Ok(monitor) => {
            tokio::join!(
                monitor.health(),
                monitor.usage(year, month),
                monitor.daily_usage(CHART_DAYS),
                monitor.invoice(year, month),
                monitor.invoices(),
            )
        }
        Err(failure) => (
            Err(failure),
            Err(failure),
            Err(failure),
            Err(failure),
            Err(failure),
        ),
    };
    let (health, usage, daily, current, invoices) = answers;
    let first = [
        health.as_ref().err(),
        usage.as_ref().err(),
        daily.as_ref().err(),
        invoices.as_ref().err(),
    ]
    .into_iter()
    .flatten()
    .next()
    .copied();
    let answered = health.is_ok() || usage.is_ok() || daily.is_ok() || invoices.is_ok();
    let mut row = site.clone().into_active_model();
    if answered {
        row.cached_at = Set(Some(Utc::now().into()));
        row.cache_failed_at = Set(None);
    } else {
        row.cache_failed_at = Set(Some(Utc::now().into()));
    }
    if let Ok(health) = &health {
        row.health = Set(Some(to_json(health)?));
    }
    if let (Ok(usage), Ok(daily)) = (usage, daily) {
        let details = Details {
            year,
            month,
            usage,
            daily: daily.daily,
            current: current.ok(),
        };
        row.usage = Set(Some(to_json(&details)?));
    }
    if let Ok(invoices) = &invoices {
        row.invoices = Set(Some(to_json(invoices)?));
    }
    let site = row.update(db).await?;
    match (answered, first) {
        (false, Some(failure)) => Err(super::sites::unavailable(failure)),
        _ => Ok(site),
    }
}

fn to_json<T: Serialize>(value: &T) -> Result<serde_json::Value> {
    serde_json::to_value(value).map_err(|err| Error::Message(err.to_string()))
}

/// What a site's kept answers hold.
#[derive(Debug, Default)]
pub struct Kept {
    pub health: Option<Health>,
    pub details: Option<Details>,
    pub invoices: Option<Invoices>,
}

impl Kept {
    /// Answers that no longer fit the types (an older shape) are left out.
    #[must_use]
    pub fn of(site: &hosting_sites::Model) -> Self {
        fn read<T: serde::de::DeserializeOwned>(value: Option<&serde_json::Value>) -> Option<T> {
            value.and_then(|value| serde_json::from_value(value.clone()).ok())
        }
        Self {
            health: read(site.health.as_ref()),
            details: read(site.usage.as_ref()),
            invoices: read(site.invoices.as_ref()),
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::Kept;
    use crate::models::_entities::hosting_sites::Model;

    fn site() -> Model {
        let now = chrono::Utc::now().fixed_offset();
        Model {
            created_at: now,
            updated_at: now,
            id: 1,
            pid: uuid::Uuid::nil(),
            organization_id: 1,
            name: "Shop".into(),
            monitor_url: "https://shop.example.com".into(),
            secret_sealed: vec![],
            currency: "INR".into(),
            status: "active".into(),
            billing_from: chrono::NaiveDate::from_ymd_opt(2027, 1, 1).unwrap(),
            project_id: None,
            health: None,
            usage: None,
            invoices: None,
            cached_at: None,
            cache_failed_at: None,
            mismatches: json!([]),
            reconciled_at: None,
            by_pid: uuid::Uuid::nil(),
            by_name: String::new(),
        }
    }

    #[test]
    fn kept_answers_round_trip_and_bad_ones_are_dropped() {
        let mut site = site();
        site.health = Some(json!({"status": "healthy", "ping_ms": 3.0}));
        site.usage = Some(json!({"unexpected": true}));
        let kept = Kept::of(&site);
        assert!(kept.health.is_some());
        assert!(kept.details.is_none());
        assert!(kept.invoices.is_none());
    }

    #[test]
    fn a_site_without_answers_is_stale() {
        assert!(super::is_stale(&site()));
        let mut fresh = site();
        fresh.cached_at = Some(chrono::Utc::now().fixed_offset());
        assert!(!super::is_stale(&fresh));
    }
}
