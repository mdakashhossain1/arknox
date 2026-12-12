use loco_rs::prelude::*;
use sea_orm::{ActiveValue::Set, QueryOrder, TransactionSession, TransactionTrait};
use uuid::Uuid;

use super::_entities::memberships;
pub use super::_entities::organizations::{self, ActiveModel, Column, Entity, Model};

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
    pub async fn find_for_member(
        db: &DatabaseConnection,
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
