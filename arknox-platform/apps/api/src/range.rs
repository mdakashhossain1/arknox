//! The date range every ranged endpoint reads (`docs/specs/date-range-filter.md`, section 4).
//!
//! A range is a pair of calendar days in the billing time zone, both ends included, given as
//! `range=<preset>` or as `from` and `to` (`YYYY-MM-DD`). Handlers never parse these
//! themselves: they call [`Range::resolve`] and read the days or the instants from it.

use axum::http::StatusCode;
use chrono::{DateTime, Datelike, Days, Duration, Months, NaiveDate, Utc};
use loco_rs::prelude::*;
use sea_orm::{FromQueryResult, Statement};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{controllers::coded_error, models::billing_settings};

/// The longest custom span, in days (5 years).
pub const MAX_SPAN_DAYS: i64 = 1830;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Preset {
    Today,
    Last7Days,
    Last30Days,
    Last3Months,
    Last6Months,
    ThisYear,
    LastYear,
    AllTime,
}

impl Preset {
    const ALL: [Self; 8] = [
        Self::Today,
        Self::Last7Days,
        Self::Last30Days,
        Self::Last3Months,
        Self::Last6Months,
        Self::ThisYear,
        Self::LastYear,
        Self::AllTime,
    ];

    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Today => "today",
            Self::Last7Days => "last_7_days",
            Self::Last30Days => "last_30_days",
            Self::Last3Months => "last_3_months",
            Self::Last6Months => "last_6_months",
            Self::ThisYear => "this_year",
            Self::LastYear => "last_year",
            Self::AllTime => "all_time",
        }
    }

    fn parse(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|preset| preset.code() == code)
    }
}

/// What one endpoint accepts and what it reads when the request names no range.
#[derive(Clone, Copy, Debug)]
pub struct Rules {
    pub default: Preset,
    /// Whether `all_time` is allowed; only where the endpoint can read from the first record.
    pub all_time: bool,
    /// Whether a lone `from` (up to today) or a lone `to` (from the start) is accepted, for
    /// endpoints that took them before the shared contract.
    pub one_sided: bool,
}

impl Rules {
    /// Flow numbers and summaries: this year, no all time.
    pub const FLOW: Self = Self {
        default: Preset::ThisYear,
        all_time: false,
        one_sided: false,
    };
    /// Lists of events: all time unless the person narrows them.
    pub const LIST: Self = Self {
        default: Preset::AllTime,
        all_time: true,
        one_sided: false,
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RangeError {
    Invalid,
    UnknownPreset,
    PresetNotAllowed,
    TooLong,
    InFuture,
}

impl RangeError {
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Invalid => "invalid_range",
            Self::UnknownPreset => "unknown_range_preset",
            Self::PresetNotAllowed => "range_preset_not_allowed",
            Self::TooLong => "range_too_long",
            Self::InFuture => "range_in_future",
        }
    }
}

impl From<RangeError> for Error {
    fn from(error: RangeError) -> Self {
        coded_error(StatusCode::BAD_REQUEST, error.code(), error.code())
    }
}

/// The three query values, as sent; empty ones count as missing.
#[derive(Clone, Copy, Debug, Default)]
pub struct Input<'a> {
    pub range: Option<&'a str>,
    pub from: Option<&'a str>,
    pub to: Option<&'a str>,
}

impl<'a> Input<'a> {
    #[must_use]
    pub fn new(
        range: Option<&'a String>,
        from: Option<&'a String>,
        to: Option<&'a String>,
    ) -> Self {
        let filled = |value: Option<&'a String>| {
            value
                .map(|text| text.trim())
                .filter(|text| !text.is_empty())
        };
        Self {
            range: filled(range),
            from: filled(from),
            to: filled(to),
        }
    }
}

/// What a range is worked out from: the billing day and the financial year start.
#[derive(Clone, Copy, Debug)]
pub struct Context {
    pub today: NaiveDate,
    pub fiscal_start_month: u32,
}

/// A resolved range. `from` is `None` only for "all time".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Range {
    pub preset: Option<Preset>,
    pub from: Option<NaiveDate>,
    pub to: NaiveDate,
    pub zone: String,
}

/// A range as instants: `start` included, `end` excluded.
#[derive(Clone, Copy, Debug)]
pub struct Bounds {
    pub start: Option<DateTime<Utc>>,
    pub end: DateTime<Utc>,
}

impl Bounds {
    /// The last instant inside the range, for filters that include their end.
    #[must_use]
    pub fn last(&self) -> DateTime<Utc> {
        self.end - Duration::microseconds(1)
    }

