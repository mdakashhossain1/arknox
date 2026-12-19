//! Daily exchange rates from ExchangeRate-API's open access endpoint
//! (<https://www.exchangerate-api.com/docs/free>): free, no key, updated once a day.
//!
//! Rates are fetched outside any money transaction and kept in `exchange_rates`;
//! auto-pay reads that table and never waits on the network. A rate older than the
//! maximum age is refused, so a failed fetch only skips converted bills.
//!
//! A new rate more than about 20% away from the stored one is not stored: it is held,
//! and no balance in that currency pays a converted bill until staff confirm or reject
//! it (decision 13 of `billing-backend.md`). Same-currency auto-pay is not affected.

use std::time::Duration;

use chrono::{DateTime, Utc};
use loco_rs::prelude::*;
use sea_orm::{prelude::Decimal, DatabaseTransaction, TransactionTrait};
use serde::Deserialize;
use serde_json::{Map, Value};
use uuid::Uuid;

use crate::{
    billing::{conflict, Actor},
    models::{
        audit_logs::{self, StaffEvent},
        balance_entries,
        exchange_rate_holds::{self, NewHold, CONFIRMED, PENDING, REJECTED, SUPERSEDED},
        exchange_rates,
    },
    money::currencies,
    staff_access::not_found,
};

/// Stored on every converted payment as `fx_source`.
pub const SOURCE: &str = "exchangerate-api";

const TIMEOUT: Duration = Duration::from_secs(10);
/// The whole answer is a few kilobytes; anything far larger is not a rate list.
const BODY_LIMIT: usize = 256 * 1024;
/// A published time this far ahead of ours is refused.
const FUTURE_LIMIT_MINUTES: i64 = 10;
const MICROS: i64 = 1_000_000;
/// Matches the table's check: at most a billion units per US dollar.
const MAX_MICROS: i64 = 1_000_000_000_000_000;
/// A new rate is held when the larger of it and the stored rate is more than 1.2 times
/// the smaller, so the limit is the same whichever way the rate is quoted.
const JUMP_LIMIT_BP: i128 = 12_000;
/// Keeps refreshes and staff decisions one at a time; reading rates is not blocked.
const LOCK_RATES: &str = "LOCK TABLE exchange_rates IN SHARE ROW EXCLUSIVE MODE";

#[derive(Deserialize)]
struct Answer {
    result: String,
    base_code: String,
    time_last_update_unix: i64,
    rates: Map<String, Value>,
}

/// One day's rates as the provider published them.
#[derive(Debug, PartialEq, Eq)]
pub struct Published {
    pub rated_at: DateTime<Utc>,
    /// Currency code and local units per US dollar in millionths, allow-list only.
    pub rates: Vec<(String, i64)>,
}

fn refused(why: &str) -> Error {
    Error::Message(format!("exchange rates refused: {why}"))
}

/// Units per dollar in millionths, rounded half up; `None` for anything that is not a
/// positive number within the table's range.
fn micros(value: &Value) -> Option<i64> {
    let text = value.as_number()?.to_string();
    let units = text
        .parse::<Decimal>()
        .ok()
        .or_else(|| Decimal::from_scientific(&text).ok())?;
    let micros = i64::try_from(units.checked_mul(Decimal::from(MICROS))?.round()).ok()?;
    (1..=MAX_MICROS).contains(&micros).then_some(micros)
}

/// Reads an answer of `GET /v6/latest/USD`. Only currencies on the allow-list are
/// kept, and a value that is not a positive number is left out.
///
/// # Errors
///
/// When the answer is not a successful list of US dollar rates, its time is far in the
/// future, or it holds no usable rate.
pub fn parse(body: &[u8], now: DateTime<Utc>) -> Result<Published> {
    let answer: Answer =
        serde_json::from_slice(body).map_err(|_| refused("not the expected answer"))?;
    if answer.result != "success" {
        return Err(refused("the provider did not answer success"));
    }
    if answer.base_code != "USD" {
        return Err(refused("the base is not USD"));
    }
    let rated_at = DateTime::from_timestamp(answer.time_last_update_unix, 0)
        .ok_or_else(|| refused("no valid time"))?;
    if rated_at > now + chrono::Duration::minutes(FUTURE_LIMIT_MINUTES) {
        return Err(refused("the time is in the future"));
    }
    let rates: Vec<(String, i64)> = currencies()
        .filter(|code| *code != "USD")
        .filter_map(|code| Some((code.to_owned(), micros(answer.rates.get(code)?)?)))
        .collect();
    if rates.is_empty() {
        return Err(refused("no usable rate"));
    }
    Ok(Published { rated_at, rates })
}

