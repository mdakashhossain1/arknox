//! Sign-ins from a device or country a person has not used before.
//!
//! A device is known by a random cookie, of which only the hash is kept. The country comes from
//! a header of the trusted proxy (`settings.client_country_header`); without it no country is
//! ever known, new or mailed. The first sign-in only teaches what is usual.

use std::result::Result as StdResult;

use axum::{
    http::{header::SET_COOKIE, HeaderValue},
    response::Response,
};
use chrono::{Duration, Utc};
use loco_rs::prelude::*;
use sea_orm::{ActiveValue::Set, QueryOrder, QuerySelect, Statement, TransactionTrait};

use super::{failed, lock_person, record, Device, Entry, Event, Origin, Person};
use crate::{
    identity::{new_token, token_hash},
    jobs::{self, Kind, NewJob},
    mailers::account::AccountMailer,
    models::{
        _entities::{client_sign_ins, known_sign_ins},
        staff, users,
    },
};

/// Browsers keep no cookie longer than this.
const DEVICE_DAYS: i64 = 400;
/// The length of [`new_token`].
const TOKEN_LENGTH: usize = 43;
/// How many of their own sign-ins a client is shown.
const LISTED: u64 = 30;
const LISTED_DAYS: i64 = 90;
/// How many devices are remembered for one person; the oldest by last use are forgotten.
const DEVICES_KEPT: i64 = 50;

/// Whether a device cookie looks like one of ours.
pub(super) fn is_token(value: &str) -> bool {
    value.len() == TOKEN_LENGTH
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
}

fn secure(ctx: &AppContext) -> bool {
    ctx.config
        .auth
        .as_ref()
        .and_then(|auth| auth.session.as_ref())
        .and_then(|session| session.secure)
        .unwrap_or_else(|| ctx.config.server.host.starts_with("https://"))
}

pub(super) fn cookie_name(ctx: &AppContext) -> &'static str {
    if secure(ctx) {
        "__Host-arknox_device"
    } else {
        "arknox_device"
    }
}

/// The device cookie to send with the answer of a sign-in.
#[derive(Debug)]
pub struct Remembered(Option<HeaderValue>);

impl Remembered {
    #[must_use]
    pub fn remember(self, mut response: Response) -> Response {
        if let Some(cookie) = self.0 {
            response.headers_mut().append(SET_COOKIE, cookie);
        }
        response
    }
}

fn device_cookie(ctx: &AppContext, token: &str) -> Remembered {
    let name = cookie_name(ctx);
    let age = DEVICE_DAYS * 24 * 60 * 60;
    let secure = if secure(ctx) { "; Secure" } else { "" };
    let cookie = format!("{name}={token}; Path=/; Max-Age={age}; HttpOnly; SameSite=Lax{secure}");
    Remembered(HeaderValue::from_str(&cookie).ok())
}

/// What a sign-in was compared with.
struct Seen {
    device: Option<Uuid>,
    country: Option<Uuid>,
    mail: Option<Uuid>,
}

/// Notes a client's sign-in: for their own list, for the activity log, and a mail when the
/// country is new. A failure is logged and never stops the sign-in.
pub async fn customer(ctx: &AppContext, user: &users::Model, origin: &Origin) -> Remembered {
    let person = Person::customer(user, &origin.place);
    note(ctx, person, Some(user), origin).await
}

/// Notes a staff sign-in in the activity log.
pub async fn staff(ctx: &AppContext, person: &staff::Model, origin: &Origin) -> Remembered {
    note(ctx, Person::staff(person, &origin.place), None, origin).await
}

async fn note(
    ctx: &AppContext,
    person: Person,
    user: Option<&users::Model>,
    origin: &Origin,
) -> Remembered {
    let token = origin.cookie.clone().unwrap_or_else(new_token);
    match compare(ctx, &person, user, origin, &token).await {
        Ok(seen) => {
            for (event, subject) in [
                (Event::SignInNewDevice, seen.device),
                (Event::SignInNewCountry, seen.country),
            ] {
                if let Some(subject) = subject {
                    let entry = Entry::new(event, person.clone()).about(subject);
                    // These two never answer an error: a sign-in goes on without its row.
                    drop(record(ctx, entry).await);
                }
            }
            if let Some(job) = seen.mail {
                jobs::dispatch_soon(ctx, job).await;
            }
        }
        Err(err) => failed(ctx, Event::SignInNewDevice, &err).await,
    }
    device_cookie(ctx, &token)
}

