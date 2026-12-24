use crate::pdf::labels::Language;
use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use loco_rs::{auth::session::SessionUser, hash, prelude::*};
use sea_orm::{
    sea_query::{Expr, LockBehavior, LockType},
    QuerySelect, SqlErr, TransactionSession,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub use super::_entities::users::{self, ActiveModel, Entity, Model};
use super::{api_keys, audit_logs, organizations};
use crate::{
    identity::{check_password, hash_new_password, new_token, token_hash},
    initializers::rate_limit::bucket,
};

pub const RESET_TOKEN_EXPIRATION_MIN: i64 = 30;
pub const PASSWORD_FAILURE_LIMIT: u64 = 5;
pub const PASSWORD_FAILURE_WINDOW_MIN: i64 = 15;
/// How long the link of the email check mail works.
pub const VERIFICATION_TOKEN_HOURS: i64 = 48;
/// Wrong sign-in passwords in [`PASSWORD_FAILURE_WINDOW_MIN`] before even the right one is
/// refused. Counted for the account, or for the address alone where the person is known to
/// sign in from it.
pub const SIGN_IN_FAILURE_LIMIT: u64 = 10;
/// How long an address someone signed in from is known as theirs.
const KNOWN_ADDRESS_DAYS: i64 = 90;
const PASSWORD_CHANGE_FAILED: &str = "auth.password_change_failed";
const SIGNED_IN: &str = "auth.login";
const SIGN_IN_FAILED: &str = "auth.login_failed";
/// Wrong passwords before one of these do not count any more.
const NEW_PASSWORD: [&str; 2] = ["auth.password_reset", "auth.password_changed"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PasswordCheck {
    Correct,
    Wrong,
    TooManyAttempts,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct LoginParams {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct RegisterParams {
    pub email: String,
    pub password: String,
    pub name: String,
    /// The panel's language when the person signed up; account mail is written in it. Any
    /// other value, or none, means English.
    #[serde(default)]
    pub language: Option<String>,
}

#[derive(Debug, Validate, Deserialize)]
pub struct Validator {
    #[validate(length(min = 2, message = "Name must be at least 2 characters long."))]
    pub name: String,
    #[validate(email(message = "invalid email"))]
    pub email: String,
}

impl Validatable for ActiveModel {
    fn validator(&self) -> Box<dyn Validate> {
        Box::new(Validator {
            name: self.name.as_ref().to_owned(),
            email: self.email.as_ref().to_owned(),
        })
    }
}

#[async_trait::async_trait]
impl ActiveModelBehavior for super::_entities::users::ActiveModel {
    async fn before_save<C>(self, _db: &C, insert: bool) -> Result<Self, DbErr>
    where
        C: ConnectionTrait,
    {
        self.validate()?;
        if insert {
            let mut this = self;
            this.pid = ActiveValue::Set(Uuid::new_v4());
            Ok(this)
        } else {
            Ok(self)
        }
    }
}

#[async_trait]
impl SessionUser for Model {
    async fn find_by_session_id(ctx: &AppContext, id: &str) -> Result<Option<Self>> {
        let Some(pid) = id.split_once('.').and_then(|(pid, _)| pid.parse().ok()) else {
            return Ok(None);
        };
        Ok(Self::find_by_public_id(&ctx.db, pid)
            .await?
            .filter(|user| user.session_id() == id))
    }
}

impl Model {
    /// What a session keeps to name this person: the public id and a mark of the password it
    /// was opened with, so a session of an older password is worth nothing, even one that was
    /// being opened while the password changed.
    #[must_use]
    pub fn session_id(&self) -> String {
        format!("{}.{}", self.pid, &token_hash(&self.password)[..16])
    }

    /// The row, locked until the transaction ends.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn lock<C: ConnectionTrait>(db: &C, id: i64) -> ModelResult<Option<Self>> {
        Ok(users::Entity::find_by_id(id)
            .lock(LockType::NoKeyUpdate)
            .one(db)
            .await?)
    }

    /// finds a user by the provided email
    ///
    /// # Errors
    ///
    /// When could not find user by the given token or DB query error
    pub async fn find_by_email(db: &DatabaseConnection, email: &str) -> ModelResult<Self> {
        let user = users::Entity::find()
            .filter(
                model::query::condition()
                    .eq(users::Column::Email, email)
                    .build(),
            )
            .one(db)
            .await?;
        user.ok_or_else(|| ModelError::EntityNotFound)
    }

    /// The person an email check link was mailed to: while it works, or when their address
    /// is already checked, so opening the link again is no error.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn find_by_verification_token(
        db: &DatabaseConnection,
        token: &str,
    ) -> ModelResult<Option<Self>> {
        let live = Utc::now() - Duration::hours(VERIFICATION_TOKEN_HOURS);
        Ok(users::Entity::find()
            .filter(users::Column::EmailVerificationTokenHash.eq(token_hash(token)))
            .filter(
                Condition::any()
                    .add(users::Column::EmailVerifiedAt.is_not_null())
                    .add(users::Column::EmailVerificationSentAt.gt(live)),
            )
            .one(db)
            .await?)
    }

    /// # Errors
    ///
    /// On a database error.
    pub async fn find_by_public_id<C: ConnectionTrait>(
        db: &C,
        pid: Uuid,
    ) -> ModelResult<Option<Self>> {
        Ok(users::Entity::find()
            .filter(users::Column::Pid.eq(pid))
            .one(db)
            .await?)
    }

    /// Makes the link token of an email check mail that is about to be sent. `None` when the
    /// mail is no longer wanted: the address is checked, or the request is too old.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn issue_verification_token<C: ConnectionTrait>(
        &self,
        db: &C,
    ) -> ModelResult<Option<String>> {
        let token = new_token();
        let live = Utc::now() - Duration::hours(VERIFICATION_TOKEN_HOURS);
        let issued = users::Entity::update_many()
            .col_expr(
                users::Column::EmailVerificationTokenHash,
                Expr::value(token_hash(&token)),
            )
            .filter(users::Column::Id.eq(self.id))
            .filter(users::Column::EmailVerifiedAt.is_null())
            .filter(users::Column::EmailVerificationSentAt.gt(live))
            .exec(db)
            .await?;
        Ok((issued.rows_affected == 1).then_some(token))
    }

    /// Makes the link token of a password reset mail that is about to be sent. `None` when
    /// the password was reset since, or the request is too old.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn issue_reset_token<C: ConnectionTrait>(
        &self,
        db: &C,
    ) -> ModelResult<Option<String>> {
        let token = new_token();
        let live = Utc::now() - Duration::minutes(RESET_TOKEN_EXPIRATION_MIN);
        let issued = users::Entity::update_many()
            .col_expr(
                users::Column::ResetTokenHash,
                Expr::value(token_hash(&token)),
            )
            .filter(users::Column::Id.eq(self.id))
            .filter(users::Column::ResetSentAt.gt(live))
            .exec(db)
            .await?;
        Ok((issued.rows_affected == 1).then_some(token))
    }

    /// Whether the reset mail asked for last is recent enough for its link to work.
    #[must_use]
    pub fn reset_link_works(&self) -> bool {
        let live = Utc::now() - Duration::minutes(RESET_TOKEN_EXPIRATION_MIN);
        self.reset_sent_at.is_some_and(|at| at > live)
    }

    /// The person a reset link was mailed to, while it works, locking the row when `db` is a
    /// transaction.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn find_by_reset_token<C: ConnectionTrait>(
        db: &C,
        token: &str,
    ) -> ModelResult<Option<Self>> {
        let live = Utc::now() - Duration::minutes(RESET_TOKEN_EXPIRATION_MIN);
        Ok(users::Entity::find()
            .filter(users::Column::ResetTokenHash.eq(token_hash(token)))
            .filter(users::Column::ResetSentAt.gt(live))
            .lock_exclusive()
            .one(db)
            .await?)
    }

    /// Spends a reset token and sets the new password. `None` for an unknown,
    /// expired or spent token.
    ///
    /// The link proves who owns the mailbox. An account that never did may have been
    /// opened by someone else, so it is verified and its organizations' keys revoked.
    ///
    /// # Errors
    ///
    /// On a database error or when the password cannot be hashed.
    pub async fn reset_password_with_token(
        db: &DatabaseConnection,
        token: &str,
        password: &str,
        ip: Option<&str>,
    ) -> ModelResult<Option<Self>> {
        let txn = db.begin().await?;
        let Some(user) = Self::find_by_reset_token(&txn, token).await? else {
            return Ok(None);
        };
        let never_verified = user.email_verified_at.is_none();
        let mut user = user.into_active_model();
        if never_verified {
            user.email_verified_at = ActiveValue::Set(Some(Utc::now().into()));
        }
        let user = user.reset_password(&txn, password).await?;
        if never_verified {
            for organization_id in organizations::Model::owned_ids(&txn, user.id).await? {
                if api_keys::Model::revoke_all(&txn, organization_id).await? > 0 {
                    audit_logs::Model::record(
                        &txn,
                        Some(organization_id),
                        Some(user.id),
                        "api_key.revoked",
                        ip,
                    )
                    .await?;
                }
            }
        }
        audit_logs::Model::record(&txn, None, Some(user.id), "auth.password_reset", ip).await?;
        txn.commit().await?;
        Ok(Some(user))
    }

    /// finds a user by the provided pid
    ///
    /// # Errors
    ///
    /// When could not find user  or DB query error
    pub async fn find_by_pid(db: &DatabaseConnection, pid: &str) -> ModelResult<Self> {
        let parse_uuid = Uuid::parse_str(pid).map_err(|e| ModelError::Any(e.into()))?;
        let user = users::Entity::find()
            .filter(
                model::query::condition()
                    .eq(users::Column::Pid, parse_uuid)
                    .build(),
            )
            .one(db)
            .await?;
        user.ok_or_else(|| ModelError::EntityNotFound)
    }

    /// Verifies whether the provided plain password matches the hashed password
    ///
    /// # Errors
    ///
    /// when could not verify password
    #[must_use]
    pub fn verify_password(&self, password: &str) -> bool {
        hash::verify_password(password, &self.password)
    }

    /// Checks the current password of a signed-in user and records a wrong one.
    /// The row lock stops parallel guesses from all passing the count; a request
    /// that finds it taken is refused rather than queued.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn check_current_password(
        &self,
        db: &DatabaseConnection,
        password: &str,
        ip: Option<&str>,
    ) -> ModelResult<PasswordCheck> {
        let txn = db.begin().await?;
        let Some(user) = users::Entity::find_by_id(self.id)
            .lock_with_behavior(LockType::NoKeyUpdate, LockBehavior::SkipLocked)
            .one(&txn)
            .await?
        else {
            return Ok(PasswordCheck::TooManyAttempts);
        };
        let since = Self::failure_window();
        let failures =
            audit_logs::Model::count_since(&txn, user.id, PASSWORD_CHANGE_FAILED, since).await?;
        let check = if failures >= PASSWORD_FAILURE_LIMIT {
            PasswordCheck::TooManyAttempts
        } else if matches(password, &user).await? {
            PasswordCheck::Correct
        } else {
            audit_logs::Model::record(&txn, None, Some(user.id), PASSWORD_CHANGE_FAILED, ip)
                .await?;
            PasswordCheck::Wrong
        };
        txn.commit().await?;
        Ok(check)
    }

    fn failure_window() -> DateTime<Utc> {
        Utc::now() - Duration::minutes(PASSWORD_FAILURE_WINDOW_MIN)
    }

    /// Checks the password of someone signing in and records a wrong one. After
    /// [`SIGN_IN_FAILURE_LIMIT`] wrong ones the right password is refused too, with the same
    /// answer; a new password starts the count again. An address the person signed in from
    /// lately has a count of its own, so wrong passwords from elsewhere do not keep them out.
    ///
    /// The count is read under a short row lock after the password is checked, so of any
    /// number of parallel guesses only those within the limit get a true answer.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn check_sign_in(
        &self,
        db: &DatabaseConnection,
        password: &str,
        ip: Option<&str>,
    ) -> ModelResult<bool> {
        let correct = matches(password, self).await?;
        let txn = db.begin().await?;
        let Some(now) = Self::lock(&txn, self.id).await? else {
            return Ok(false);
        };
        let since = audit_logs::Model::last_at(&txn, self.id, &NEW_PASSWORD)
            .await?
            .map_or_else(Self::failure_window, |at| at.max(Self::failure_window()));
        let failures = self.sign_in_failures(&txn, ip, since).await?;
        let open = failures < SIGN_IN_FAILURE_LIMIT;
        if open && !correct {
            audit_logs::Model::record(&txn, None, Some(self.id), SIGN_IN_FAILED, ip).await?;
        }
        txn.commit().await?;
        // The password may have been changed while the old one was being checked.
        Ok(open && correct && now.password == self.password)
    }

    /// The wrong sign-in passwords that count for a request from `ip`: those from there when
    /// the person signed in from there lately, else all of them.
    async fn sign_in_failures<C: ConnectionTrait>(
        &self,
        db: &C,
        ip: Option<&str>,
        since: DateTime<Utc>,
    ) -> ModelResult<u64> {
        // As the rate limit counts: an IPv6 subscriber holds a whole /64.
        let network = |ip: &str| ip.parse().ok().map(bucket);
        if let Some(here) = ip.and_then(network) {
            let lately = Utc::now() - Duration::days(KNOWN_ADDRESS_DAYS);
            let from_here = |addresses: Vec<String>| {
                let same = addresses.iter().filter(|ip| network(ip) == Some(here));
                same.count() as u64
            };
            let addresses =
                |action, since| audit_logs::Model::addresses_since(db, self.id, action, since);
            if from_here(addresses(SIGNED_IN, lately).await?) > 0 {
                return Ok(from_here(addresses(SIGN_IN_FAILED, since).await?));
            }
        }
        audit_logs::Model::count_since(db, self.id, SIGN_IN_FAILED, since).await
    }

    /// The slow hash of a new password, on a thread of its own.
    ///
    /// # Errors
    ///
    /// When the password cannot be hashed.
    pub async fn new_password_hash(password: &str) -> ModelResult<String> {
        new_hash(password).await
    }

    /// A new account without an organization of its own, for someone who joins another's.
    /// Call it in a transaction, with the [`Self::new_password_hash`] made before it.
    ///
    /// # Errors
    ///
    /// `EntityAlreadyExists` when the address has an account, or on a database error.
    pub async fn create_without_organization<C: ConnectionTrait>(
        db: &C,
        params: &RegisterParams,
        password_hash: String,
    ) -> ModelResult<Self> {
        if users::Entity::find()
            .filter(
                model::query::condition()
                    .eq(users::Column::Email, &params.email)
                    .build(),
            )
            .one(db)
            .await?
            .is_some()
        {
            return Err(ModelError::EntityAlreadyExists {});
        }

        users::ActiveModel {
            email: ActiveValue::set(params.email.clone()),
            password: ActiveValue::set(password_hash),
            name: ActiveValue::set(params.name.clone()),
            language: ActiveValue::set(
                params
                    .language
                    .as_deref()
                    .and_then(Language::from_code)
                    .unwrap_or(Language::En)
                    .code()
                    .to_owned(),
            ),
            ..Default::default()
        }
        .insert(db)
        .await
        .map_err(|err| match err.sql_err() {
            Some(SqlErr::UniqueConstraintViolation(_)) => ModelError::EntityAlreadyExists {},
            _ => err.into(),
        })
    }

    /// Asynchronously creates a user with a password and saves it to the
    /// database.
    ///
    /// # Errors
    ///
    /// When could not save the user into the DB
    pub async fn create_with_password<C: ConnectionTrait + TransactionTrait>(
        db: &C,
        params: &RegisterParams,
    ) -> ModelResult<Self> {
        // Hashed before the lookup, so a taken email costs as much time as a free one, and
        // before the transaction, so no database connection waits for it.
        let password_hash = Self::new_password_hash(&params.password).await?;
        let txn = db.begin().await?;
        let user = Self::create_without_organization(&txn, params, password_hash).await?;
        organizations::Model::create_with_owner(&txn, &user.name, user.id).await?;

        txn.commit().await?;

        Ok(user)
    }
}

