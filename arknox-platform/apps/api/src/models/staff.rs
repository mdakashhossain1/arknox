use rand::random;
use std::ops::RangeInclusive;
use tokio::task::spawn_blocking;

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use chrono::{Duration, Utc};
use loco_rs::{hash, prelude::*};
use sea_orm::{sea_query::Expr, DbBackend, QueryOrder, QuerySelect, SqlErr, Statement};
use totp_rs::{Algorithm, Builder, Secret, Totp, TotpError};
use uuid::Uuid;
use validator::ValidateEmail;
use zxcvbn::{zxcvbn, Score};

pub use super::_entities::staff::{self, ActiveModel, Column, Entity, Model};
use super::{staff_backup_codes, staff_sessions};
use crate::{
    identity::{token_hash, verify_password_or_waste},
    secrets::Keyring,
    staff_access::Role,
};

pub const ATTEMPT_LIMIT: i32 = 5;
pub const LOCK_MINUTES: i32 = 15;
/// How long the first, second and every further code lock in a row lasts.
pub const CODE_LOCK_MINUTES: [i32; 3] = [15, 60, 24 * 60];
const ISSUER: &str = "Arknox";
const STEP_SECONDS: u64 = 30;
pub const PASSWORD_LENGTH: RangeInclusive<usize> = 12..=128;
const LINK_HOURS: i64 = 24;

impl ActiveModelBehavior for ActiveModel {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Invited,
    Active,
    Disabled,
}

impl Status {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Invited => "invited",
            Self::Active => "active",
            Self::Disabled => "disabled",
        }
    }
}

/// Accepted as a staff address. A colon would break the authenticator label.
#[must_use]
pub fn is_email(email: &str) -> bool {
    email.len() <= 254
        && email.validate_email()
        && !email.contains(|c: char| c == ':' || c.is_whitespace())
}

/// # Errors
///
/// When the blocking task cannot run.
pub async fn hash_new_password(password: String) -> Result<String> {
    spawn_blocking(move || hash::hash_password(&password))
        .await
        .map_err(Error::msg)?
}

/// # Errors
///
/// When the blocking task cannot run.
pub async fn is_weak_password(password: &str, name: &str, email: &str) -> Result<bool> {
    if !PASSWORD_LENGTH.contains(&password.chars().count()) {
        return Ok(true);
    }
    let password = password.to_owned();
    let mut known = vec![name.to_owned(), email.to_owned(), "arknox".to_owned()];
    known.extend(name.split_whitespace().map(str::to_owned));
    known.extend(email.split('@').next().map(str::to_owned));
    spawn_blocking(move || {
        let known: Vec<&str> = known.iter().map(String::as_str).collect();
        zxcvbn(&password, &known).score() < Score::Three
    })
    .await
    .map_err(Error::msg)
}

#[must_use]
pub fn secret_context(pid: Uuid, column: &str) -> String {
    format!("staff:{pid}:{column}")
}

fn authenticator(secret: &[u8], account: &str) -> Result<Totp, TotpError> {
    Builder::new()
        .with_algorithm(Algorithm::SHA1)
        .with_digits(6)
        .with_skew(1)
        .with_step_duration(STEP_SECONDS)
        .with_secret(secret.to_vec())
        .with_issuer(Some(ISSUER.to_owned()))
        .with_account_name(account.to_owned())
        .build()
}

fn unreadable_secret() -> ModelError {
    ModelError::msg("a stored authenticator secret cannot be decrypted with the configured keys")
}

pub struct Enrolment {
    pub secret: String,
    pub uri: String,
}

/// # Errors
///
/// When the blocking task cannot run.
pub async fn check_password(password: String, stored: Option<String>) -> Result<bool> {
    spawn_blocking(move || verify_password_or_waste(&password, stored.as_deref()))
        .await
        .map_err(Error::msg)
}

fn unused_step(step: i64) -> Condition {
    Condition::any()
        .add(Column::TotpLastStep.is_null())
        .add(Column::TotpLastStep.lt(step))
}

fn live_link(token: &str) -> Condition {
    Condition::all()
        .add(Column::LinkTokenHash.eq(token_hash(token)))
        .add(Column::LinkExpiresAt.gt(Utc::now()))
        .add(Column::DisabledAt.is_null())
}

