//! `SeaORM` Entity for `activity_archives`.

use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "activity_archives")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i64,
    #[sea_orm(unique)]
    pub pid: Uuid,
    pub created_at: DateTimeWithTimeZone,
    pub updated_at: DateTimeWithTimeZone,
    #[sea_orm(unique)]
    pub month: Date,
    pub status: String,
    pub version: i32,
    pub oldest_file: i32,
    pub size: Option<i64>,
    pub sha256: Option<String>,
    pub row_count: Option<i64>,
    pub first_at: Option<DateTimeWithTimeZone>,
    pub last_at: Option<DateTimeWithTimeZone>,
    pub stored_at: Option<DateTimeWithTimeZone>,
    pub rows_removed_at: Option<DateTimeWithTimeZone>,
    pub delete_by: Option<i64>,
    pub deleted_at: Option<DateTimeWithTimeZone>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