async fn new_hash(password: &str) -> ModelResult<String> {
    hash_new_password(password.to_owned())
        .await
        .map_err(|err| ModelError::Any(err.into()))
}

async fn matches(password: &str, user: &Model) -> ModelResult<bool> {
    check_password(password.to_owned(), Some(user.password.clone()))
        .await
        .map_err(|err| ModelError::Any(err.into()))
}

impl Model {
    /// The language the account's mail is written in.
    #[must_use]
    pub fn mail_language(&self) -> Language {
        Language::from_code(&self.language).unwrap_or(Language::En)
    }
}

impl ActiveModel {
    /// Records that an email check mail was asked for, and ends the last link. The mail job
    /// makes the new one (see [`Model::issue_verification_token`]).
    ///
    /// # Errors
    ///
    /// when has DB query error
    pub async fn set_email_verification_sent<C: ConnectionTrait>(
        mut self,
        db: &C,
    ) -> ModelResult<Model> {
        self.email_verification_sent_at = ActiveValue::set(Some(Utc::now().into()));
        self.email_verification_token_hash = ActiveValue::Set(None);
        self.update(db).await.map_err(ModelError::from)
    }

    /// Records that a password reset mail was asked for, and ends the last link. The mail job
    /// makes the new one (see [`Model::issue_reset_token`]).
    ///
    /// # Errors
    ///
    /// when has DB query error
    pub async fn set_forgot_password_sent<C: ConnectionTrait>(
        mut self,
        db: &C,
    ) -> ModelResult<Model> {
        self.reset_sent_at = ActiveValue::set(Some(Utc::now().into()));
        self.reset_token_hash = ActiveValue::Set(None);
        self.update(db).await.map_err(ModelError::from)
    }