impl Model {
    /// # Errors
    ///
    /// On a database error.
    pub async fn find_by_email<C: ConnectionTrait>(
        db: &C,
        email: &str,
    ) -> ModelResult<Option<Self>> {
        Ok(Entity::find()
            .filter(Column::Email.eq(email))
            .one(db)
            .await?)
    }

    /// # Errors
    ///
    /// On a database error.
    pub async fn find_by_id<C: ConnectionTrait>(db: &C, id: i64) -> ModelResult<Option<Self>> {
        Ok(Entity::find_by_id(id).one(db).await?)
    }

    /// # Errors
    ///
    /// On a database error.
    pub async fn find_by_pid<C: ConnectionTrait>(db: &C, pid: Uuid) -> ModelResult<Option<Self>> {
        Ok(Entity::find().filter(Column::Pid.eq(pid)).one(db).await?)
    }

    #[must_use]
    pub fn role(&self) -> Option<Role> {
        Role::parse(&self.role)
    }

    #[must_use]
    pub const fn status(&self) -> Status {
        if self.disabled_at.is_some() {
            Status::Disabled
        } else if self.activated_at.is_none() {
            Status::Invited
        } else {
            Status::Active
        }
    }

    #[must_use]
    pub const fn two_factor(&self) -> bool {
        self.totp_confirmed_at.is_some()
    }

    fn open_secret(&self, keys: &Keyring, sealed: &[u8], column: &str) -> ModelResult<Vec<u8>> {
        keys.decrypt(sealed, &secret_context(self.pid, column))
            .ok_or_else(unreadable_secret)
    }

    /// Records the time step of a matching code, so no code is accepted twice.
    ///
    /// # Errors
    ///
    /// When the stored secret cannot be read, or on a database error.
    pub async fn accept_code<C: ConnectionTrait>(
        &self,
        db: &C,
        keys: &Keyring,
        code: &str,
    ) -> ModelResult<bool> {
        let Some(sealed) = &self.totp_secret else {
            return Ok(false);
        };
        let secret = self.open_secret(keys, sealed, "totp_secret")?;
        let Some(step) = self.matching_step(&secret, code)? else {
            return Ok(false);
        };
        let mut update = Entity::update_many().col_expr(Column::TotpLastStep, Expr::value(step));
        if !keys.is_current(sealed) {
            let renewed = keys.encrypt(&secret, &secret_context(self.pid, "totp_secret"));
            update = update.col_expr(Column::TotpSecret, Expr::value(renewed));
        }
        let accepted = update
            .filter(Column::Id.eq(self.id))
            .filter(Column::TotpSecret.eq(sealed.clone()))
            .filter(Column::DisabledAt.is_null())
            .filter(unused_step(step))
            .exec(db)
            .await?;
        Ok(accepted.rows_affected == 1)
    }

    fn matching_step(&self, secret: &[u8], code: &str) -> ModelResult<Option<i64>> {
        let authenticator =
            authenticator(secret, &self.email).map_err(|err| ModelError::msg(&err.to_string()))?;
        let now = Utc::now().timestamp().unsigned_abs();
        Ok(authenticator
            .check(code, now)
            .and_then(|step| i64::try_from(step).ok()))
    }

    /// # Errors
    ///
    /// On a database error.
    pub async fn start_enrolment<C: ConnectionTrait>(
        &self,
        db: &C,
        keys: &Keyring,
    ) -> ModelResult<Enrolment> {
        let secret = random::<[u8; 20]>();
        let uri = authenticator(&secret, &self.email)
            .and_then(|authenticator| authenticator.to_url())
            .map_err(|err| ModelError::msg(&err.to_string()))?;
        let sealed = keys.encrypt(&secret, &secret_context(self.pid, "totp_pending_secret"));
        Entity::update_many()
            .col_expr(Column::TotpPendingSecret, Expr::value(sealed))
            .filter(Column::Id.eq(self.id))
            .exec(db)
            .await?;
        Ok(Enrolment {
            secret: Secret::from(secret.to_vec()).to_base32(),
            uri,
        })
    }

