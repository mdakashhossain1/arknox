//! `SeaORM` Entity for `recurring_services`.

use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "recurring_services")]
pub struct Model {
    pub created_at: DateTimeWithTimeZone,
    pub updated_at: DateTimeWithTimeZone,
    #[sea_orm(primary_key)]
    pub id: i64,
    #[sea_orm(unique)]
    pub pid: Uuid,
    pub organization_id: i64,
    pub name: String,
    pub currency: String,
    pub monthly_amount: i64,
    pub starts_on: Date,
    pub billing_day: i16,
    pub due_days: i16,
    pub next_bill_on: Date,
    pub status: String,
    pub ended_on: Option<Date>,
    #[sea_orm(unique)]
    pub project_id: Option<i64>,
    #[sea_orm(unique)]
    pub request_key: Uuid,
    pub by_pid: Uuid,
    pub by_name: String,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