    /// Sets the language the account's mail is written in.
    ///
    /// # Errors
    ///
    /// When the row cannot be written.
    pub async fn set_language(
        mut self,
        db: &DatabaseConnection,
        language: Language,
    ) -> ModelResult<Model> {
        self.language = ActiveValue::Set(language.code().to_owned());
        self.update(db).await.map_err(ModelError::from)
    }

    /// Records the verification time when a user verifies their
    /// email and updates it in the database.
    ///
    /// The link's hash stays, so opening the link again answers that all is well.
    ///
    /// # Errors
    ///
    /// when has DB query error
    pub async fn verified<C: ConnectionTrait>(mut self, db: &C) -> ModelResult<Model> {
        self.email_verified_at = ActiveValue::set(Some(Utc::now().into()));
        self.update(db).await.map_err(ModelError::from)
    }

    /// Resets the current user password with a new password and
    /// updates it in the database.
    ///
    /// This method hashes the provided password and sets it as the new password
    /// for the user.
    ///
    /// # Errors
    ///
    /// when has DB query error or could not hashed the given password
    pub async fn reset_password<C: ConnectionTrait>(
        mut self,
        db: &C,
        password: &str,
    ) -> ModelResult<Model> {
        self.password = ActiveValue::set(new_hash(password).await?);
        self.reset_token_hash = ActiveValue::Set(None);
        self.reset_sent_at = ActiveValue::Set(None);
        self.update(db).await.map_err(ModelError::from)
    }
}
