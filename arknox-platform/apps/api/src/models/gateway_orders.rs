use chrono::{DateTime, Utc};
use loco_rs::prelude::*;
use sea_orm::{PaginatorTrait, QuerySelect};
use uuid::Uuid;

pub use super::_entities::gateway_orders::{ActiveModel, Column, Entity, Model};

impl ActiveModelBehavior for ActiveModel {}

impl Model {
    /// # Errors
    ///
    /// On a database error.
    pub async fn find_by_request_key<C: ConnectionTrait>(
        db: &C,
        organization_id: i64,
        key: Uuid,
    ) -> ModelResult<Option<Self>> {
        Ok(Entity::find()
            .filter(Column::OrganizationId.eq(organization_id))
            .filter(Column::RequestKey.eq(key))
            .one(db)
            .await?)
    }

    /// One of the organization's orders; another organization's is `None`.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn find_in_organization<C: ConnectionTrait>(
        db: &C,
        organization_id: i64,
        pid: Uuid,
    ) -> ModelResult<Option<Self>> {
        Ok(Entity::find()
            .filter(Column::Pid.eq(pid))
            .filter(Column::OrganizationId.eq(organization_id))
            .one(db)
            .await?)
    }

    /// How many orders of the organization were opened since a moment and are not paid.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn open_since<C: ConnectionTrait>(
        db: &C,
        organization_id: i64,
        since: DateTime<Utc>,
    ) -> ModelResult<u64> {
        Ok(Entity::find()
            .filter(Column::OrganizationId.eq(organization_id))
            .filter(Column::PaidAt.is_null())
            .filter(Column::CreatedAt.gte(since))
            .count(db)
            .await?)
    }

    /// The order a gateway knows by `order`, locked when `lock` is set.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn find_by_gateway_order<C: ConnectionTrait>(
        db: &C,
        gateway: &str,
        order: &str,
        lock: bool,
    ) -> ModelResult<Option<Self>> {
        let query = Entity::find()
            .filter(Column::Gateway.eq(gateway))
            .filter(Column::GatewayOrder.eq(order));
        let query = if lock { query.lock_exclusive() } else { query };
        Ok(query.one(db).await?)
    }
}