async fn download(url: &str) -> Result<Vec<u8>> {
    let client = reqwest::Client::builder()
        .timeout(TIMEOUT)
        .redirect(reqwest::redirect::Policy::none())
        .user_agent("arknox-api")
        .build()
        .map_err(|err| Error::Message(format!("exchange rates: {err}")))?;
    let mut response = client
        .get(url)
        .send()
        .await
        .map_err(|err| Error::Message(format!("exchange rates: {}", err.without_url())))?;
    if !response.status().is_success() {
        return Err(refused(&format!("status {}", response.status().as_u16())));
    }
    let mut body = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|err| Error::Message(format!("exchange rates: {}", err.without_url())))?
    {
        if body.len() + chunk.len() > BODY_LIMIT {
            return Err(refused("the answer is too large"));
        }
        body.extend_from_slice(&chunk);
    }
    Ok(body)
}

/// Whether a new rate moved too far from the stored one to be used without staff.
#[must_use]
pub fn jumps(stored_micros: i64, new_micros: i64) -> bool {
    let (small, large) = if stored_micros <= new_micros {
        (stored_micros, new_micros)
    } else {
        (new_micros, stored_micros)
    };
    i128::from(large) * 10_000 > i128::from(small) * JUMP_LIMIT_BP
}

/// What a refresh did with the published rates.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Kept {
    /// Currencies whose stored rate changed.
    pub stored: usize,
    /// Currencies whose new rate waits for staff.
    pub held: usize,
}

/// `95.500000`: units per US dollar with six decimals.
fn rate_text(micros: i64) -> String {
    format!("{}.{:06}", micros / MICROS, micros % MICROS)
}

/// `INR 95.000000>120.000000 (+26.32%)`, the change measured from the rate it was
/// compared with, or `INR first 95.000000` for a currency's first rate.
fn change_text(currency: &str, previous: Option<i64>, new: i64) -> String {
    let Some(previous) = previous else {
        return format!("{currency} first {}", rate_text(new));
    };
    let bp = change_bp(previous, new);
    let sign = if bp < 0 { "-" } else { "+" };
    let bp = bp.unsigned_abs();
    format!(
        "{currency} {}>{} ({sign}{}.{:02}%)",
        rate_text(previous),
        rate_text(new),
        bp / 100,
        bp % 100
    )
}

/// The change from `previous` to `new` in basis points, rounded half away from zero.
#[must_use]
pub fn change_bp(previous: i64, new: i64) -> i64 {
    let difference = (i128::from(new) - i128::from(previous)) * 10_000;
    let previous = i128::from(previous.max(1));
    let rounded = (difference.abs() * 2 + previous) / (previous * 2);
    i64::try_from(if difference < 0 { -rounded } else { rounded }).unwrap_or(i64::MAX)
}

/// The rate a new one jumped from: the stored rate or the day rate, whichever moved
/// further. `None` when it is within the limit of both.
fn jumped_from(stored: &exchange_rates::Model, new: i64) -> Option<i64> {
    [Some(stored.per_usd_micros), stored.day_micros]
        .into_iter()
        .flatten()
        .filter(|reference| jumps(*reference, new))
        .max_by_key(|reference| change_bp(*reference, new).unsigned_abs())
}

/// Whether any client has had money in this currency.
async fn clients_hold(txn: &DatabaseTransaction, currency: &str) -> Result<bool> {
    Ok(balance_entries::Entity::find()
        .filter(balance_entries::Column::Currency.eq(currency))
        .one(txn)
        .await?
        .is_some())
}