    /// # Errors
    ///
    /// When the stored secret cannot be read, or on a database error.
    pub async fn confirm_enrolment<C: ConnectionTrait>(
        &self,
        db: &C,
        keys: &Keyring,
        code: &str,
    ) -> ModelResult<bool> {
        let Some(pending) = &self.totp_pending_secret else {
            return Ok(false);
        };
        let secret = self.open_secret(keys, pending, "totp_pending_secret")?;
        let Some(step) = self.matching_step(&secret, code)? else {
            return Ok(false);
        };
        let sealed = keys.encrypt(&secret, &secret_context(self.pid, "totp_secret"));
        let confirmed = Entity::update_many()
            .col_expr(Column::TotpSecret, Expr::value(sealed))
            .col_expr(Column::TotpPendingSecret, Expr::cust("NULL"))
            .col_expr(Column::TotpConfirmedAt, Expr::current_timestamp())
            .col_expr(Column::TotpLastStep, Expr::value(step))
            .col_expr(
                Column::ActivatedAt,
                Expr::cust("COALESCE(activated_at, now())"),
            )
            .filter(Column::Id.eq(self.id))
            .filter(Column::TotpPendingSecret.eq(pending.clone()))
            .exec(db)
            .await?;
        Ok(confirmed.rows_affected == 1)
    }

    /// # Errors
    ///
    /// On a database error.
    pub async fn clear_code_attempts<C: ConnectionTrait>(&self, db: &C) -> ModelResult<()> {
        Entity::update_many()
            .col_expr(Column::FailedCodeCount, Expr::value(0))
            .col_expr(Column::CodeLockedUntil, Expr::cust("NULL"))
            .col_expr(Column::CodeLockLevel, Expr::value(0))
            .filter(Column::Id.eq(self.id))
            .exec(db)
            .await?;
        Ok(())
    }

    /// # Errors
    ///
    /// On a database error.
    pub async fn mark_signed_in<C: ConnectionTrait>(&self, db: &C) -> ModelResult<Self> {
        let mut person: ActiveModel = self.clone().into();
        person.last_sign_in_at = Set(Some(Utc::now().into()));
        Ok(person.update(db).await?)
    }

    /// # Errors
    ///
    /// On a database error.
    pub async fn list<C: ConnectionTrait>(db: &C) -> ModelResult<Vec<Self>> {
        Ok(Entity::find()
            .order_by_asc(Column::InvitedAt)
            .order_by_asc(Column::Id)
            .all(db)
            .await?)
    }

    /// # Errors
    ///
    /// On a database error.
    pub async fn lock_shared<C: ConnectionTrait>(db: &C, id: i64) -> ModelResult<Option<Self>> {
        Ok(Entity::find_by_id(id).lock_shared().one(db).await?)
    }

    /// # Errors
    ///
    /// On a database error.
    pub async fn lock_by_id<C: ConnectionTrait>(db: &C, id: i64) -> ModelResult<Option<Self>> {
        Ok(Entity::find_by_id(id).lock_exclusive().one(db).await?)
    }

    /// # Errors
    ///
    /// On a database error.
    pub async fn lock_by_pid<C: ConnectionTrait>(db: &C, pid: Uuid) -> ModelResult<Option<Self>> {
        Ok(Entity::find()
            .filter(Column::Pid.eq(pid))
            .lock_exclusive()
            .one(db)
            .await?)
    }

    /// # Errors
    ///
    /// On a database error.
    pub async fn set_role<C: ConnectionTrait>(&self, db: &C, role: Role) -> ModelResult<()> {
        let mut person: ActiveModel = self.clone().into();
        person.role = Set(role.as_str().to_owned());
        person.update(db).await?;
        Ok(())
    }