    #[must_use]
    pub fn holds(&self, at: DateTime<Utc>) -> bool {
        self.start.is_none_or(|start| at >= start) && at < self.end
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bucket {
    Day,
    Week,
    Month,
}

impl Bucket {
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Day => "day",
            Self::Week => "week",
            Self::Month => "month",
        }
    }

    /// The requested bucket, or day up to 92 days and month above that.
    ///
    /// # Errors
    ///
    /// When the value is not `day`, `week` or `month`.
    pub fn choose(requested: Option<&str>, range: &Range) -> Result<Self> {
        match requested.filter(|text| !text.is_empty()) {
            Some("day") => Ok(Self::Day),
            Some("week") => Ok(Self::Week),
            Some("month") => Ok(Self::Month),
            Some(_) => Err(coded_error(
                StatusCode::BAD_REQUEST,
                "invalid_request",
                "invalid_request",
            )),
            None => Ok(if range.days() <= 92 {
                Self::Day
            } else {
                Self::Month
            }),
        }
    }

    /// The first day of the bucket that holds `day`; weeks start on Monday.
    #[must_use]
    pub fn start(self, day: NaiveDate) -> NaiveDate {
        match self {
            Self::Day => day,
            Self::Week => day - Days::new(u64::from(day.weekday().num_days_from_monday())),
            Self::Month => day.with_day(1).unwrap_or(day),
        }
    }

    #[must_use]
    pub fn next(self, start: NaiveDate) -> NaiveDate {
        match self {
            Self::Day => start + Days::new(1),
            Self::Week => start + Days::new(7),
            Self::Month => start.checked_add_months(Months::new(1)).unwrap_or(start),
        }
    }
}

/// The resolved range as an endpoint answers it.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RangeResponse {
    /// `null` for all time.
    pub from: Option<String>,
    pub to: String,
    pub zone: String,
    pub preset: Option<String>,
    pub date_field: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub bucket: Option<String>,
}

fn parse_day(value: &str) -> Result<NaiveDate, RangeError> {
    let shaped = value.len() == 10
        && value.bytes().enumerate().all(|(at, byte)| {
            if matches!(at, 4 | 7) {
                byte == b'-'
            } else {
                byte.is_ascii_digit()
            }
        });
    shaped
        .then(|| NaiveDate::parse_from_str(value, "%Y-%m-%d").ok())
        .flatten()
        .ok_or(RangeError::Invalid)
}

fn year_start(day: NaiveDate, fiscal_start_month: u32) -> NaiveDate {
    let year = if day.month() >= fiscal_start_month {
        day.year()
    } else {
        day.year() - 1
    };
    NaiveDate::from_ymd_opt(year, fiscal_start_month, 1).unwrap_or(day)
}

fn months_back(today: NaiveDate, months: u32) -> NaiveDate {
    let back = today
        .checked_sub_months(Months::new(months))
        .unwrap_or(today);
    back + Days::new(1)
}

fn preset_days(preset: Preset, context: Context) -> (Option<NaiveDate>, NaiveDate) {
    let today = context.today;
    match preset {
        Preset::Today => (Some(today), today),
        Preset::Last7Days => (Some(today - Days::new(6)), today),
        Preset::Last30Days => (Some(today - Days::new(29)), today),
        Preset::Last3Months => (Some(months_back(today, 3)), today),
        Preset::Last6Months => (Some(months_back(today, 6)), today),
        Preset::ThisYear => (Some(year_start(today, context.fiscal_start_month)), today),
        Preset::LastYear => {
            let start = year_start(today, context.fiscal_start_month);
            (
                start.checked_sub_months(Months::new(12)),
                start - Days::new(1),
            )
        }
        Preset::AllTime => (None, today),
    }
}

