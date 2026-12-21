//! An optional birthday on the client's profile and the wish mailed on the day.
//! See `docs/specs/account-extras.md`.
//!
//! The daily run queues one mail job per person whose birthday is today (in the company's
//! time zone, the billing day). Each job's key carries the person and the year, so a wish
//! goes at most once a year however often the run repeats.

use axum::http::StatusCode;
use chrono::{Datelike, NaiveDate};
use loco_rs::prelude::*;
use sea_orm::ActiveValue::Set;
use serde::{Deserialize, Serialize};

use crate::{
    controllers::coded_error,
    jobs::{self, Kind, NewJob},
    mailers::account::AccountMailer,
    models::{_entities::users as user_rows, billing_settings, users},
};

/// A birthday as the person gives it: month and day, the year if they like.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Birthday {
    pub month: u32,
    pub day: u32,
    #[serde(default)]
    pub year: Option<i32>,
}

fn invalid() -> Error {
    coded_error(
        StatusCode::BAD_REQUEST,
        "invalid_birthday",
        "invalid_birthday",
    )
}

impl Birthday {
    /// Whether the date exists (29 February with no year, or in a leap year) and is not after
    /// `today`.
    #[must_use]
    pub fn is_real(&self, today: NaiveDate) -> bool {
        // 2000 was a leap year, so 29 February passes when no year is given.
        let year = self.year.unwrap_or(2000);
        let Some(date) = NaiveDate::from_ymd_opt(year, self.month, self.day) else {
            return false;
        };
        self.year
            .is_none_or(|year| (1900..=today.year()).contains(&year) && date <= today)
    }

    /// Whether `today` is this birthday. 29 February is kept on 28 February in other years.
    #[must_use]
    pub fn falls_on(&self, today: NaiveDate) -> bool {
        let leap = NaiveDate::from_ymd_opt(today.year(), 2, 29).is_some();
        (self.month, self.day) == (today.month(), today.day())
            || (!leap
                && (self.month, self.day) == (2, 29)
                && (today.month(), today.day()) == (2, 28))
    }

    /// The stored birthday of a person, if they gave one.
    #[must_use]
    pub fn of(user: &users::Model) -> Option<Self> {
        let month = u32::try_from(user.birth_month?).ok()?;
        let day = u32::try_from(user.birth_day?).ok()?;
        Some(Self {
            month,
            day,
            year: user.birth_year.map(i32::from),
        })
    }
}

/// Saves the birthday (`None` removes it) and whether to send the wish.
///
/// # Errors
///
/// `invalid_birthday` for a date that does not exist or is in the future; on a database
/// error.
pub async fn save(
    db: &DatabaseConnection,
    user: users::Model,
    birthday: Option<Birthday>,
    mail: bool,
) -> Result<users::Model> {
    let today = billing_settings::Model::today(db).await?;
    let mut row = user.into_active_model();
    let small = |value: u32| i16::try_from(value).map_err(|_| invalid());
    let (month, day, year) = if let Some(birthday) = birthday {
        if !birthday.is_real(today) {
            return Err(invalid());
        }
        let year = birthday
            .year
            .map(|year| i16::try_from(year).map_err(|_| invalid()))
            .transpose()?;
        (
            Some(small(birthday.month)?),
            Some(small(birthday.day)?),
            year,
        )
    } else {
        (None, None, None)
    };
    row.birth_month = Set(month);
    row.birth_day = Set(day);
    row.birth_year = Set(year);
    row.birthday_mail = Set(mail);
    Ok(row.update(db).await?)
}

impl NewJob {
    /// The birthday wish for one person, at most once in `year`.
    #[must_use]
    pub fn birthday(user: Uuid, year: i32) -> Self {
        Self {
            args: serde_json::json!({ "user": user }),
            ..Self::new(Kind::MailBirthday)
        }
        .unique(format!("mail.birthday:{user}:{year}"))
    }
}

/// Who wants a wish today: a checked address, a birthday today, wishes left on.
async fn wanted<C: ConnectionTrait>(db: &C, today: NaiveDate) -> Result<Vec<users::Model>> {
    let leap = NaiveDate::from_ymd_opt(today.year(), 2, 29).is_some();
    let month = i16::try_from(today.month()).unwrap_or_default();
    let day = i16::try_from(today.day()).unwrap_or_default();
    let mut on_day = Condition::all()
        .add(user_rows::Column::BirthMonth.eq(month))
        .add(user_rows::Column::BirthDay.eq(day));
    if !leap && (month, day) == (2, 28) {
        on_day = Condition::any().add(on_day).add(
            Condition::all()
                .add(user_rows::Column::BirthMonth.eq(2))
                .add(user_rows::Column::BirthDay.eq(29)),
        );
    }
    Ok(user_rows::Entity::find()
        .filter(user_rows::Column::BirthdayMail.eq(true))
        .filter(user_rows::Column::EmailVerifiedAt.is_not_null())
        .filter(on_day)
        .all(db)
        .await?)
}

/// The daily job: queues today's wishes. Returns how many were queued.
///
/// # Errors
///
/// On a database error.
pub async fn queue_today(ctx: &AppContext) -> Result<usize> {
    let today = billing_settings::Model::today(&ctx.db).await?;
    let mut pids = Vec::new();
    for user in wanted(&ctx.db, today).await? {
        pids.push(jobs::enqueue(&ctx.db, NewJob::birthday(user.pid, today.year())).await?);
    }
    let queued = pids.len();
    for pid in pids {
        jobs::dispatch_or_log(ctx, pid).await;
    }
    Ok(queued)
}

/// One person's wish. Checks again that it is still wanted today, so a late or repeated job
/// sends nothing on another day or after the person switched wishes off.
///
/// # Errors
///
/// On a database error, or when the mail cannot be sent, so the job runs again.
pub async fn deliver(ctx: &AppContext, pid: Uuid) -> Result<()> {
    let Some(user) = users::Model::find_by_public_id(&ctx.db, pid).await? else {
        return Ok(());
    };
    let today = billing_settings::Model::today(&ctx.db).await?;
    let wanted = user.birthday_mail
        && user.email_verified_at.is_some()
        && Birthday::of(&user).is_some_and(|birthday| birthday.falls_on(today));
    if !wanted {
        return Ok(());
    }
    jobs::without_detail(
        AccountMailer::send_birthday(ctx, &user.email, &user.name, user.mail_language()).await,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    #[test]
    fn real_dates_only() {
        let today = date(2026, 12, 21);
        let birthday = |month, day, year| Birthday { month, day, year };
        assert!(birthday(2, 29, None).is_real(today));
        assert!(birthday(2, 29, Some(2000)).is_real(today));
        assert!(!birthday(2, 29, Some(2001)).is_real(today));
        assert!(!birthday(4, 31, None).is_real(today));
        assert!(!birthday(13, 1, None).is_real(today));
        assert!(!birthday(12, 22, Some(2026)).is_real(today));
        assert!(birthday(12, 21, Some(2026)).is_real(today));
        assert!(!birthday(1, 1, Some(1899)).is_real(today));
    }

    #[test]
    fn leap_day_birthdays_come_on_the_28th_in_other_years() {
        let leap_day = Birthday {
            month: 2,
            day: 29,
            year: None,
        };
        assert!(leap_day.falls_on(date(2027, 2, 28)));
        assert!(!leap_day.falls_on(date(2028, 2, 28)));
        assert!(leap_day.falls_on(date(2028, 2, 29)));
        assert!(Birthday {
            month: 12,
            day: 21,
            year: Some(1990)
        }
        .falls_on(date(2026, 12, 21)));
    }
}