    /// Disabling also voids any link; enabling also lifts earlier lockouts.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn set_disabled<C: ConnectionTrait>(&self, db: &C, off: bool) -> ModelResult<()> {
        let mut person: ActiveModel = self.clone().into();
        person.disabled_at = Set(off.then(|| Utc::now().into()));
        if off {
            person.link_token_hash = Set(None);
            person.link_expires_at = Set(None);
        } else {
            person.failed_password_count = Set(0);
            person.password_locked_until = Set(None);
            person.failed_code_count = Set(0);
            person.code_locked_until = Set(None);
        }
        person.update(db).await?;
        Ok(())
    }

    /// # Errors
    ///
    /// On a database error.
    pub async fn remove<C: ConnectionTrait>(self, db: &C) -> ModelResult<()> {
        Entity::delete_by_id(self.id).exec(db).await?;
        Ok(())
    }

    /// # Errors
    ///
    /// On a database error.
    pub async fn rename<C: ConnectionTrait>(&self, db: &C, name: &str) -> ModelResult<Self> {
        let mut person: ActiveModel = self.clone().into();
        person.name = Set(name.to_owned());
        Ok(person.update(db).await?)
    }

    /// # Errors
    ///
    /// On a database error.
    pub async fn change_password<C: ConnectionTrait>(
        &self,
        db: &C,
        password_hash: String,
    ) -> ModelResult<()> {
        let mut person: ActiveModel = self.clone().into();
        person.password_hash = Set(Some(password_hash));
        person.password_changed_at = Set(Some(Utc::now().into()));
        person.link_token_hash = Set(None);
        person.link_expires_at = Set(None);
        person.update(db).await?;
        Ok(())
    }

    /// # Errors
    ///
    /// [`ModelError::EntityAlreadyExists`] when the address is taken.
    pub async fn invite<C: ConnectionTrait>(db: &C, email: &str, role: Role) -> ModelResult<Self> {
        let person = ActiveModel {
            pid: Set(Uuid::new_v4()),
            email: Set(email.to_owned()),
            name: Set(String::new()),
            role: Set(role.as_str().to_owned()),
            invited_at: Set(Utc::now().into()),
            ..Default::default()
        }
        .insert(db)
        .await;
        person.map_err(|err| match err.sql_err() {
            Some(SqlErr::UniqueConstraintViolation(_)) => ModelError::EntityAlreadyExists {},
            _ => err.into(),
        })
    }

    /// # Errors
    ///
    /// On a database error.
    pub async fn issue_link<C: ConnectionTrait>(&self, db: &C) -> ModelResult<String> {
        let token = URL_SAFE_NO_PAD.encode(random::<[u8; 32]>());
        let expires = Utc::now() + Duration::hours(LINK_HOURS);
        Entity::update_many()
            .col_expr(Column::LinkTokenHash, Expr::value(token_hash(&token)))
            .col_expr(Column::LinkExpiresAt, Expr::value(expires))
            .filter(Column::Id.eq(self.id))
            .exec(db)
            .await?;
        Ok(token)
    }

    /// # Errors
    ///
    /// On a database error.
    pub async fn find_by_link<C: ConnectionTrait>(
        db: &C,
        token: &str,
    ) -> ModelResult<Option<Self>> {
        Ok(Entity::find().filter(live_link(token)).one(db).await?)
    }

    /// # Errors
    ///
    /// On a database error.
    pub async fn accept_link<C: ConnectionTrait>(
        &self,
        db: &C,
        token: &str,
        name: &str,
        password_hash: &str,
    ) -> ModelResult<bool> {
        let accepted = Entity::update_many()
            .col_expr(Column::Name, Expr::value(name))
            .col_expr(Column::PasswordHash, Expr::value(password_hash))
            .col_expr(Column::PasswordChangedAt, Expr::current_timestamp())
            .col_expr(Column::LinkTokenHash, Expr::cust("NULL"))
            .col_expr(Column::LinkExpiresAt, Expr::cust("NULL"))
            .col_expr(Column::FailedPasswordCount, Expr::value(0))
            .col_expr(Column::PasswordLockedUntil, Expr::cust("NULL"))
            .filter(Column::Id.eq(self.id))
            .filter(live_link(token))
            .exec(db)
            .await?;
        Ok(accepted.rows_affected == 1)
    }

    /// # Errors
    ///
    /// On a database error.
    pub async fn reset_sign_in<C: ConnectionTrait>(&self, db: &C) -> ModelResult<()> {
        let mut update = Entity::update_many()
            .col_expr(Column::FailedPasswordCount, Expr::value(0))
            .col_expr(Column::FailedCodeCount, Expr::value(0));
        for column in [
            Column::PasswordHash,
            Column::PasswordChangedAt,
            Column::TotpSecret,
            Column::TotpPendingSecret,
            Column::TotpConfirmedAt,
            Column::TotpLastStep,
            Column::PasswordLockedUntil,
            Column::CodeLockedUntil,
            Column::LinkTokenHash,
            Column::LinkExpiresAt,
        ] {
            update = update.col_expr(column, Expr::cust("NULL"));
        }
        update.filter(Column::Id.eq(self.id)).exec(db).await?;
        staff_backup_codes::Model::delete_all(db, self.id).await?;
        staff_sessions::Model::revoke_all(db, self.id, None).await?;
        Ok(())
    }

    /// # Errors
    ///
    /// On a database error.
    pub async fn restore_as_owner<C: ConnectionTrait>(&self, db: &C) -> ModelResult<Self> {
        let mut person: ActiveModel = self.clone().into();
        person.role = Set(Role::Owner.as_str().to_owned());
        person.disabled_at = Set(None);
        Ok(person.update(db).await?)
    }

    /// The ids of the Owners who can sign in, locked until the transaction ends so
    /// that two changes cannot each leave the other as the last one.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn lock_working_owners<C: ConnectionTrait>(db: &C) -> ModelResult<Vec<i64>> {
        Ok(Entity::find()
            .select_only()
            .column(Column::Id)
            .filter(Column::Role.eq(Role::Owner.as_str()))
            .filter(Column::DisabledAt.is_null())
            .filter(Column::ActivatedAt.is_not_null())
            .filter(Column::TotpConfirmedAt.is_not_null())
            .order_by_asc(Column::Id)
            .lock_exclusive()
            .into_tuple()
            .all(db)
            .await?)
    }

    /// # Errors
    ///
    /// On a database error.
    pub async fn claim_password_attempt<C: ConnectionTrait>(
        &self,
        db: &C,
    ) -> ModelResult<Option<i32>> {
        let minutes = LOCK_MINUTES.to_string();
        let columns = ("failed_password_count", "password_locked_until");
        self.claim(db, columns, &minutes, None).await
    }

    /// # Errors
    ///
    /// On a database error.
    pub async fn claim_code_attempt<C: ConnectionTrait>(&self, db: &C) -> ModelResult<Option<i32>> {
        let [first, second, further] = CODE_LOCK_MINUTES;
        let minutes =
            format!("(ARRAY[{first}, {second}, {further}])[LEAST(code_lock_level, 2) + 1]");
        let columns = ("failed_code_count", "code_locked_until");
        self.claim(db, columns, &minutes, Some("code_lock_level"))
            .await
    }

    /// One statement, so parallel guesses queue on the row and cannot all pass.
    /// The attempt that reaches the limit is still checked, and sets the lock.
    async fn claim<C: ConnectionTrait>(
        &self,
        db: &C,
        (count, locked): (&str, &str),
        minutes: &str,
        level: Option<&str>,
    ) -> ModelResult<Option<i32>> {
        let locks_now = format!("{locked} IS NULL AND {count} + 1 >= $2");
        let raise = level.map_or_else(String::new, |level| {
            format!(", {level} = {level} + CASE WHEN {locks_now} THEN 1 ELSE 0 END")
        });
        let sql = format!(
            "UPDATE staff SET \
                 {count} = CASE WHEN {locked} IS NULL THEN {count} + 1 ELSE 1 END, \
                 {locked} = CASE WHEN {locks_now} THEN now() + make_interval(mins => {minutes}) END\
                 {raise} \
             WHERE id = $1 AND disabled_at IS NULL AND ({locked} IS NULL OR {locked} <= now()) \
             RETURNING {count}"
        );
        let statement = Statement::from_sql_and_values(
            DbBackend::Postgres,
            sql,
            [self.id.into(), ATTEMPT_LIMIT.into()],
        );
        Ok(db
            .query_one_raw(statement)
            .await?
            .map(|row| row.try_get_by_index::<i32>(0))
            .transpose()?)
    }

    /// # Errors
    ///
    /// On a database error.
    pub async fn clear_password_attempts<C: ConnectionTrait>(&self, db: &C) -> ModelResult<()> {
        Entity::update_many()
            .col_expr(Column::FailedPasswordCount, Expr::value(0))
            .col_expr(Column::PasswordLockedUntil, Expr::cust("NULL"))
            .filter(Column::Id.eq(self.id))
            .exec(db)
            .await?;
        Ok(())
    }
}
