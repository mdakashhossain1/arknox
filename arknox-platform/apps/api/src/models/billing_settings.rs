use chrono::{NaiveDate, Utc};
use loco_rs::prelude::*;
use sea_orm::{prelude::DateTimeWithTimeZone, ActiveValue::Set, FromQueryResult, Statement};

pub use super::_entities::billing_settings::{ActiveModel, Column, Entity, Model};

impl ActiveModelBehavior for ActiveModel {}

#[derive(FromQueryResult)]
struct Day {
    day: NaiveDate,
}

impl Model {
    /// # Errors
    ///
    /// On a database error.
    pub async fn get<C: ConnectionTrait>(db: &C) -> ModelResult<Self> {
        Entity::find_by_id(1_i16)
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)
    }

    /// The date in the company's billing time zone.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn today<C: ConnectionTrait>(db: &C) -> ModelResult<NaiveDate> {
        Day::find_by_statement(Statement::from_string(
            db.get_database_backend(),
            "SELECT (now() AT TIME ZONE time_zone)::date AS day FROM billing_settings",
        ))
        .one(db)
        .await?
        .map(|row| row.day)
        .ok_or(ModelError::EntityNotFound)
    }

    /// The dates of these times in the company's billing time zone, in the same order.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn days<C: ConnectionTrait>(
        db: &C,
        times: Vec<DateTimeWithTimeZone>,
    ) -> ModelResult<Vec<NaiveDate>> {
        Ok(Day::find_by_statement(Statement::from_sql_and_values(
            db.get_database_backend(),
            "SELECT (t.at AT TIME ZONE s.time_zone)::date AS day FROM billing_settings s, \
             unnest($1::timestamptz[]) WITH ORDINALITY AS t (at, n) ORDER BY t.n",
            [times.into()],
        ))
        .all(db)
        .await?
        .into_iter()
        .map(|row| row.day)
        .collect())
    }

    /// The date of one time in the company's billing time zone.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn day_of<C: ConnectionTrait>(
        db: &C,
        at: DateTimeWithTimeZone,
    ) -> ModelResult<NaiveDate> {
        Self::days(db, vec![at])
            .await?
            .pop()
            .ok_or(ModelError::EntityNotFound)
    }

    /// # Errors
    ///
    /// When the row cannot be written.
    pub async fn set_fiscal_year_start_month<C: ConnectionTrait>(
        self,
        db: &C,
        month: i16,
    ) -> ModelResult<()> {
        let mut settings = self.into_active_model();
        settings.fiscal_year_start_month = Set(month);
        settings.updated_at = Set(Utc::now().into());
        settings.update(db).await?;
        Ok(())
    }

    /// # Errors
    ///
    /// When the row cannot be written.
    pub async fn set_tax_rate<C: ConnectionTrait>(self, db: &C, rate_bp: i32) -> ModelResult<()> {
        let mut settings = self.into_active_model();
        settings.tax_rate_bp = Set(rate_bp);
        settings.updated_at = Set(Utc::now().into());
        settings.update(db).await?;
        Ok(())
    }
}
