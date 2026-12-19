use chrono::{NaiveDate, Utc};
use loco_rs::prelude::*;
use sea_orm::{ActiveValue::Set, FromQueryResult, Statement};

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
