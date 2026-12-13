use chrono::{DateTime, Duration, Utc};
use loco_rs::prelude::*;
use sea_orm::sea_query::Expr;
use uuid::Uuid;

pub use super::_entities::staff_sessions::{self, ActiveModel, Column, Entity, Model};

pub const PENDING_MINUTES: i64 = 10;
pub const IDLE_MINUTES: i64 = 30;
pub const MAXIMUM_HOURS: i64 = 8;
pub const REAUTH_MINUTES: i64 = 10;

impl ActiveModelBehavior for ActiveModel {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Code,
    Setup,
    Ready,
}

impl Step {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Code => "code",
            Self::Setup => "setup",
            Self::Ready => "ready",
        }
    }
}

impl Model {
    /// # Errors
    ///
    /// On a database error.
    pub async fn open<C: ConnectionTrait>(db: &C, staff_id: i64, step: Step) -> ModelResult<Self> {
        let now = Utc::now().into();
        Ok(ActiveModel {
            pid: Set(Uuid::new_v4()),
            staff_id: Set(staff_id),
            step: Set(step.as_str().to_owned()),
            created_at: Set(now),
            last_seen_at: Set(now),
            ..Default::default()
        }
        .insert(db)
        .await?)
    }

    /// A session that was not revoked; it may still have expired.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn find_open<C: ConnectionTrait>(db: &C, pid: Uuid) -> ModelResult<Option<Self>> {
        Ok(Entity::find()
            .filter(Column::Pid.eq(pid))
            .filter(Column::RevokedAt.is_null())
            .one(db)
            .await?)
    }

    #[must_use]
    pub fn step(&self) -> Option<Step> {
        [Step::Code, Step::Setup, Step::Ready]
            .into_iter()
            .find(|step| step.as_str() == self.step)
    }

    #[must_use]
    pub fn expires_at(&self) -> DateTime<Utc> {
        let created = self.created_at.to_utc();
        if self.step() == Some(Step::Ready) {
            (self.last_seen_at.to_utc() + Duration::minutes(IDLE_MINUTES))
                .min(created + Duration::hours(MAXIMUM_HOURS))
        } else {
            created + Duration::minutes(PENDING_MINUTES)
        }
    }

    #[must_use]
    pub fn is_live(&self, now: DateTime<Utc>) -> bool {
        self.revoked_at.is_none() && now < self.expires_at()
    }

    /// # Errors
    ///
    /// On a database error.
    pub async fn touch<C: ConnectionTrait>(self, db: &C) -> ModelResult<Self> {
        let mut row: ActiveModel = self.into();
        row.last_seen_at = Set(Utc::now().into());
        Ok(row.update(db).await?)
    }

    /// # Errors
    ///
    /// On a database error.
    pub async fn allow_reauthentication<C: ConnectionTrait>(self, db: &C) -> ModelResult<()> {
        let mut row: ActiveModel = self.into();
        row.reauth_until = Set(Some(
            (Utc::now() + Duration::minutes(REAUTH_MINUTES)).into(),
        ));
        row.update(db).await?;
        Ok(())
    }

    /// # Errors
    ///
    /// On a database error.
    pub async fn end_reauthentication<C: ConnectionTrait>(self, db: &C) -> ModelResult<()> {
        let mut row: ActiveModel = self.into();
        row.reauth_until = Set(None);
        row.update(db).await?;
        Ok(())
    }

    /// `false` when it was already revoked, for instance while this request ran.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn revoke<C: ConnectionTrait>(db: &C, id: i64) -> ModelResult<bool> {
        let revoked = Entity::update_many()
            .col_expr(Column::RevokedAt, Expr::current_timestamp())
            .filter(Column::Id.eq(id))
            .filter(Column::RevokedAt.is_null())
            .exec(db)
            .await?;
        Ok(revoked.rows_affected == 1)
    }

    /// # Errors
    ///
    /// On a database error.
    pub async fn revoke_all<C: ConnectionTrait>(
        db: &C,
        staff_id: i64,
        keep: Option<i64>,
    ) -> ModelResult<()> {
        let mut update = Entity::update_many()
            .col_expr(Column::RevokedAt, Expr::current_timestamp())
            .filter(Column::StaffId.eq(staff_id))
            .filter(Column::RevokedAt.is_null());
        if let Some(keep) = keep {
            update = update.filter(Column::Id.ne(keep));
        }
        update.exec(db).await?;
        Ok(())
    }

    /// # Errors
    ///
    /// On a database error.
    pub async fn delete_ended<C: ConnectionTrait>(db: &C, staff_id: i64) -> ModelResult<()> {
        let oldest = Utc::now() - Duration::hours(MAXIMUM_HOURS);
        Entity::delete_many()
            .filter(Column::StaffId.eq(staff_id))
            .filter(
                Condition::any()
                    .add(Column::RevokedAt.is_not_null())
                    .add(Column::CreatedAt.lt(oldest)),
            )
            .exec(db)
            .await?;
        Ok(())
    }
}