/// Compares a sign-in with what the person used before, and learns from it.
async fn compare(
    ctx: &AppContext,
    person: &Person,
    user: Option<&users::Model>,
    origin: &Origin,
    token: &str,
) -> StdResult<Seen, DbErr> {
    let txn = ctx.db.begin().await?;
    lock_person(&txn, person.pid).await?;
    let known = known_sign_ins::Entity::find()
        .filter(known_sign_ins::Column::PersonPid.eq(person.pid))
        .all(&txn)
        .await?;
    let is_new = |kind: &str, value: &str| {
        let mut of_kind = known.iter().filter(|row| row.kind == kind).peekable();
        of_kind.peek().is_some() && of_kind.all(|row| row.value != value)
    };
    let device = token_hash(token);
    let new_device = is_new("device", &device);
    let new_country = origin
        .place
        .country
        .as_deref()
        .is_some_and(|country| is_new("country", country));
    let device = learn(&txn, person.pid, "device", &device).await?;
    txn.execute_raw(Statement::from_sql_and_values(
        txn.get_database_backend(),
        "DELETE FROM known_sign_ins WHERE person_pid = $1 AND kind = 'device' AND id NOT IN \
         (SELECT id FROM known_sign_ins WHERE person_pid = $1 AND kind = 'device' \
          ORDER BY last_seen_at DESC, id DESC LIMIT $2)",
        [person.pid.into(), DEVICES_KEPT.into()],
    ))
    .await?;
    let country = match origin.place.country.as_deref() {
        Some(country) => Some(learn(&txn, person.pid, "country", country).await?),
        None => None,
    };
    let mut mail = None;
    if let Some(user) = user {
        let row = client_sign_ins::ActiveModel {
            user_id: Set(user.id),
            country: Set(origin.place.country.clone()),
            device: Set(origin.place.device.map(Device::stored)),
            ..Default::default()
        }
        .insert(&txn)
        .await?;
        // An address nobody has checked may be somebody else's.
        if new_country && user.email_verified_at.is_some() {
            let job = NewJob::new_country(row.pid);
            let job = crate::models::jobs::Model::insert(&txn, job.kind.name(), job.args, None);
            mail = Some(job.await?);
        }
    }
    txn.commit().await?;
    Ok(Seen {
        device: new_device.then_some(device),
        country: country.filter(|_| new_country),
        mail,
    })
}

async fn learn<C: ConnectionTrait>(
    db: &C,
    person: Uuid,
    kind: &str,
    value: &str,
) -> StdResult<Uuid, DbErr> {
    let learnt = known_sign_ins::Entity::find()
        .from_raw_sql(Statement::from_sql_and_values(
            db.get_database_backend(),
            "INSERT INTO known_sign_ins (person_pid, kind, value) VALUES ($1, $2, $3) \
             ON CONFLICT (person_pid, kind, value) DO UPDATE SET last_seen_at = now() \
             RETURNING *",
            [person.into(), kind.into(), value.into()],
        ))
        .one(db)
        .await?
        .ok_or(DbErr::RecordNotInserted)?;
    Ok(learnt.pid)
}

/// Forgets the devices and countries of a deleted account.
///
/// # Errors
///
/// On a database error.
pub async fn forget<C: ConnectionTrait>(db: &C, person: Uuid) -> Result<()> {
    known_sign_ins::Entity::delete_many()
        .filter(known_sign_ins::Column::PersonPid.eq(person))
        .exec(db)
        .await?;
    Ok(())
}

/// The person's latest sign-ins of the last 90 days, newest first.
///
/// # Errors
///
/// On a database error.
pub async fn recent<C: ConnectionTrait>(
    db: &C,
    user: &users::Model,
) -> Result<Vec<client_sign_ins::Model>> {
    Ok(client_sign_ins::Entity::find()
        .filter(client_sign_ins::Column::UserId.eq(user.id))
        .filter(client_sign_ins::Column::CreatedAt.gt(Utc::now() - Duration::days(LISTED_DAYS)))
        .order_by_desc(client_sign_ins::Column::CreatedAt)
        .order_by_desc(client_sign_ins::Column::Id)
        .limit(LISTED)
        .all(db)
        .await?)
}

impl NewJob {
    /// Tells a client that somebody signed in from a country new to them.
    #[must_use]
    pub fn new_country(sign_in: Uuid) -> Self {
        Self {
            args: serde_json::json!({ "signIn": sign_in }),
            ..Self::new(Kind::MailNewCountry)
        }
    }
}

/// The job behind [`NewJob::new_country`]. Sends nothing once the account is gone.
///
/// # Errors
///
/// On a database error, or when the mail cannot be sent, so the job runs again.
pub async fn deliver(ctx: &AppContext, sign_in: Uuid) -> Result<()> {
    let found = client_sign_ins::Entity::find()
        .filter(client_sign_ins::Column::Pid.eq(sign_in))
        .one(&ctx.db)
        .await?;
    let Some((row, country)) = found.and_then(|row| row.country.clone().map(|c| (row, c))) else {
        return Ok(());
    };
    let Some(user) = users::Entity::find_by_id(row.user_id).one(&ctx.db).await? else {
        return Ok(());
    };
    let device = row.device.as_deref().and_then(Device::parse);
    jobs::without_detail(
        AccountMailer::send_new_country(ctx, &user, &country, device, row.created_at.to_utc())
            .await,
    )
}
