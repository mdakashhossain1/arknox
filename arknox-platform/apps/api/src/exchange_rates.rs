//! Daily exchange rates from ExchangeRate-API's open access endpoint
//! (<https://www.exchangerate-api.com/docs/free>): free, no key, updated once a day.
//!
//! Rates are fetched outside any money transaction and kept in `exchange_rates`;
//! auto-pay reads that table and never waits on the network. A rate older than the
//! maximum age is refused, so a failed fetch only skips converted bills.

use std::time::Duration;

use chrono::{DateTime, Utc};
use loco_rs::prelude::*;
use sea_orm::prelude::Decimal;
use serde::Deserialize;
use serde_json::{Map, Value};

use crate::{models::exchange_rates, money::currencies};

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

/// Fetches today's rates and keeps those newer than what is stored. Answers how many
/// currencies changed.
///
/// # Errors
///
/// When the provider cannot be reached, answers an error, or sends something that is
/// not a rate list; nothing is stored then.
pub async fn refresh<C: ConnectionTrait>(db: &C, url: &str) -> Result<usize> {
    let body = download(url).await?;
    let published = parse(&body, Utc::now())?;
    let mut changed = 0;
    for (currency, micros) in &published.rates {
        if exchange_rates::Model::store(db, currency, *micros, SOURCE, published.rated_at).await? {
            changed += 1;
        }
    }
    Ok(changed)
}
