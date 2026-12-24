//! The activity log: who looked at or took what. See `docs/specs/activity-log.md`.
//!
//! A row holds public ids and a [`Place`], never a name, an address, an amount, a file name or
//! free text. `audit_logs` stays the permanent record; this is the light
//! one that monthly archives take over (see [`archives`]).

pub mod archives;
pub mod origin;
pub mod settings;
pub mod sign_ins;

use axum::http::StatusCode;
use chrono::{DateTime, FixedOffset, Utc};
use loco_rs::prelude::*;
use sea_orm::{
    ActiveValue::Set, DatabaseTransaction, FromQueryResult, PaginatorTrait, QueryOrder,
    QuerySelect, Statement, TransactionTrait,
};

use crate::{
    controllers::coded_error,
    models::{
        _entities::activity_events::{ActiveModel, Column, Entity, Model},
        organizations, staff, users,
    },
    staff_access::CurrentStaff,
};
pub use origin::{Device, Origin, Place};

/// The same thing by the same person within this many minutes of its first row is counted there.
pub const MERGE_MINUTES: i32 = 10;
/// The most rows one person can have in one UTC day.
pub const DAILY_ROWS: u64 = 200;
/// The last of [`DAILY_ROWS`], one for each event: past the others an event is only counted, so
/// the limit neither loses it nor stops the person.
const COUNT_ONLY_ROWS: u64 = Event::ALL.len() as u64;
/// Refusals within [`MERGE_MINUTES`] before they are worth a row.
pub const REPEATED: i32 = 5;
pub const PAGE_SIZE: usize = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    BankDetailsViewed,
    DataExported,
    ReceiptDownloaded,
    FileDownloaded,
    ClientDataViewed,
    SignInNewDevice,
    SignInNewCountry,
    SignInFailedRepeated,
    CodeFailedRepeated,
    AccessDeniedRepeated,
}

impl Event {
    pub const ALL: [Self; 10] = [
        Self::BankDetailsViewed,
        Self::DataExported,
        Self::ReceiptDownloaded,
        Self::FileDownloaded,
        Self::ClientDataViewed,
        Self::SignInNewDevice,
        Self::SignInNewCountry,
        Self::SignInFailedRepeated,
        Self::CodeFailedRepeated,
        Self::AccessDeniedRepeated,
    ];

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::BankDetailsViewed => "bank_details_viewed",
            Self::DataExported => "data_exported",
            Self::ReceiptDownloaded => "receipt_downloaded",
            Self::FileDownloaded => "file_downloaded",
            Self::ClientDataViewed => "client_data_viewed",
            Self::SignInNewDevice => "sign_in_new_device",
            Self::SignInNewCountry => "sign_in_new_country",
            Self::SignInFailedRepeated => "sign_in_failed_repeated",
            Self::CodeFailedRepeated => "code_failed_repeated",
            Self::AccessDeniedRepeated => "access_denied_repeated",
        }
    }

    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|event| event.as_str() == value)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActorKind {
    Staff,
    Customer,
}

impl ActorKind {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Staff => "staff",
            Self::Customer => "customer",
        }
    }
}

/// Whose row it is, and where they came from.
#[derive(Debug, Clone)]
pub struct Person {
    pub kind: ActorKind,
    pub pid: Uuid,
    place: Place,
}

impl Person {
    #[must_use]
    pub fn staff(person: &staff::Model, place: &Place) -> Self {
        Self {
            kind: ActorKind::Staff,
            pid: person.pid,
            place: place.clone(),
        }
    }

    #[must_use]
    pub fn customer(user: &users::Model, place: &Place) -> Self {
        Self {
            kind: ActorKind::Customer,
            pid: user.pid,
            place: place.clone(),
        }
    }
}

impl From<&CurrentStaff> for Person {
    fn from(current: &CurrentStaff) -> Self {
        Self::staff(&current.staff, &current.place)
    }
}

/// Something a person did. `subject` is the public id of what it was about.
#[derive(Debug, Clone)]
pub struct Entry {
    event: Event,
    person: Person,
    organization: Option<Uuid>,
    subject: Option<Uuid>,
    times: i32,
}

impl Entry {
    #[must_use]
    pub const fn new(event: Event, person: Person) -> Self {
        Self {
            event,
            person,
            organization: None,
            subject: None,
            times: 1,
        }
    }