/// Keeps the published rates that are newer than what is stored, in one transaction.
///
/// A rate is held instead when it jumps from the stored rate or from the day rate, or
/// when it is the first rate of a currency that clients already hold. While a hold is
/// pending nothing is stored for that currency; a newer rate that would be held again
/// replaces the hold, and one within the limit waits with it.
///
/// # Errors
///
/// On a database error; nothing is kept then.
pub async fn keep(db: &DatabaseConnection, published: &Published) -> Result<Kept> {
    let txn = db.begin().await?;
    txn.execute_unprepared(LOCK_RATES).await?;
    let mut kept = Kept::default();
    for (currency, micros) in &published.rates {
        let stored = exchange_rates::Entity::find_by_id(currency.as_str())
            .one(&txn)
            .await?;
        let pending = exchange_rate_holds::Model::pending(&txn, currency).await?;
        if pending
            .as_ref()
            .is_some_and(|hold| published.rated_at <= hold.rated_at.to_utc())
        {
            continue;
        }
        let reference = match &stored {
            None if pending.is_none() && !clients_hold(&txn, currency).await? => {
                exchange_rates::Model::store(&txn, currency, *micros, SOURCE, published.rated_at)
                    .await?;
                kept.stored += 1;
                continue;
            }
            None => None,
            Some(stored) if published.rated_at <= stored.rated_at.to_utc() => continue,
            Some(stored) => match jumped_from(stored, *micros) {
                Some(reference) => Some(reference),
                None if pending.is_none() => {
                    exchange_rates::Model::store(
                        &txn,
                        currency,
                        *micros,
                        SOURCE,
                        published.rated_at,
                    )
                    .await?;
                    kept.stored += 1;
                    continue;
                }
                None => continue,
            },
        };
        let mut target = change_text(currency, reference, *micros);
        if let Some(hold) = pending {
            target.push_str("; replaces ");
            target.push_str(&rate_text(hold.per_usd_micros));
            hold.decide(&txn, SUPERSEDED, None, None).await?;
        }
        exchange_rate_holds::Model::create(
            &txn,
            NewHold {
                currency,
                per_usd_micros: *micros,
                previous_micros: reference,
                source: SOURCE,
                rated_at: published.rated_at,
            },
        )
        .await?;
        audit_logs::Model::record_staff(
            &txn,
            StaffEvent {
                action: "exchange_rate_held",
                target: Some(target),
                ..Default::default()
            },
        )
        .await?;
        tracing::warn!(currency = %currency, "a new exchange rate is held for staff");
        kept.held += 1;
    }
    txn.commit().await?;
    Ok(kept)
}

/// Fetches today's rates and keeps them as [`keep`] does.
///
/// # Errors
///
/// When the provider cannot be reached, answers an error, or sends something that is
/// not a rate list; nothing is stored then.
pub async fn refresh(db: &DatabaseConnection, url: &str) -> Result<Kept> {
    let body = download(url).await?;
    let published = parse(&body, Utc::now())?;
    keep(db, &published).await
}

/// Locks the rates, then the hold; refuses one that is already closed.
async fn pending_hold(txn: &DatabaseTransaction, pid: Uuid) -> Result<exchange_rate_holds::Model> {
    txn.execute_unprepared(LOCK_RATES).await?;
    let hold = exchange_rate_holds::Model::lock_by_pid(txn, pid)
        .await?
        .ok_or_else(not_found)?;
    if hold.status != PENDING {
        return Err(conflict("already_decided"));
    }
    Ok(hold)
}

/// Staff accept a held rate: it becomes the stored rate unless a newer one already is,
/// and converted bills may use the currency again.
///
/// # Errors
///
/// `not_found`, `already_decided`, or a database error.
pub async fn confirm(txn: &DatabaseTransaction, actor: Actor<'_>, pid: Uuid) -> Result<()> {
    let hold = pending_hold(txn, pid).await?;
    let stored = exchange_rates::Model::store(
        txn,
        &hold.currency,
        hold.per_usd_micros,
        &hold.source,
        hold.rated_at.to_utc(),
    )
    .await?;
    let mut target = change_text(&hold.currency, hold.previous_micros, hold.per_usd_micros);
    if !stored {
        target.push_str("; a newer rate stays");
    }
    let mut event = actor.event("exchange_rate_confirmed", None);
    event.target = Some(target);
    hold.decide(txn, CONFIRMED, actor.staff.map(|person| person.id), None)
        .await?;
    audit_logs::Model::record_staff(txn, event).await?;
    Ok(())
}

/// Staff refuse a held rate: the stored rate stays as it was when the rate was held,
/// and converted bills may use the currency again while that rate is fresh.
///
/// # Errors
///
/// `not_found`, `already_decided`, or a database error.
pub async fn reject(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    pid: Uuid,
    reason: &str,
) -> Result<()> {
    let hold = pending_hold(txn, pid).await?;
    let mut event = actor.event("exchange_rate_rejected", None);
    event.target = Some(change_text(
        &hold.currency,
        hold.previous_micros,
        hold.per_usd_micros,
    ));
    event.reason = Some(reason.to_owned());
    hold.decide(
        txn,
        REJECTED,
        actor.staff.map(|person| person.id),
        Some(reason.to_owned()),
    )
    .await?;
    audit_logs::Model::record_staff(txn, event).await?;
    Ok(())
}
