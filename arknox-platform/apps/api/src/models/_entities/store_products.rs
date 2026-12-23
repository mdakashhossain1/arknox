//! `SeaORM` Entity for `store_products`.

use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "store_products")]
pub struct Model {
    pub created_at: DateTimeWithTimeZone,
    pub updated_at: DateTimeWithTimeZone,
    #[sea_orm(primary_key)]
    pub id: i64,
    #[sea_orm(unique)]
    pub pid: Uuid,
    #[sea_orm(unique)]
    pub slug: String,
    pub category_id: Option<i64>,
    pub title_en: String,
    pub title_hi: Option<String>,
    pub title_ar: Option<String>,
    pub summary_en: String,
    pub summary_hi: Option<String>,
    pub summary_ar: Option<String>,
    #[sea_orm(column_type = "Text")]
    pub description_en: String,
    #[sea_orm(column_type = "Text")]
    pub description_hi: Option<String>,
    #[sea_orm(column_type = "Text")]
    pub description_ar: Option<String>,
    pub currency: String,
    pub price: i64,
    pub status: String,
    pub download_limit: i16,
    pub download_days: i16,
    pub by_pid: Uuid,
    pub by_name: String,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