    #[must_use]
    pub const fn of(mut self, organization: Option<Uuid>) -> Self {
        self.organization = organization;
        self
    }

    #[must_use]
    pub const fn about(mut self, subject: Uuid) -> Self {
        self.subject = Some(subject);
        self
    }

    /// Whether the act must not happen without its row: taking data out, and staff reading or
    /// downloading what belongs to a client.
    const fn must_be_written(&self) -> bool {
        matches!(
            (self.event, self.person.kind),
            (Event::DataExported, _)
                | (
                    Event::ClientDataViewed | Event::ReceiptDownloaded | Event::FileDownloaded,
                    ActorKind::Staff
                )
        )
    }
}

fn unavailable() -> Error {
    coded_error(
        StatusCode::SERVICE_UNAVAILABLE,
        "activity_unavailable",
        "activity_unavailable",
    )
}

/// Writes the act down, before its answer is sent.
///
/// A failed write is counted for the Operations screen. It stops only the acts that must not
/// happen unrecorded; anything else goes on.
///
/// # Errors
///
/// `activity_unavailable` when the row of a data export, or of staff reading a client's
/// private data, cannot be written.
pub async fn record(ctx: &AppContext, entry: Entry) -> Result<()> {
    match write(&ctx.db, &entry).await {
        Ok(()) => Ok(()),
        Err(err) => {
            failed(ctx, entry.event, &err).await;
            if entry.must_be_written() {
                Err(unavailable())
            } else {
                Ok(())
            }
        }
    }
}

/// Staff opened a client's private data. Call it once the data is found and before it is sent.
///
/// # Errors
///
/// As [`record`], or on a database error.
pub async fn client_viewed(ctx: &AppContext, current: &CurrentStaff, client: Uuid) -> Result<()> {
    let entry = Entry::new(Event::ClientDataViewed, current.into());
    record(ctx, entry.of(Some(client)).about(client)).await
}

/// [`client_viewed`] for a record that names its client by row.
///
/// # Errors
///
/// As [`client_viewed`].
pub async fn client_viewed_through(
    ctx: &AppContext,
    current: &CurrentStaff,
    organization_id: i64,
) -> Result<()> {
    match organization_pid(&ctx.db, organization_id).await? {
        Some(client) => client_viewed(ctx, current, client).await,
        None => Ok(()),
    }
}

/// Somebody downloads a file, of a client's organization when it belongs to one.
///
/// # Errors
///
/// As [`record`].
pub async fn file_taken(
    ctx: &AppContext,
    person: Person,
    organization: Option<Uuid>,
    file: Uuid,
) -> Result<()> {
    let entry = Entry::new(Event::FileDownloaded, person).of(organization);
    record(ctx, entry.about(file)).await
}

/// # Errors
///
/// On a database error.
pub async fn organization_pid<C: ConnectionTrait>(db: &C, id: i64) -> Result<Option<Uuid>> {
    Ok(organizations::Entity::find_by_id(id)
        .one(db)
        .await?
        .map(|organization| organization.pid))
}

/// Counts a refusal, and writes it down from the [`REPEATED`]th within [`MERGE_MINUTES`] on.
/// Never fails the request that was refused.
pub async fn refused(ctx: &AppContext, event: Event, person: Person) {
    let count = match attempts(&ctx.db, event, person.pid).await {
        Ok(count) => count,
        Err(err) => return failed(ctx, event, &err).await,
    };
    let times = match count {
        ..REPEATED => return,
        REPEATED => REPEATED,
        _ => 1,
    };
    let entry = Entry {
        times,
        ..Entry::new(event, person)
    };
    if let Err(err) = write(&ctx.db, &entry).await {
        failed(ctx, event, &err).await;
    }
}

/// Passes on the answer to a client's one-time code, counting a wrong one.
///
/// # Errors
///
/// The answer's own.
pub async fn counting_wrong_code<T: Send>(
    ctx: &AppContext,
    user: &users::Model,
    place: &Place,
    answer: Result<T>,
) -> Result<T> {
    if matches!(&answer, Err(Error::CustomError(..))) {
        refused(
            ctx,
            Event::CodeFailedRepeated,
            Person::customer(user, place),
        )
        .await;
    }
    answer
}

#[derive(FromQueryResult)]
struct Count {
    count: i32,
}

