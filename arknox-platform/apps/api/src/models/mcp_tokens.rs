use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use chrono::{DateTime, Utc};
use loco_rs::prelude::*;
use rand::RngCore;
use sea_orm::{ActiveValue::Set, PaginatorTrait, QueryOrder};
use uuid::Uuid;

use crate::identity::token_hash;

pub use super::_entities::mcp_tokens::{self, ActiveModel, Column, Entity, Model};

pub const TOKEN_PREFIX: &str = "mcp_";
const SHOWN_PREFIX_LENGTH: usize = 8;
/// Live tokens at once, across all staff.
pub const LIVE_LIMIT: u64 = 10;

impl ActiveModelBehavior for ActiveModel {}

/// What a token may do; each scope includes the one before it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Scope {
    Read,
    Draft,
    Publish,
}

impl Scope {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::Draft => "draft",
            Self::Publish => "publish",
        }
    }

    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        [Self::Read, Self::Draft, Self::Publish]
            .into_iter()
            .find(|scope| scope.as_str() == value)
    }
}

/// What a new token is made with.
pub struct Issue<'a> {
    pub staff_id: i64,
    pub name: &'a str,
    pub scope: Scope,
    pub expires_at: DateTime<Utc>,
    pub rate_limit: i32,
    pub allowed_ips: &'a [String],
}

impl Model {
    /// Returns the stored row and the full token, which cannot be recovered later.
    ///
    /// # Errors
    ///
    /// When the row cannot be written.
    pub async fn issue<C: ConnectionTrait>(
        db: &C,
        issue: Issue<'_>,
    ) -> ModelResult<(Self, String)> {
        let mut bytes = [0_u8; 32];
        rand::rng().fill_bytes(&mut bytes);
        let token = format!("{TOKEN_PREFIX}{}", URL_SAFE_NO_PAD.encode(bytes));
        let row = ActiveModel {
            pid: Set(Uuid::new_v4()),
            staff_id: Set(issue.staff_id),
            name: Set(issue.name.to_owned()),
            prefix: Set(token.chars().take(SHOWN_PREFIX_LENGTH).collect()),
            token_hash: Set(token_hash(&token)),
            scope: Set(issue.scope.as_str().to_owned()),
            expires_at: Set(issue.expires_at.into()),
            rate_limit: Set(issue.rate_limit),
            allowed_ips: Set(serde_json::json!(issue.allowed_ips)),
            ..Default::default()
        }
        .insert(db)
        .await?;
        Ok((row, token))
    }

    /// The token's row when it is known, whether or not it is still live.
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
            .await?)
    }

    #[must_use]
    pub fn is_live(&self, now: DateTime<Utc>) -> bool {
        self.revoked_at.is_none() && self.expires_at.to_utc() > now
    }

    #[must_use]
    pub fn scope(&self) -> Option<Scope> {
        Scope::parse(&self.scope)
    }

    #[must_use]
    pub fn addresses(&self) -> Vec<String> {
        serde_json::from_value(self.allowed_ips.clone()).unwrap_or_default()
    }

    /// Whether a call from `ip` is allowed: always, when no address is listed.
    #[must_use]
    pub fn admits(&self, ip: Option<&str>) -> bool {
        let listed = self.addresses();
        listed.is_empty() || ip.is_some_and(|ip| listed.iter().any(|allowed| allowed == ip))
    }

    /// How many tokens are live now.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn live_count<C: ConnectionTrait>(db: &C) -> ModelResult<u64> {
        Ok(Entity::find()
            .filter(Column::RevokedAt.is_null())
            .filter(Column::ExpiresAt.gt(Utc::now()))
            .count(db)
            .await?)
    }

    /// Every token, newest first.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn all<C: ConnectionTrait>(db: &C) -> ModelResult<Vec<Self>> {
        Ok(Entity::find()
            .order_by_desc(Column::CreatedAt)
            .order_by_desc(Column::Id)
            .all(db)
            .await?)
    }

    /// Notes a call: when and from where.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn touch<C: ConnectionTrait>(self, db: &C, ip: Option<&str>) -> ModelResult<()> {
        let mut row = self.into_active_model();
        row.last_used_at = Set(Some(Utc::now().into()));
        row.last_used_ip = Set(ip.map(str::to_owned));
        row.update(db).await?;
        Ok(())
    }
}
