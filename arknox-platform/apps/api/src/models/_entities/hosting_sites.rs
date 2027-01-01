//! `SeaORM` Entity for `hosting_sites`.

use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "hosting_sites")]
pub struct Model {
    pub created_at: DateTimeWithTimeZone,
    pub updated_at: DateTimeWithTimeZone,
    #[sea_orm(primary_key)]
    pub id: i64,
    #[sea_orm(unique)]
    pub pid: Uuid,
    pub organization_id: i64,
    pub name: String,
    pub monitor_url: String,
    pub secret_sealed: Vec<u8>,
    pub currency: String,
    pub status: String,
    pub billing_from: Date,
    #[sea_orm(unique)]
    pub project_id: Option<i64>,
    pub health: Option<Json>,
    pub usage: Option<Json>,
    pub invoices: Option<Json>,
    pub cached_at: Option<DateTimeWithTimeZone>,
    pub cache_failed_at: Option<DateTimeWithTimeZone>,
    pub mismatches: Json,
    pub reconciled_at: Option<DateTimeWithTimeZone>,
    pub by_pid: Uuid,
    pub by_name: String,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