impl Range {
    /// Works out the range of a request.
    ///
    /// # Errors
    ///
    /// The [`RangeError`] that names what is wrong with the input.
    pub fn pure(
        input: Input<'_>,
        context: Context,
        rules: Rules,
        zone: &str,
    ) -> Result<Self, RangeError> {
        let preset_range = |preset: Preset| {
            let (from, to) = preset_days(preset, context);
            Self {
                preset: Some(preset),
                from,
                to,
                zone: zone.to_owned(),
            }
        };
        if let Some(code) = input.range {
            if input.from.is_some() || input.to.is_some() {
                return Err(RangeError::Invalid);
            }
            let preset = Preset::parse(code).ok_or(RangeError::UnknownPreset)?;
            if preset == Preset::AllTime && !rules.all_time {
                return Err(RangeError::PresetNotAllowed);
            }
            return Ok(preset_range(preset));
        }
        let (from, to) = match (input.from, input.to) {
            (None, None) => return Ok(preset_range(rules.default)),
            (Some(from), Some(to)) => (Some(parse_day(from)?), parse_day(to)?),
            (Some(from), None) if rules.one_sided => {
                let from = parse_day(from)?;
                (Some(from), from.max(context.today))
            }
            (None, Some(to)) if rules.one_sided => (None, parse_day(to)?),
            _ => return Err(RangeError::Invalid),
        };
        let lone_from = input.to.is_none();
        if from.is_some_and(|from| from > to) {
            return Err(RangeError::Invalid);
        }
        if from.is_some_and(|from| from > context.today) {
            return Err(RangeError::InFuture);
        }
        let to = to.min(context.today);
        if !lone_from && from.is_some_and(|from| (to - from).num_days() + 1 > MAX_SPAN_DAYS) {
            return Err(RangeError::TooLong);
        }
        Ok(Self {
            preset: None,
            from,
            to,
            zone: zone.to_owned(),
        })
    }

    /// Reads the billing day, zone and financial year start, and works out the range.
    ///
    /// # Errors
    ///
    /// A 400 with the range error code, or a database error.
    pub async fn resolve<C: ConnectionTrait>(
        db: &C,
        input: Input<'_>,
        rules: Rules,
    ) -> Result<Self> {
        let settings = billing_settings::Model::get(db).await?;
        let context = Context {
            today: billing_settings::Model::today(db).await?,
            fiscal_start_month: u32::try_from(settings.fiscal_year_start_month)
                .ok()
                .filter(|month| (1..=12).contains(month))
                .unwrap_or(1),
        };
        Ok(Self::pure(input, context, rules, &settings.time_zone)?)
    }

    /// The number of days in the range; a very large number for all time.
    #[must_use]
    pub fn days(&self) -> i64 {
        self.from
            .map_or(i64::MAX, |from| (self.to - from).num_days() + 1)
    }

