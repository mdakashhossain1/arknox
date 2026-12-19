use sea_orm::entity::prelude::*;

/// A view, so it is written by hand: entity generation only reads tables.
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "project_totals")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub project_id: i64,
    pub total: i64,
    pub paid: i64,
    pub scheduled: i64,
    pub overdue: i64,
    pub next_due: Option<Date>,
}

#[allow(unknown_lints, clippy::empty_enums)]
#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
