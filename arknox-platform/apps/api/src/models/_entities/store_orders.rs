//! `SeaORM` Entity for `store_orders`.

use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "store_orders")]
pub struct Model {
    pub created_at: DateTimeWithTimeZone,
    pub updated_at: DateTimeWithTimeZone,
    #[sea_orm(primary_key)]
    pub id: i64,
    #[sea_orm(unique)]
    pub pid: Uuid,
    #[sea_orm(unique)]
    pub number: String,
    pub organization_id: i64,
    #[sea_orm(unique)]
    pub project_id: i64,
    #[sea_orm(unique)]
    pub instalment_id: i64,
    pub currency: String,
    pub subtotal: i64,
    pub status: String,
    pub status_note: Option<String>,
    #[sea_orm(unique)]
    pub request_key: Uuid,
    /// How the client chose to pay when placing it; missing on orders placed before it was kept.
    pub pay: Option<String>,
    pub by_user_pid: Uuid,
    pub by_name: String,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
