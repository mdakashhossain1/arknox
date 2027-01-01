//! `SeaORM` Entity for `kyc_settings`.

use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "kyc_settings")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: i16,
    pub updated_at: DateTimeWithTimeZone,
    pub enabled: bool,
    pub authkey_sealed: Option<Vec<u8>>,
    pub authkey_updated_at: Option<DateTimeWithTimeZone>,
    pub daily_cap: i32,
    pub user_hourly_cap: i32,
    pub validity_months: i32,
    pub low_balance_at: Option<DateTimeWithTimeZone>,
    pub provider_failed_at: Option<DateTimeWithTimeZone>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
