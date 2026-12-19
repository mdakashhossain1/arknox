use std::collections::BTreeMap;

use chrono::{DateTime, Duration, FixedOffset, Utc};
use loco_rs::prelude::*;
use sea_orm::{sea_query::Expr, Statement};

pub use super::_entities::exchange_rates::{ActiveModel, Column, Entity, Model};
use crate::money::Rate;

impl ActiveModelBehavior for ActiveModel {}

/// A rate older than this pays nothing (decision 8 of `billing-backend.md`).
pub const MAX_AGE_HOURS: i64 = 36;

/// How much older than a new rate the day rate must be; the provider publishes daily.
pub const DAY_HOURS: i64 = 23;

/// A provider's time may run a little ahead of ours.
const CLOCK_SKEW_MINUTES: i64 = 10;

/// A rate that may be used now: local units per US dollar, with where and when it was
/// published.
#[derive(Debug, Clone)]
pub struct FreshRate {
    pub rate: Rate,
    pub source: String,
    pub rated_at: DateTime<FixedOffset>,
}

impl Model {
    /// Rates published within the maximum age, by currency. A missing currency has no
    /// usable rate, and nothing is guessed for it. A currency with a pending hold is left
    /// out until staff decide (decision 12 of `billing-backend.md`).
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn fresh<C: ConnectionTrait>(db: &C) -> ModelResult<BTreeMap<String, FreshRate>> {
        let now = Utc::now();
        let oldest = now - Duration::hours(MAX_AGE_HOURS);
        let newest = now + Duration::minutes(CLOCK_SKEW_MINUTES);
        let rows = Entity::find()
            .filter(Column::RatedAt.gt(oldest))
            .filter(Column::RatedAt.lte(newest))
            .filter(Expr::cust(
                "NOT EXISTS (SELECT 1 FROM exchange_rate_holds h \
                 WHERE h.currency = exchange_rates.currency AND h.status = 'pending')",
            ))
            .all(db)
            .await?;
        Ok(rows
            .into_iter()
            .filter_map(|row| {
                let rate = Rate::from_micros(row.per_usd_micros)?;
                Some((
                    row.currency,
                    FreshRate {
                        rate,
                        source: row.source,
                        rated_at: row.rated_at,
                    },
                ))
            })
            .collect())
    }

    /// Keeps the newest published rate of a currency; an older one changes nothing.
    /// Answers whether the row was written. The replaced rate becomes the day rate when
    /// it is at least [`DAY_HOURS`] older than the new one.
    ///
    /// # Errors
    ///
    /// On a database error, or a value the table refuses.
    pub async fn store<C: ConnectionTrait>(
        db: &C,
        currency: &str,
        per_usd_micros: i64,
        source: &str,
        rated_at: DateTime<Utc>,
    ) -> ModelResult<bool> {
        let written = db
            .execute_raw(Statement::from_sql_and_values(
                db.get_database_backend(),
                "INSERT INTO exchange_rates (currency, per_usd_micros, source, rated_at) \
                 VALUES ($1, $2, $3, $4) \
                 ON CONFLICT (currency) DO UPDATE SET \
                     per_usd_micros = EXCLUDED.per_usd_micros, \
                     source = EXCLUDED.source, \
                     rated_at = EXCLUDED.rated_at, \
                     fetched_at = now(), \
                     day_micros = CASE WHEN exchange_rates.rated_at <= EXCLUDED.rated_at - interval '23 hours' \
                         THEN exchange_rates.per_usd_micros ELSE exchange_rates.day_micros END, \
                     day_rated_at = CASE WHEN exchange_rates.rated_at <= EXCLUDED.rated_at - interval '23 hours' \
                         THEN exchange_rates.rated_at ELSE exchange_rates.day_rated_at END \
                 WHERE exchange_rates.rated_at < EXCLUDED.rated_at",
                [
                    currency.into(),
                    per_usd_micros.into(),
                    source.into(),
                    rated_at.into(),
                ],
            ))
            .await?;
        Ok(written.rows_affected() > 0)
    }
}
