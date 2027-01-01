//! `SeaORM` Entity for `hosting_bills`.

use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "hosting_bills")]
pub struct Model {
    pub created_at: DateTimeWithTimeZone,
    pub updated_at: DateTimeWithTimeZone,
    #[sea_orm(primary_key)]
    pub id: i64,
    #[sea_orm(unique)]
    pub pid: Uuid,
    pub site_id: i64,
    pub year: i16,
    pub month: i16,
    pub usd_minor: i64,
    pub currency: String,
    pub rate_micros: i64,
    pub rate_source: String,
    pub rated_at: DateTimeWithTimeZone,
    pub amount: i64,
    pub tax_rate_bp: i32,
    #[sea_orm(unique)]
    pub instalment_id: i64,
    pub remote_paid_at: Option<DateTimeWithTimeZone>,
    pub mismatch: Option<String>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
