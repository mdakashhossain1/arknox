use loco_rs::prelude::*;
use sea_orm::{sea_query::OnConflict, ActiveValue::Set, QuerySelect};

pub use super::_entities::billing_profiles::{ActiveModel, Column, Entity, Model};

impl ActiveModelBehavior for ActiveModel {}

impl Model {
    /// The money lock of an organization, held until the transaction ends.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn lock<C: ConnectionTrait>(db: &C, organization_id: i64) -> ModelResult<Self> {
        Entity::insert(ActiveModel {
            organization_id: Set(organization_id),
            ..Default::default()
        })
        .on_conflict(
            OnConflict::column(Column::OrganizationId)
                .do_nothing()
                .to_owned(),
        )
        .exec_without_returning(db)
        .await?;
        Entity::find_by_id(organization_id)
            .lock_exclusive()
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)
    }

    /// Hosting and project auto-pay; both are on until a client turns them off.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn switches<C: ConnectionTrait>(
        db: &C,
        organization_id: i64,
    ) -> ModelResult<(bool, bool)> {
        Ok(Entity::find_by_id(organization_id)
            .one(db)
            .await?
            .map_or((true, true), |row| {
                (row.auto_pay_hosting, row.auto_pay_projects)
            }))
    }
}
