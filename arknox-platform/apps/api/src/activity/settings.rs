//! How long the activity log is kept. One row, changed by an Owner.

use loco_rs::prelude::*;
use sea_orm::{ActiveValue::Set, QuerySelect};

use crate::models::_entities::activity_settings;
pub use activity_settings::Model;

pub const KEEP_DAYS: std::ops::RangeInclusive<i32> = 30..=365;
pub const ARCHIVE_MONTHS: std::ops::RangeInclusive<i32> = 3..=120;
pub const AUDIT_YEARS: std::ops::RangeInclusive<i32> = 1..=50;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rules {
    /// Days a row stays in the database after its UTC month ended.
    pub keep_days: i32,
    /// Months a file is kept after it was archived. `None` keeps every file.
    pub archive_keep_months: Option<i32>,
    /// Only a reminder of how long the audit log should stay; nothing deletes from it.
    pub audit_keep_years: Option<i32>,
}

impl From<&Model> for Rules {
    fn from(row: &Model) -> Self {
        Self {
            keep_days: row.keep_days,
            archive_keep_months: row.archive_keep_months,
            audit_keep_years: row.audit_keep_years,
        }
    }
}

impl Rules {
    #[must_use]
    pub fn are_allowed(&self) -> bool {
        KEEP_DAYS.contains(&self.keep_days)
            && self
                .archive_keep_months
                .is_none_or(|months| ARCHIVE_MONTHS.contains(&months))
            && self
                .audit_keep_years
                .is_none_or(|years| AUDIT_YEARS.contains(&years))
    }

    /// What changed, for the audit log: `keep_days: 90 -> 120; archive_keep_months: off -> 24`.
    #[must_use]
    pub fn changes_to(&self, new: &Self) -> Option<String> {
        let named = |value: Option<i32>| value.map_or_else(|| "off".to_owned(), |v| v.to_string());
        let changes: Vec<String> = [
            ("keep_days", Some(self.keep_days), Some(new.keep_days)),
            (
                "archive_keep_months",
                self.archive_keep_months,
                new.archive_keep_months,
            ),
            (
                "audit_keep_years",
                self.audit_keep_years,
                new.audit_keep_years,
            ),
        ]
        .into_iter()
        .filter(|(_, old, new)| old != new)
        .map(|(name, old, new)| format!("{name}: {} -> {}", named(old), named(new)))
        .collect();
        (!changes.is_empty()).then(|| changes.join("; "))
    }
}

/// The settings row, locked when `lock` is set and `db` is a transaction.
///
/// # Errors
///
/// On a database error.
pub async fn load<C: ConnectionTrait>(db: &C, lock: bool) -> Result<Model> {
    let find = activity_settings::Entity::find_by_id(1_i16);
    let find = if lock { find.lock_exclusive() } else { find };
    find.one(db)
        .await?
        .ok_or_else(|| Error::Message("activity_settings has no row".to_owned()))
}

/// # Errors
///
/// On a database error.
pub async fn save<C: ConnectionTrait>(db: &C, row: Model, rules: &Rules) -> Result<()> {
    let mut row = row.into_active_model();
    row.keep_days = Set(rules.keep_days);
    row.archive_keep_months = Set(rules.archive_keep_months);
    row.audit_keep_years = Set(rules.audit_keep_years);
    row.updated_at = Set(chrono::Utc::now().into());
    row.update(db).await?;
    Ok(())
}
