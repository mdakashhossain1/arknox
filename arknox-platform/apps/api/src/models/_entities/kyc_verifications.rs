//! `SeaORM` Entity for `kyc_verifications`.

use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "kyc_verifications")]
pub struct Model {
    pub created_at: DateTimeWithTimeZone,
    pub updated_at: DateTimeWithTimeZone,
    #[sea_orm(primary_key)]
    pub id: i64,
    #[sea_orm(unique)]
    pub pid: Uuid,
    pub organization_id: i64,
    pub user_id: Option<i64>,
    pub kind: String,
    pub status: String,
    #[sea_orm(unique)]
    pub provider_ref: Option<String>,
    pub subject_masked: Option<String>,
    pub documents: Json,
    pub result_sealed: Option<Vec<u8>>,
    pub link_sealed: Option<Vec<u8>>,
    pub consent_version: Option<String>,
    pub consent_at: Option<DateTimeWithTimeZone>,
    pub consent_ip_hash: Option<Vec<u8>>,
    pub cost_minor: i64,
    pub currency: String,
    pub error_code: Option<String>,
    pub session_expires_at: Option<DateTimeWithTimeZone>,
    pub verified_at: Option<DateTimeWithTimeZone>,
    pub valid_until: Option<DateTimeWithTimeZone>,
    pub checked_at: Option<DateTimeWithTimeZone>,
    pub by_pid: Uuid,
    pub by_name: String,
    pub by_staff: bool,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