    /// The range as instants in the billing zone, so Postgres settles 23 and 25 hour days.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn bounds<C: ConnectionTrait>(&self, db: &C) -> Result<Bounds> {
        #[derive(FromQueryResult)]
        struct Row {
            start_at: Option<DateTime<Utc>>,
            end_at: DateTime<Utc>,
        }
        let row = Row::find_by_statement(Statement::from_sql_and_values(
            db.get_database_backend(),
            "SELECT ($1::date::timestamp AT TIME ZONE $3) AS start_at, \
             (($2::date + 1)::timestamp AT TIME ZONE $3) AS end_at",
            [self.from.into(), self.to.into(), self.zone.clone().into()],
        ))
        .one(db)
        .await?
        .ok_or_else(|| Error::string("no bounds"))?;
        Ok(Bounds {
            start: row.start_at,
            end: row.end_at,
        })
    }

    #[must_use]
    pub fn response(&self, date_field: &str, bucket: Option<Bucket>) -> RangeResponse {
        RangeResponse {
            from: self.from.map(|day| day.to_string()),
            to: self.to.to_string(),
            zone: self.zone.clone(),
            preset: self.preset.map(|preset| preset.code().to_owned()),
            date_field: date_field.to_owned(),
            bucket: bucket.map(|bucket| bucket.code().to_owned()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(text: &str) -> NaiveDate {
        NaiveDate::parse_from_str(text, "%Y-%m-%d").unwrap()
    }

    fn at(today: &str, fiscal: u32) -> Context {
        Context {
            today: day(today),
            fiscal_start_month: fiscal,
        }
    }

    fn preset(code: &str, today: &str, fiscal: u32) -> (Option<NaiveDate>, NaiveDate) {
        let input = Input {
            range: Some(code),
            ..Input::default()
        };
        let range = Range::pure(input, at(today, fiscal), Rules::LIST, "Asia/Kolkata").unwrap();
        (range.from, range.to)
    }

    fn custom(from: &str, to: &str, today: &str) -> Result<Range, RangeError> {
        let input = Input {
            range: None,
            from: Some(from),
            to: Some(to),
        };
        Range::pure(input, at(today, 1), Rules::FLOW, "Asia/Kolkata")
    }

    #[test]
    fn a_year_starts_on_the_first_of_january_by_default() {
        assert_eq!(
            preset("this_year", "2027-06-15", 1),
            (Some(day("2027-01-01")), day("2027-06-15"))
        );
        assert_eq!(
            preset("last_year", "2027-06-15", 1),
            (Some(day("2026-01-01")), day("2026-12-31"))
        );
    }

    #[test]
    fn the_year_flips_between_31_december_and_1_january() {
        assert_eq!(
            preset("this_year", "2026-12-31", 1),
            (Some(day("2026-01-01")), day("2026-12-31"))
        );
        assert_eq!(
            preset("this_year", "2027-01-01", 1),
            (Some(day("2027-01-01")), day("2027-01-01"))
        );
        assert_eq!(
            preset("last_year", "2027-01-01", 1),
            (Some(day("2026-01-01")), day("2026-12-31"))
        );
    }

    #[test]
    fn a_financial_year_from_april_flips_on_1_april() {
        assert_eq!(
            preset("this_year", "2027-03-31", 4),
            (Some(day("2026-04-01")), day("2027-03-31"))
        );
        assert_eq!(
            preset("this_year", "2027-04-01", 4),
            (Some(day("2027-04-01")), day("2027-04-01"))
        );
        assert_eq!(
            preset("last_year", "2027-11-10", 4),
            (Some(day("2026-04-01")), day("2027-03-31"))
        );
        assert_eq!(
            preset("last_year", "2027-02-10", 4),
            (Some(day("2025-04-01")), day("2026-03-31"))
        );
    }

    #[test]
    fn short_presets_end_today_and_include_both_ends() {
        assert_eq!(
            preset("today", "2027-01-01", 1),
            (Some(day("2027-01-01")), day("2027-01-01"))
        );
        assert_eq!(
            preset("last_7_days", "2027-01-03", 1),
            (Some(day("2026-12-28")), day("2027-01-03"))
        );
        assert_eq!(
            preset("last_30_days", "2027-01-30", 1),
            (Some(day("2027-01-01")), day("2027-01-30"))
        );
    }

    #[test]
    fn months_count_back_to_the_day_after_and_clamp_short_months() {
        assert_eq!(
            preset("last_3_months", "2027-05-31", 1),
            (Some(day("2027-03-01")), day("2027-05-31"))
        );
        assert_eq!(
            preset("last_3_months", "2027-05-30", 1),
            (Some(day("2027-03-01")), day("2027-05-30"))
        );
        assert_eq!(
            preset("last_6_months", "2027-08-31", 1),
            (Some(day("2027-03-01")), day("2027-08-31"))
        );
        assert_eq!(
            preset("last_3_months", "2028-05-31", 1),
            (Some(day("2028-03-01")), day("2028-05-31"))
        );
    }

    #[test]
    fn a_leap_day_is_a_day_like_any_other() {
        assert_eq!(
            preset("last_7_days", "2028-03-02", 1),
            (Some(day("2028-02-25")), day("2028-03-02"))
        );
        assert_eq!(
            preset("last_3_months", "2028-02-29", 1),
            (Some(day("2027-11-30")), day("2028-02-29"))
        );
        assert_eq!(
            preset("last_year", "2029-03-01", 1),
            (Some(day("2028-01-01")), day("2028-12-31"))
        );
        let range = custom("2028-02-29", "2028-02-29", "2028-03-01").unwrap();
        assert_eq!(range.days(), 1);
    }

    #[test]
    fn all_time_has_no_start_and_may_be_refused() {
        assert_eq!(
            preset("all_time", "2027-01-01", 1),
            (None, day("2027-01-01"))
        );
        let input = Input {
            range: Some("all_time"),
            ..Input::default()
        };
        assert_eq!(
            Range::pure(input, at("2027-01-01", 1), Rules::FLOW, "UTC"),
            Err(RangeError::PresetNotAllowed)
        );
    }

    #[test]
    fn without_a_range_the_default_of_the_endpoint_applies() {
        let none = Input::default();
        let flow = Range::pure(none, at("2027-02-03", 1), Rules::FLOW, "UTC").unwrap();
        assert_eq!(flow.preset, Some(Preset::ThisYear));
        assert_eq!(flow.from, Some(day("2027-01-01")));
        let list = Range::pure(none, at("2027-02-03", 1), Rules::LIST, "UTC").unwrap();
        assert_eq!(list.preset, Some(Preset::AllTime));
        assert_eq!(list.from, None);
    }

    #[test]
    fn a_custom_range_keeps_both_ends_and_clamps_a_future_end() {
        let range = custom("2027-01-01", "2027-03-31", "2027-12-25").unwrap();
        assert_eq!(
            (range.from, range.to, range.preset),
            (Some(day("2027-01-01")), day("2027-03-31"), None)
        );
        let range = custom("2027-12-01", "2028-02-01", "2027-12-25").unwrap();
        assert_eq!(range.to, day("2027-12-25"));
    }

    #[test]
    fn bad_input_names_its_error() {
        let today = "2027-12-25";
        assert_eq!(
            custom("2027-02-01", "2027-01-01", today),
            Err(RangeError::Invalid)
        );
        assert_eq!(
            custom("2027-1-01", "2027-02-01", today),
            Err(RangeError::Invalid)
        );
        assert_eq!(
            custom("2027-02-30", "2027-03-01", today),
            Err(RangeError::Invalid)
        );
        assert_eq!(
            custom("last week", "2027-03-01", today),
            Err(RangeError::Invalid)
        );
        assert_eq!(
            custom("2027-12-26", "2027-12-30", today),
            Err(RangeError::InFuture)
        );
        assert_eq!(
            custom("2021-12-25", "2027-12-25", today),
            Err(RangeError::TooLong)
        );
        assert!(custom("2022-12-22", "2027-12-25", today).is_ok());
        assert_eq!(
            custom("2022-12-21", "2027-12-25", today),
            Err(RangeError::TooLong)
        );
    }

    #[test]
    fn a_missing_half_or_a_mix_is_invalid_and_an_unknown_preset_is_named() {
        let ctx = at("2027-12-25", 1);
        let run = |input| Range::pure(input, ctx, Rules::LIST, "UTC");
        let only = |from, to| Input {
            range: None,
            from,
            to,
        };
        assert_eq!(
            run(only(Some("2027-01-01"), None)),
            Err(RangeError::Invalid)
        );
        assert_eq!(
            run(only(None, Some("2027-01-01"))),
            Err(RangeError::Invalid)
        );
        let mixed = Input {
            range: Some("today"),
            from: Some("2027-01-01"),
            to: Some("2027-01-02"),
        };
        assert_eq!(run(mixed), Err(RangeError::Invalid));
        let unknown = Input {
            range: Some("last_4_months"),
            ..Input::default()
        };
        assert_eq!(run(unknown), Err(RangeError::UnknownPreset));
    }

    #[test]
    fn a_one_sided_range_is_taken_where_an_endpoint_always_took_it() {
        let ctx = at("2027-12-25", 1);
        let rules = Rules {
            one_sided: true,
            ..Rules::LIST
        };
        let from = Input {
            from: Some("2027-12-01"),
            ..Input::default()
        };
        let range = Range::pure(from, ctx, rules, "UTC").unwrap();
        assert_eq!(
            (range.from, range.to),
            (Some(day("2027-12-01")), day("2027-12-25"))
        );
        let long = Input {
            from: Some("2001-01-01"),
            ..Input::default()
        };
        assert!(Range::pure(long, ctx, rules, "UTC").is_ok());
        let future = Input {
            from: Some("2028-01-01"),
            ..Input::default()
        };
        assert_eq!(
            Range::pure(future, ctx, rules, "UTC"),
            Err(RangeError::InFuture)
        );
        let to = Input {
            to: Some("2027-03-01"),
            ..Input::default()
        };
        let range = Range::pure(to, ctx, rules, "UTC").unwrap();
        assert_eq!((range.from, range.to), (None, day("2027-03-01")));
    }

    #[test]
    fn buckets_start_on_the_first_day_of_their_week_or_month() {
        let wednesday = day("2027-12-22");
        assert_eq!(Bucket::Week.start(wednesday), day("2027-12-20"));
        assert_eq!(Bucket::Month.start(wednesday), day("2027-12-01"));
        assert_eq!(Bucket::Month.next(day("2027-12-01")), day("2028-01-01"));
        assert_eq!(Bucket::Week.next(day("2027-12-20")), day("2027-12-27"));
    }

    #[test]
    fn the_default_bucket_follows_the_length() {
        let ctx = at("2027-12-25", 1);
        let run = |code| {
            let input = Input {
                range: Some(code),
                ..Input::default()
            };
            Range::pure(input, ctx, Rules::FLOW, "UTC").unwrap()
        };
        assert_eq!(
            Bucket::choose(None, &run("last_30_days")).unwrap(),
            Bucket::Day
        );
        assert_eq!(
            Bucket::choose(None, &run("this_year")).unwrap(),
            Bucket::Month
        );
        assert_eq!(
            Bucket::choose(Some("week"), &run("this_year")).unwrap(),
            Bucket::Week
        );
    }
}