async fn attempts(
    db: &DatabaseConnection,
    event: Event,
    person: Uuid,
) -> std::result::Result<i32, DbErr> {
    let sql = format!(
        "INSERT INTO activity_attempts AS a (actor_pid, event) VALUES ($1, $2) \
         ON CONFLICT (actor_pid, event) DO UPDATE SET \
             count = CASE WHEN a.started_at > now() - interval '{MERGE_MINUTES} minutes' \
                 THEN a.count + 1 ELSE 1 END, \
             started_at = CASE WHEN a.started_at > now() - interval '{MERGE_MINUTES} minutes' \
                 THEN a.started_at ELSE now() END \
         RETURNING count"
    );
    let statement = Statement::from_sql_and_values(
        db.get_database_backend(),
        sql,
        [person.into(), event.as_str().into()],
    );
    Ok(Count::find_by_statement(statement)
        .one(db)
        .await?
        .map_or(1, |row| row.count))
}

/// One change at a time for one person, so the merging and the daily limit count right.
pub(crate) async fn lock_person(
    txn: &DatabaseTransaction,
    person: Uuid,
) -> std::result::Result<(), DbErr> {
    txn.execute_raw(Statement::from_sql_and_values(
        txn.get_database_backend(),
        "SELECT pg_advisory_xact_lock(hashtextextended($1::text, 0))",
        [person.into()],
    ))
    .await?;
    Ok(())
}

async fn write(db: &DatabaseConnection, entry: &Entry) -> std::result::Result<(), DbErr> {
    let txn = db.begin().await?;
    lock_person(&txn, entry.person.pid).await?;
    let place = &entry.person.place;
    let now = Utc::now();
    let merge_from = now - chrono::Duration::minutes(i64::from(MERGE_MINUTES));
    let today = now.date_naive().and_time(chrono::NaiveTime::MIN).and_utc();
    let mine = || {
        Entity::find()
            .filter(Column::ActorPid.eq(entry.person.pid))
            .order_by_desc(Column::Id)
    };
    let same = |column: Column, value: Option<Uuid>| {
        value.map_or_else(|| column.is_null(), |value| column.eq(value))
    };
    let open = mine()
        .filter(Column::Event.eq(entry.event.as_str()))
        .filter(Column::OverLimit.eq(false))
        .filter(Column::CreatedAt.gt(merge_from))
        .filter(same(Column::OrganizationPid, entry.organization))
        .filter(same(Column::SubjectPid, entry.subject))
        .one(&txn)
        .await?;
    let full = open.is_none()
        && mine()
            .filter(Column::OverLimit.eq(false))
            .filter(Column::CreatedAt.gte(today))
            .count(&txn)
            .await?
            >= DAILY_ROWS - COUNT_ONLY_ROWS;
    let open = if full {
        mine()
            .filter(Column::Event.eq(entry.event.as_str()))
            .filter(Column::OverLimit.eq(true))
            .filter(Column::CreatedAt.gte(today))
            .one(&txn)
            .await?
    } else {
        open
    };
    if let Some(row) = open {
        let count = row.count.saturating_add(entry.times);
        let mut row = row.into_active_model();
        row.count = Set(count);
        row.last_at = Set(now.into());
        row.update(&txn).await?;
    } else {
        ActiveModel {
            created_at: Set(now.into()),
            last_at: Set(now.into()),
            event: Set(entry.event.as_str().to_owned()),
            count: Set(entry.times),
            actor_kind: Set(entry.person.kind.as_str().to_owned()),
            actor_pid: Set(entry.person.pid),
            organization_pid: Set(entry.organization.filter(|_| !full)),
            subject_pid: Set(entry.subject.filter(|_| !full)),
            network: Set(place.network.clone().filter(|_| !full)),
            country: Set(place.country.clone().filter(|_| !full)),
            device: Set(place.device.filter(|_| !full).map(Device::stored)),
            over_limit: Set(full),
            ..Default::default()
        }
        .insert(&txn)
        .await?;
    }
    txn.commit().await
}

/// Counts a row that could not be written, for the Operations screen.
pub(crate) async fn failed(ctx: &AppContext, event: Event, err: &DbErr) {
    tracing::error!(error = %err, event = event.as_str(), "could not write the activity log");
    let counted = ctx
        .db
        .execute_raw(Statement::from_sql_and_values(
            ctx.db.get_database_backend(),
            "INSERT INTO activity_write_failures AS f (day, event) \
             VALUES ((now() AT TIME ZONE 'UTC')::date, $1) \
             ON CONFLICT (day, event) DO UPDATE SET count = f.count + 1, last_at = now()",
            [event.as_str().into()],
        ))
        .await;
    if let Err(err) = counted {
        tracing::error!(error = %err, "could not count the failed activity log write");
    }
}

