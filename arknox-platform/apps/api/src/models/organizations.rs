use loco_rs::prelude::*;
use sea_orm::{
    sea_query::{Expr, ExprTrait, Func},
    ActiveValue::Set,
    QueryOrder, SqlErr, TransactionSession, TransactionTrait,
};
use uuid::Uuid;

pub use super::_entities::organizations::{self, ActiveModel, Column, Entity, Model};
use super::_entities::{memberships, users};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Owner,
    Admin,
    Member,
}

impl Role {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Owner => "owner",
            Self::Admin => "admin",
            Self::Member => "member",
        }
    }

    /// Unknown values get the least privilege.
    #[must_use]
    pub fn parse(value: &str) -> Self {
        match value {
            "owner" => Self::Owner,
            "admin" => Self::Admin,
            _ => Self::Member,
        }
    }

    #[must_use]
    pub const fn can_manage(self) -> bool {
        matches!(self, Self::Owner | Self::Admin)
    }
}

impl ActiveModelBehavior for ActiveModel {}

impl Model {
    #[must_use]
    pub const fn is_suspended(&self) -> bool {
        self.suspended_at.is_some()
    }

    /// Suspends or unsuspends; `None` when it already was in that state.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn set_suspension<C: ConnectionTrait>(
        self,
        db: &C,
        by: Option<(i64, &str)>,
    ) -> ModelResult<Option<Self>> {
        if self.is_suspended() == by.is_some() {
            return Ok(None);
        }
        let mut active: ActiveModel = self.into();
        active.suspended_at = Set(by.map(|_| chrono::Utc::now().into()));
        active.suspension_reason = Set(by.map(|(_, reason)| reason.to_owned()));
        active.suspended_by = Set(by.map(|(staff_id, _)| staff_id));
        Ok(Some(active.update(db).await?))
    }

    /// The row, locked until the transaction ends.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn lock_by_pid<C: ConnectionTrait>(db: &C, pid: Uuid) -> ModelResult<Option<Self>> {
        use sea_orm::QuerySelect;
        Ok(Entity::find()
            .filter(Column::Pid.eq(pid))
            .lock_exclusive()
            .one(db)
            .await?)
    }

    /// # Errors
    ///
    /// When a row cannot be written.
    pub async fn create_with_owner<C: ConnectionTrait + TransactionTrait>(
        db: &C,
        name: &str,
        user_id: i64,
    ) -> ModelResult<Self> {
        let txn = db.begin().await?;
        let organization = ActiveModel {
            pid: Set(Uuid::new_v4()),
            name: Set(name.to_owned()),
            ..Default::default()
        }
        .insert(&txn)
        .await?;
        memberships::ActiveModel {
            organization_id: Set(organization.id),
            user_id: Set(user_id),
            role: Set(Role::Owner.as_str().to_owned()),
            ..Default::default()
        }
        .insert(&txn)
        .await?;
        txn.commit().await?;
        Ok(organization)
    }

    /// # Errors
    ///
    /// On a database error.
    pub async fn find_by_pid<C: ConnectionTrait>(db: &C, pid: Uuid) -> ModelResult<Option<Self>> {
        Ok(Entity::find().filter(Column::Pid.eq(pid)).one(db).await?)
    }

    /// A customer staff added, with nobody who can sign in to it yet.
    ///
    /// # Errors
    ///
    /// `EntityAlreadyExists` when the address already belongs to a customer.
    pub async fn create_for_client<C: ConnectionTrait>(
        db: &C,
        name: &str,
        email: &str,
    ) -> ModelResult<Self> {
        let billed = Entity::find()
            .filter(Expr::expr(Func::lower(Expr::col(Column::BillingEmail))).eq(email))
            .one(db)
            .await?
            .is_some();
        let registered = users::Entity::find()
            .filter(Expr::expr(Func::lower(Expr::col(users::Column::Email))).eq(email))
            .one(db)
            .await?
            .is_some();
        if billed || registered {
            return Err(ModelError::EntityAlreadyExists);
        }
        ActiveModel {
            pid: Set(Uuid::new_v4()),
            name: Set(name.to_owned()),
            billing_email: Set(Some(email.to_owned())),
            ..Default::default()
        }
        .insert(db)
        .await
        .map_err(|err| match err.sql_err() {
            Some(SqlErr::UniqueConstraintViolation(_)) => ModelError::EntityAlreadyExists,
            _ => err.into(),
        })
    }

    /// # Errors
    ///
    /// On a database error.
    pub async fn owned_ids<C: ConnectionTrait>(db: &C, user_id: i64) -> ModelResult<Vec<i64>> {
        Ok(memberships::Entity::find()
            .filter(memberships::Column::UserId.eq(user_id))
            .filter(memberships::Column::Role.eq(Role::Owner.as_str()))
            .all(db)
            .await?
            .into_iter()
            .map(|membership| membership.organization_id)
            .collect())
    }

    /// # Errors
    ///
    /// On a database error.
    pub async fn list_for_user(
        db: &DatabaseConnection,
        user_id: i64,
    ) -> ModelResult<Vec<(Self, Role)>> {
        let rows = memberships::Entity::find()
            .filter(memberships::Column::UserId.eq(user_id))
            .find_also_related(Entity)
            .order_by_asc(memberships::Column::Id)
            .all(db)
            .await?;
        Ok(rows
            .into_iter()
            .filter_map(|(membership, organization)| {
                organization.map(|o| (o, Role::parse(&membership.role)))
            })
            .collect())
    }

    /// # Errors
    ///
    /// When the row cannot be written.
    pub async fn rename(self, db: &DatabaseConnection, name: &str) -> ModelResult<Self> {
        let mut organization = self.into_active_model();
        organization.name = Set(name.to_owned());
        Ok(organization.update(db).await?)
    }

    /// The organization and the user's role in it. An organization the user does not
    /// belong to is reported as not found, so its existence is not revealed.
    ///
    /// # Errors
    ///
    /// `EntityNotFound` for a stranger or an unknown id.
    pub async fn find_for_member<C: ConnectionTrait>(
        db: &C,
        pid: Uuid,
        user_id: i64,
    ) -> ModelResult<(Self, Role)> {
        let organization = Entity::find()
            .filter(Column::Pid.eq(pid))
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)?;
        let membership = memberships::Entity::find()
            .filter(memberships::Column::OrganizationId.eq(organization.id))
            .filter(memberships::Column::UserId.eq(user_id))
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)?;
        Ok((organization, Role::parse(&membership.role)))
    }
}
