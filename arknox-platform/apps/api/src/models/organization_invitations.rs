use chrono::{DateTime, Duration, Utc};
use loco_rs::prelude::*;
use sea_orm::{
    sea_query::Expr, ActiveValue::Set, Condition, PaginatorTrait, QueryOrder, QuerySelect,
};

pub use super::_entities::organization_invitations::{ActiveModel, Column, Entity, Model};
use super::organizations::Role;
use crate::identity::token_hash;

impl ActiveModelBehavior for ActiveModel {}

/// Days an invitation's link works.
pub const INVITATION_DAYS: i64 = 7;
/// Days an old invitation is kept, for the limits and its audit rows.
const KEEP_DAYS: i64 = 30;

/// Not accepted and not cancelled; its time may be over.
fn open() -> Condition {
    Condition::all()
        .add(Column::AcceptedAt.is_null())
        .add(Column::CancelledAt.is_null())
}

impl Model {
    #[must_use]
    pub fn is_live(&self) -> bool {
        self.accepted_at.is_none() && self.cancelled_at.is_none() && self.ends_at > Utc::now()
    }

    #[must_use]
    pub fn role(&self) -> Role {
        Role::parse(&self.role)
    }

    /// # Errors
    ///
    /// On a database error.
    pub async fn create<C: ConnectionTrait>(
        db: &C,
        organization_id: i64,
        invited_by: i64,
        email: &str,
        role: Role,
    ) -> ModelResult<Self> {
        Ok(ActiveModel {
            pid: Set(Uuid::new_v4()),
            organization_id: Set(organization_id),
            invited_by: Set(invited_by),
            email: Set(email.to_owned()),
            role: Set(role.as_str().to_owned()),
            ends_at: Set((Utc::now() + Duration::days(INVITATION_DAYS)).into()),
            ..Default::default()
        }
        .insert(db)
        .await?)
    }

    /// The organization's open invitations, oldest first, those whose time is over included.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn open_of<C: ConnectionTrait>(
        db: &C,
        organization_id: i64,
    ) -> ModelResult<Vec<Self>> {
        Ok(Entity::find()
            .filter(Column::OrganizationId.eq(organization_id))
            .filter(open())
            .order_by_asc(Column::Id)
            .all(db)
            .await?)
    }

    /// The live invitation a link names. Its row is not locked.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn find_by_token<C: ConnectionTrait>(
        db: &C,
        token: &str,
    ) -> ModelResult<Option<Self>> {
        Ok(Entity::find()
            .filter(Column::TokenHash.eq(token_hash(token)))
            .one(db)
            .await?
            .filter(Self::is_live))
    }

    /// The row again, locked until the transaction ends.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn lock<C: ConnectionTrait>(db: &C, pid: Uuid) -> ModelResult<Option<Self>> {
        Ok(Entity::find()
            .filter(Column::Pid.eq(pid))
            .lock_exclusive()
            .one(db)
            .await?)
    }

    /// How many invitations were written since then, by this person and to this address.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn written_since<C: ConnectionTrait>(
        db: &C,
        invited_by: i64,
        email: &str,
        since: DateTime<Utc>,
    ) -> ModelResult<(u64, u64)> {
        let recent = || Entity::find().filter(Column::CreatedAt.gt(since));
        Ok((
            recent()
                .filter(Column::InvitedBy.eq(invited_by))
                .count(db)
                .await?,
            recent().filter(Column::Email.eq(email)).count(db).await?,
        ))
    }

    /// Whether the organization invited this address after `since`.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn invited_since<C: ConnectionTrait>(
        db: &C,
        organization_id: i64,
        email: &str,
        since: DateTime<Utc>,
    ) -> ModelResult<bool> {
        Ok(Entity::find()
            .filter(Column::OrganizationId.eq(organization_id))
            .filter(Column::Email.eq(email))
            .filter(Column::CreatedAt.gt(since))
            .count(db)
            .await?
            > 0)
    }

    /// # Errors
    ///
    /// On a database error.
    pub async fn cancel<C: ConnectionTrait>(self, db: &C) -> ModelResult<()> {
        let mut row = self.into_active_model();
        row.cancelled_at = Set(Some(Utc::now().into()));
        row.update(db).await?;
        Ok(())
    }

    /// Ends the open invitations a person sent for an organization, of one role or of all,
    /// when they may no longer send such ones.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn cancel_sent_by<C: ConnectionTrait>(
        db: &C,
        organization_id: i64,
        user_id: i64,
        role: Option<Role>,
    ) -> ModelResult<()> {
        let mut sent = Entity::update_many()
            .col_expr(Column::CancelledAt, Expr::current_timestamp())
            .filter(Column::OrganizationId.eq(organization_id))
            .filter(Column::InvitedBy.eq(user_id))
            .filter(open());
        if let Some(role) = role {
            sent = sent.filter(Column::Role.eq(role.as_str()));
        }
        sent.exec(db).await?;
        Ok(())
    }

    /// Deletes invitations that ended more than [`KEEP_DAYS`] days ago. Answers how many went.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn prune<C: ConnectionTrait>(db: &C) -> ModelResult<u64> {
        let old = Utc::now() - Duration::days(INVITATION_DAYS + KEEP_DAYS);
        Ok(Entity::delete_many()
            .filter(Column::CreatedAt.lt(old))
            .exec(db)
            .await?
            .rows_affected)
    }
}
