//! One-time codes a signed-in client asks for before a risky change to their own account.
//!
//! A request writes a waiting row; the code is made only when its message is written (see
//! [`Model::issue`]), so neither a job nor a log ever holds it, and only its keyed hash is
//! kept. A code lasts [`CODE_MINUTES`], takes [`CODE_TRIES`] guesses, and a person can ask
//! for [`REQUESTS_PER_HOUR`] codes of one kind an hour. A newer code ends the older one.

use axum::http::StatusCode;
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use chrono::{DateTime, Duration, Utc};
use loco_rs::prelude::*;
use rand::Rng;
use sea_orm::{sea_query::Expr, FromQueryResult, PaginatorTrait, Statement};

pub use super::_entities::account_codes::{ActiveModel, Column, Entity, Model};
use crate::{controllers::coded_error, secrets::Keyring};

impl ActiveModelBehavior for ActiveModel {}

/// Minutes a code can be used after its message is written.
pub const CODE_MINUTES: i64 = 10;
/// Guesses one code takes.
pub const CODE_TRIES: i32 = 5;
/// Codes of one kind a person can ask for in an hour.
pub const REQUESTS_PER_HOUR: u64 = 3;

/// What a code is for. Stored by [`Purpose::as_str`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Purpose {
    DeleteAccount,
    /// Proves the profile phone number; the row keeps the number as `target`.
    VerifyPhone,
    /// Makes another person an owner of an organization; the row keeps both as `target`.
    MakeOwner,
}

impl Purpose {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::DeleteAccount => "delete_account",
            Self::VerifyPhone => "verify_phone",
            Self::MakeOwner => "make_owner",
        }
    }
}

fn too_many() -> Error {
    coded_error(
        StatusCode::TOO_MANY_REQUESTS,
        "too_many_attempts",
        "too_many_attempts",
    )
}

fn invalid_code() -> Error {
    coded_error(StatusCode::BAD_REQUEST, "invalid_code", "invalid_code")
}

fn sealed(key_id: &str, hash: &[u8]) -> String {
    format!("{key_id}:{}", URL_SAFE_NO_PAD.encode(hash))
}

/// Six digits, the form every code takes.
#[must_use]
pub fn well_formed(code: &str) -> Option<String> {
    let code: String = code.chars().filter(|c| !c.is_whitespace()).collect();
    (code.len() == 6 && code.bytes().all(|byte| byte.is_ascii_digit())).then_some(code)
}

#[derive(FromQueryResult)]
struct Tried {
    id: i64,
    code_hash: String,
}

impl Model {
    /// Writes a waiting code for `user_id` and ends any older one of the same kind. Call it
    /// in the transaction that queues the code's message, after locking the person's row.
    ///
    /// # Errors
    ///
    /// `too_many_attempts` past [`REQUESTS_PER_HOUR`]; otherwise on a database error.
    pub async fn request<C: ConnectionTrait>(
        db: &C,
        user_id: i64,
        purpose: Purpose,
    ) -> Result<Self> {
        Self::request_for(db, user_id, purpose, None).await
    }

    /// [`Model::request`] for a code that proves `target`, such as a phone number.
    ///
    /// # Errors
    ///
    /// As [`Model::request`].
    pub async fn request_for<C: ConnectionTrait>(
        db: &C,
        user_id: i64,
        purpose: Purpose,
        target: Option<&str>,
    ) -> Result<Self> {
        let recent = Entity::find()
            .filter(Column::UserId.eq(user_id))
            .filter(Column::Purpose.eq(purpose.as_str()))
            .filter(Column::CreatedAt.gt(Utc::now() - Duration::hours(1)))
            .count(db)
            .await?;
        if recent >= REQUESTS_PER_HOUR {
            return Err(too_many());
        }
        Self::end_all(db, user_id, purpose).await?;
        Ok(ActiveModel {
            user_id: ActiveValue::Set(user_id),
            purpose: ActiveValue::Set(purpose.as_str().to_owned()),
            target: ActiveValue::Set(target.map(str::to_owned)),
            ..Default::default()
        }
        .insert(db)
        .await?)
    }

