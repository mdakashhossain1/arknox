//! `SeaORM` Entity for `activity_events`.

use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "activity_events")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i64,
    #[sea_orm(unique)]
    pub pid: Uuid,
    pub created_at: DateTimeWithTimeZone,
    pub last_at: DateTimeWithTimeZone,
    pub event: String,
    pub count: i32,
    pub actor_kind: String,
    pub actor_pid: Uuid,
    pub organization_pid: Option<Uuid>,
    pub subject_pid: Option<Uuid>,
    pub network: Option<String>,
    #[sea_orm(column_type = "Char(Some(2))")]
    pub country: Option<String>,
    pub device: Option<String>,
    pub over_limit: bool,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
