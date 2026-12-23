use chrono::NaiveDate;
use loco_rs::prelude::*;
use sea_orm::{FromQueryResult, QueryOrder, Statement};
use uuid::Uuid;

pub use super::_entities::instalments::{ActiveModel, Column, Entity, Model};

impl ActiveModelBehavior for ActiveModel {}

/// An instalment that is due and not fully covered.
#[derive(Debug, FromQueryResult)]
pub struct Due {
    pub instalment_id: i64,
    pub project_id: i64,
    pub organization_id: i64,
}

const DUE: &str = "SELECT i.id AS instalment_id, p.id AS project_id, p.organization_id \
    FROM instalments i JOIN projects p ON p.id = i.project_id \
    WHERE p.status <> 'on_hold' AND i.removed_at IS NULL AND i.due_on <= $1 \
    AND i.held_at IS NULL \
    AND ($2::bigint IS NULL OR p.organization_id = $2) \
    AND i.amount > coalesce( \
        (SELECT sum(a.amount) FROM payment_allocations a WHERE a.instalment_id = i.id), 0) \
    ORDER BY i.due_on, i.created_at, i.id";

impl Model {
    /// # Errors
    ///
    /// On a database error.
    pub async fn find_live<C: ConnectionTrait>(
        db: &C,
        project_id: i64,
        pid: Uuid,
    ) -> ModelResult<Option<Self>> {
        Ok(Entity::find()
            .filter(Column::ProjectId.eq(project_id))
            .filter(Column::Pid.eq(pid))
            .filter(Column::RemovedAt.is_null())
            .one(db)
            .await?)
    }

    /// # Errors
    ///
    /// On a database error.
    pub async fn live_of<C: ConnectionTrait>(
        db: &C,
        project_ids: Vec<i64>,
    ) -> ModelResult<Vec<Self>> {
        Ok(Entity::find()
            .filter(Column::ProjectId.eq_any(project_ids))
            .filter(Column::RemovedAt.is_null())
            .order_by_asc(Column::Id)
            .all(db)
            .await?)
    }

    /// # Errors
    ///
    /// On a database error.
    pub async fn find_by_request_key<C: ConnectionTrait>(
        db: &C,
        key: Uuid,
    ) -> ModelResult<Option<Self>> {
        Ok(Entity::find()
            .filter(Column::RequestKey.eq(key))
            .one(db)
            .await?)
    }

    /// Oldest due first; of one organization, or of all of them.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn due<C: ConnectionTrait>(
        db: &C,
        organization_id: Option<i64>,
        today: NaiveDate,
    ) -> ModelResult<Vec<Due>> {
        Ok(Due::find_by_statement(Statement::from_sql_and_values(
            db.get_database_backend(),
            DUE,
            [today.into(), organization_id.into()],
        ))
        .all(db)
        .await?)
    }
}