    /// How many codes of this kind were requested since a moment, for every account, or for
    /// one `target` (a phone number) when given.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn requested_since<C: ConnectionTrait>(
        db: &C,
        purpose: Purpose,
        target: Option<&str>,
        since: DateTime<Utc>,
    ) -> Result<u64> {
        let mut query = Entity::find()
            .filter(Column::Purpose.eq(purpose.as_str()))
            .filter(Column::CreatedAt.gte(since));
        if let Some(target) = target {
            query = query.filter(Column::Target.eq(target));
        }
        Ok(query.count(db).await?)
    }

    /// Ends every open code of this kind, for instance once the change it guarded is made.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn end_all<C: ConnectionTrait>(db: &C, user_id: i64, purpose: Purpose) -> Result<()> {
        Entity::update_many()
            .col_expr(Column::UsedAt, Expr::current_timestamp())
            .filter(Column::UserId.eq(user_id))
            .filter(Column::Purpose.eq(purpose.as_str()))
            .filter(Column::UsedAt.is_null())
            .exec(db)
            .await?;
        Ok(())
    }

    /// Makes the code of a waiting row and keeps its keyed hash. `None` when the row is gone,
    /// ended, or was issued before, so a job that runs twice sends no second, different code.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn issue<C: ConnectionTrait>(
        db: &C,
        keys: &Keyring,
        pid: Uuid,
        purpose: Purpose,
    ) -> Result<Option<(Self, String)>> {
        let code = format!("{:06}", rand::rng().random_range(0..1_000_000_u32));
        let (key_id, hash) = keys.hash(code.as_bytes());
        let issued = Entity::update_many()
            .col_expr(Column::CodeHash, Expr::value(sealed(&key_id, &hash)))
            .col_expr(
                Column::ExpiresAt,
                Expr::value(Utc::now() + Duration::minutes(CODE_MINUTES)),
            )
            .filter(Column::Pid.eq(pid))
            .filter(Column::Purpose.eq(purpose.as_str()))
            .filter(Column::CodeHash.is_null())
            .filter(Column::UsedAt.is_null())
            .exec(db)
            .await?;
        if issued.rows_affected == 0 {
            return Ok(None);
        }
        let row = Entity::find().filter(Column::Pid.eq(pid)).one(db).await?;
        Ok(row.map(|row| (row, code)))
    }

    /// Takes back a code whose message could not be sent, so the job's next run makes and
    /// sends a new one instead of finding the row issued and sending nothing. A code that was
    /// ended, used or issued again meanwhile is left alone.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn withdraw<C: ConnectionTrait>(&self, db: &C) -> Result<()> {
        let Some(hash) = self.code_hash.as_deref() else {
            return Ok(());
        };
        Entity::update_many()
            .col_expr(Column::CodeHash, Expr::value(sea_orm::Value::String(None)))
            .col_expr(
                Column::ExpiresAt,
                Expr::value(sea_orm::Value::ChronoDateTimeWithTimeZone(None)),
            )
            .col_expr(Column::Attempts, Expr::value(0))
            .filter(Column::Id.eq(self.id))
            .filter(Column::CodeHash.eq(hash))
            .filter(Column::UsedAt.is_null())
            .exec(db)
            .await?;
        Ok(())
    }

    /// Checks a code against the person's live code of this kind. The guess is counted
    /// before the code is compared, in its own statement, so a wrong guess counts even when
    /// the caller's change is not made.
    ///
    /// # Errors
    ///
    /// `invalid_code` for a wrong, ended or expired code, `too_many_attempts` once the live
    /// code's guesses are used up.
    pub async fn check(
        db: &DatabaseConnection,
        keys: &Keyring,
        user_id: i64,
        purpose: Purpose,
        code: &str,
    ) -> Result<Self> {
        let code = well_formed(code).ok_or_else(invalid_code)?;
        let tried = Tried::find_by_statement(Statement::from_sql_and_values(
            db.get_database_backend(),
            "UPDATE account_codes SET attempts = attempts + 1 \
             WHERE id = (SELECT id FROM account_codes WHERE user_id = $1 AND purpose = $2 \
                 AND used_at IS NULL AND code_hash IS NOT NULL AND expires_at > now() \
                 ORDER BY created_at DESC, id DESC LIMIT 1) \
             AND attempts < $3 RETURNING id, code_hash",
            [user_id.into(), purpose.as_str().into(), CODE_TRIES.into()],
        ))
        .one(db)
        .await?;
        let Some(tried) = tried else {
            let live = Entity::find()
                .filter(Column::UserId.eq(user_id))
                .filter(Column::Purpose.eq(purpose.as_str()))
                .filter(Column::UsedAt.is_null())
                .filter(Column::CodeHash.is_not_null())
                .filter(Column::ExpiresAt.gt(Utc::now()))
                .one(db)
                .await?;
            return Err(if live.is_some() {
                too_many()
            } else {
                invalid_code()
            });
        };
        let matches = keys
            .hashes(code.as_bytes())
            .iter()
            .any(|(key_id, hash)| sealed(key_id, hash) == tried.code_hash);
        if !matches {
            return Err(invalid_code());
        }
        Entity::find_by_id(tried.id)
            .one(db)
            .await?
            .ok_or_else(invalid_code)
    }

    /// Marks a checked code used, in the transaction that makes the change it guards.
    /// `false` when another request used it first.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn spend<C: ConnectionTrait>(&self, db: &C) -> Result<bool> {
        let spent = Entity::update_many()
            .col_expr(Column::UsedAt, Expr::current_timestamp())
            .filter(Column::Id.eq(self.id))
            .filter(Column::UsedAt.is_null())
            .exec(db)
            .await?;
        Ok(spent.rows_affected == 1)
    }
}