/// Rows that could not be written on the last two UTC days, and when the last one was.
#[derive(Debug, Default, FromQueryResult)]
pub struct WriteFailures {
    pub count: i64,
    pub last_at: Option<DateTime<FixedOffset>>,
}

/// # Errors
///
/// On a database error.
pub async fn write_failures<C: ConnectionTrait>(db: &C) -> Result<WriteFailures> {
    let statement = Statement::from_string(
        db.get_database_backend(),
        "SELECT coalesce(sum(count), 0)::bigint AS count, max(last_at) AS last_at \
         FROM activity_write_failures WHERE day >= (now() AT TIME ZONE 'UTC')::date - 1",
    );
    Ok(WriteFailures::find_by_statement(statement)
        .one(db)
        .await?
        .unwrap_or_default())
}

/// Who acted: everyone of a kind, or one person.
#[derive(Debug, Clone, Copy)]
pub enum Actor {
    Kind(ActorKind),
    Pid(Uuid),
}

#[derive(Debug, Default)]
pub struct Search {
    pub event: Option<Event>,
    pub actor: Option<Actor>,
    pub organization: Option<Uuid>,
    pub from: Option<DateTime<Utc>>,
    pub to: Option<DateTime<Utc>>,
    /// The last row of the previous page.
    pub after: Option<(DateTime<Utc>, Uuid)>,
}

/// Newest first: one page, and whether older rows remain.
///
/// # Errors
///
/// On a database error.
pub async fn search<C: ConnectionTrait>(db: &C, search: Search) -> Result<(Vec<Model>, bool)> {
    let mut wanted = Condition::all();
    if let Some(event) = search.event {
        wanted = wanted.add(Column::Event.eq(event.as_str()));
    }
    match search.actor {
        Some(Actor::Kind(kind)) => wanted = wanted.add(Column::ActorKind.eq(kind.as_str())),
        Some(Actor::Pid(pid)) => wanted = wanted.add(Column::ActorPid.eq(pid)),
        None => {}
    }
    if let Some(organization) = search.organization {
        wanted = wanted.add(Column::OrganizationPid.eq(organization));
    }
    if let Some(from) = search.from {
        wanted = wanted.add(Column::CreatedAt.gte(from));
    }
    if let Some(to) = search.to {
        wanted = wanted.add(Column::CreatedAt.lte(to));
    }
    if let Some((at, pid)) = search.after {
        wanted = wanted.add(
            Condition::any().add(Column::CreatedAt.lt(at)).add(
                Condition::all()
                    .add(Column::CreatedAt.eq(at))
                    .add(Column::Pid.lt(pid)),
            ),
        );
    }
    let mut rows = Entity::find()
        .filter(wanted)
        .order_by_desc(Column::CreatedAt)
        .order_by_desc(Column::Pid)
        .limit(PAGE_SIZE as u64 + 1)
        .all(db)
        .await?;
    let more = rows.len() > PAGE_SIZE;
    rows.truncate(PAGE_SIZE);
    Ok((rows, more))
}

/// Forgets what has served its purpose; part of the daily clean-up. Activity rows themselves
/// go only through [`archives`].
///
/// # Errors
///
/// On a database error.
pub async fn cleanup(db: &DatabaseConnection) -> Result<()> {
    for sql in [
        "DELETE FROM activity_attempts WHERE started_at < now() - interval '1 day'",
        "DELETE FROM activity_write_failures WHERE last_at < now() - interval '90 days'",
        "DELETE FROM activity_download_links WHERE expires_at < now() - interval '1 day'",
        "DELETE FROM client_sign_ins WHERE created_at < now() - interval '90 days'",
        // The newest stays, or a person who was away would be a stranger with nothing to
        // compare with, and no warning would go out.
        "DELETE FROM known_sign_ins AS old WHERE last_seen_at < now() - interval '400 days' \
         AND EXISTS (SELECT 1 FROM known_sign_ins AS newer \
             WHERE newer.person_pid = old.person_pid AND newer.kind = old.kind \
             AND (newer.last_seen_at, newer.id) > (old.last_seen_at, old.id))",
    ] {
        db.execute_unprepared(sql).await?;
    }
    Ok(())
}
