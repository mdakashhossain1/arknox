//! One ZIP of activity rows per UTC month, kept in private storage. See
//! `docs/specs/activity-log.md`.
//!
//! Rows leave the database only after the stored file was read back and its size, checksum and
//! row count match. Archiving and deleting a month hold the same lock, so they never overlap.
//!
//! A month whose days are not over can be copied by hand. A copy removes no row, and the
//! month's last archive takes its place.

mod file;
mod links;

use std::{collections::BTreeMap, future::Future, path::Path};

use axum::http::StatusCode;
use chrono::{DateTime, Days, Months, NaiveDate, Utc};
use loco_rs::prelude::*;
use sea_orm::{
    ActiveValue::Set, DatabaseTransaction, FromQueryResult, PaginatorTrait, Statement,
    TransactionTrait,
};
use sha2::{Digest, Sha256};
use tokio::task::spawn_blocking;

use super::settings;
use crate::{
    billing::Actor,
    controllers::coded_error,
    jobs::{self, Kind, NewJob},
    models::{
        _entities::{activity_archives, activity_events},
        audit_logs::{self, StaffEvent},
        staff,
    },
};
pub use activity_archives::Model;
use file::{counted, hex, pack, Packed};
pub use links::{link, linked, redeem, LINK_MINUTES};

/// Rows read or deleted at a time.
pub const BATCH: u64 = 5_000;
/// Nothing younger is ever deleted, whoever asks. A trigger on the table holds the same line.
pub const PROTECTED_DAYS: u64 = 30;
/// Separates these advisory locks from others in the database.
const LOCK_CLASS: i32 = 0x0AC7;

/// The states of a month's archive. A month without a row here has none.
pub mod status {
    /// Asked for or being written; an older file, if there is one, still counts.
    pub const RUNNING: &str = "running";
    /// A checked copy of a month that is still kept in the database.
    pub const COPY_ONLY: &str = "copy_only";
    /// The month's last file, checked. Its rows are gone or are going.
    pub const READY: &str = "ready";
    pub const FAILED: &str = "failed";
    pub const DELETING: &str = "deleting";
    pub const DELETE_INCOMPLETE: &str = "delete_incomplete";
    /// File and rows are gone; the row stays as the month's history.
    pub const DELETED: &str = "deleted";
}

/// A UTC month.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Month(NaiveDate);

impl Month {
    #[must_use]
    pub fn of(day: NaiveDate) -> Self {
        use chrono::Datelike;
        Self(day.with_day(1).unwrap_or(day))
    }

    /// Reads `2026-08`.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        let day = NaiveDate::parse_from_str(&format!("{value}-01"), "%Y-%m-%d").ok()?;
        let month = Self(day);
        (month.name() == value).then_some(month)
    }

    #[must_use]
    pub fn name(self) -> String {
        self.0.format("%Y-%m").to_string()
    }

    /// The first day after it.
    #[must_use]
    pub fn end(self) -> NaiveDate {
        self.0 + Months::new(1)
    }

    fn bounds(self) -> (DateTime<Utc>, DateTime<Utc>) {
        let midnight = |day: NaiveDate| day.and_time(chrono::NaiveTime::MIN).and_utc();
        (midnight(self.0), midnight(self.end()))
    }

    /// The day its rows may move to an archive: every one is then at least `keep_days` old.
    #[must_use]
    pub fn due_on(self, keep_days: i32) -> NaiveDate {
        self.end() + Days::new(u64::from(keep_days.unsigned_abs()))
    }

    /// Whether all of it is older than [`PROTECTED_DAYS`].
    #[must_use]
    pub fn may_go(self, today: NaiveDate) -> bool {
        self.end() + Days::new(PROTECTED_DAYS) <= today
    }

    fn rows(self) -> Condition {
        let (from, to) = self.bounds();
        Condition::all()
            .add(activity_events::Column::CreatedAt.gte(from))
            .add(activity_events::Column::CreatedAt.lt(to))
    }

    /// Takes the month for the rest of the transaction, unless something else holds it.
    async fn lock(self, txn: &DatabaseTransaction) -> Result<bool> {
        #[derive(FromQueryResult)]
        struct Taken {
            taken: bool,
        }
        use chrono::Datelike;
        let key = self.0.year() * 100 + self.0.month().cast_signed();
        let taken = Taken::find_by_statement(Statement::from_sql_and_values(
            txn.get_database_backend(),
            "SELECT pg_try_advisory_xact_lock($1, $2) AS taken",
            [LOCK_CLASS.into(), key.into()],
        ))
        .one(txn)
        .await?;
        Ok(taken.is_some_and(|row| row.taken))
    }
}

fn job_failed(code: &str) -> Error {
    Error::Message(code.to_owned())
}

/// Does a job's work while a transaction of its own holds the month's lock. A job that dies gives
/// it back with its connection.
async fn holding<F>(ctx: &AppContext, month: Month, work: F) -> Result<()>
where
    F: Future<Output = Result<()>> + Send,
{
    let lock = ctx.db.begin().await?;
    if !month.lock(&lock).await? {
        return Err(job_failed("month_busy"));
    }
    let done = work.await;
    // Not left to the drop, which frees the lock only some time later.
    lock.rollback().await?;
    done
}

fn storage_failed(err: &impl std::fmt::Display) -> Error {
    tracing::error!(error = %err, "activity archive storage failed");
    job_failed("storage_failed")
}

async fn of_month<C: ConnectionTrait>(db: &C, month: Month) -> Result<Option<Model>> {
    Ok(activity_archives::Entity::find()
        .filter(activity_archives::Column::Month.eq(month.0))
        .one(db)
        .await?)
}

async fn rows_in<C: ConnectionTrait>(db: &C, month: Month) -> Result<u64> {
    Ok(activity_events::Entity::find()
        .filter(month.rows())
        .count(db)
        .await?)
}

async fn audit<C: ConnectionTrait>(
    db: &C,
    actor: Actor<'_>,
    action: &str,
    month: Month,
) -> Result<()> {
    audit_as(db, actor, action, month.name()).await
}

async fn audit_as<C: ConnectionTrait>(
    db: &C,
    actor: Actor<'_>,
    action: &str,
    target: String,
) -> Result<()> {
    let event = StaffEvent {
        actor: actor.staff,
        action,
        target: Some(target),
        ip: actor.ip.map(str::to_owned),
        ..Default::default()
    };
    audit_logs::Model::record_staff(db, event).await?;
    Ok(())
}

/// The server itself, for work nobody asked for by hand.
const SERVER: Actor<'static> = Actor {
    staff: None,
    ip: None,
};

impl NewJob {
    fn activity_archive(month: Month, asked_by: Option<&staff::Model>) -> Self {
        Self {
            args: serde_json::json!({
                "month": month.name(),
                "by": asked_by.map(|person| person.pid),
            }),
            ..Self::new(Kind::ActivityArchive)
        }
    }

    fn activity_delete(archive: Uuid) -> Self {
        Self {
            args: serde_json::json!({ "archive": archive }),
            ..Self::new(Kind::ActivityDelete)
        }
    }
}

/// The job of the daily run, and of the monthly one behind it: starts an archive for every
/// month past its days, and the deletion of files kept long enough when an Owner set a limit.
///
/// # Errors
///
/// On a database error.
pub async fn start_due(ctx: &AppContext) -> Result<()> {
    let today = Utc::now().date_naive();
    let rules = settings::load(&ctx.db, false).await?;
    let mut started = Vec::new();
    for month in unarchived(&ctx.db).await? {
        if month.due_on(rules.keep_days) <= today {
            let job = NewJob::activity_archive(month, None)
                .unique(format!("activity.archive:{}:{today}", month.name()));
            started.push(jobs::enqueue(&ctx.db, job).await?);
        }
    }
    if let Some(months) = rules.archive_keep_months {
        let limit = Months::new(months.unsigned_abs());
        for archive in activity_archives::Entity::find()
            .filter(activity_archives::Column::Status.eq(status::READY))
            .filter(activity_archives::Column::RowsRemovedAt.is_not_null())
            .all(&ctx.db)
            .await?
        {
            let month = Month(archive.month);
            let stored = archive.stored_at.map(|at| at.to_utc().date_naive());
            if stored.is_some_and(|day| day + limit <= today) {
                let txn = ctx.db.begin().await?;
                match start_delete(&txn, SERVER, month).await {
                    Ok(job) => {
                        txn.commit().await?;
                        started.push(job);
                    }
                    // Busy now; the next day's run tries again.
                    Err(err) => tracing::warn!(error = %err, "could not start an archive's end"),
                }
            }
        }
    }
    for job in started {
        jobs::dispatch_or_log(ctx, job).await;
    }
    Ok(())
}

/// What the database holds of a month.
#[derive(Debug, Clone, FromQueryResult)]
pub struct Held {
    month: NaiveDate,
    pub rows: i64,
    /// Their size in the table, without its indexes.
    pub size: i64,
    pub first_at: DateTimeWithTimeZone,
    pub last_at: DateTimeWithTimeZone,
}

/// Every month with rows in the database, oldest first.
async fn held<C: ConnectionTrait>(db: &C) -> Result<Vec<Held>> {
    Ok(Held::find_by_statement(Statement::from_string(
        db.get_database_backend(),
        "SELECT date_trunc('month', created_at AT TIME ZONE 'UTC')::date AS month, \
         count(*) AS rows, sum(pg_column_size(row))::bigint AS size, \
         min(created_at) AS first_at, max(last_at) AS last_at \
         FROM activity_events AS row GROUP BY 1 ORDER BY 1",
    ))
    .all(db)
    .await?)
}

/// Months whose rows still have to move once they are due: every one but the cleared and the
/// deleted.
async fn unarchived<C: ConnectionTrait>(db: &C) -> Result<Vec<Month>> {
    let archives = activity_archives::Entity::find().all(db).await?;
    let mut months: Vec<Month> = held(db)
        .await?
        .into_iter()
        .map(|held| Month(held.month))
        .filter(|month| !archives.iter().any(|archive| archive.month == month.0))
        .collect();
    months.extend(
        archives
            .iter()
            .filter(|archive| match archive.status.as_str() {
                status::RUNNING | status::COPY_ONLY | status::FAILED => true,
                status::READY => archive.rows_removed_at.is_none(),
                _ => false,
            })
            .map(|archive| Month(archive.month)),
    );
    months.sort_unstable();
    Ok(months)
}

fn conflict(code: &str) -> Error {
    coded_error(StatusCode::CONFLICT, code, code)
}

/// Asks for a month's archive now, in the caller's transaction. While the month is within its
/// days this makes a copy and no row goes. Answers the job, to dispatch after commit.
///
/// # Errors
///
/// `month_busy` while it is being archived or deleted, `nothing_to_archive` for a month with
/// no rows left, or on a database error.
pub async fn start_archive(
    txn: &DatabaseTransaction,
    person: &staff::Model,
    month: Month,
) -> Result<Uuid> {
    if !month.lock(txn).await? {
        return Err(conflict("month_busy"));
    }
    let found = of_month(txn, month).await?;
    if found.as_ref().is_some_and(|archive| {
        matches!(
            archive.status.as_str(),
            status::RUNNING | status::DELETING | status::DELETE_INCOMPLETE
        )
    }) {
        return Err(conflict("month_busy"));
    }
    if rows_in(txn, month).await? == 0 {
        return Err(conflict("nothing_to_archive"));
    }
    match found {
        // Its file is the last one and some rows may be gone already: only the clearing goes on.
        Some(archive) if archive.status == status::READY => {}
        Some(archive) => {
            set_status(txn, archive, status::RUNNING).await?;
        }
        None => {
            new_archive(txn, month).await?;
        }
    }
    jobs::enqueue(txn, NewJob::activity_archive(month, Some(person))).await
}

async fn new_archive<C: ConnectionTrait>(db: &C, month: Month) -> Result<Model> {
    let archive = activity_archives::ActiveModel {
        month: Set(month.0),
        ..Default::default()
    };
    Ok(archive.insert(db).await?)
}

/// The job that archives one month, and clears its rows when its days are over. Safe to run
/// again at any point. `by` is the Owner who asked, if one did.
///
/// # Errors
///
/// `month_busy`, `storage_failed` or `archive_check_failed`, or on a database error; the job
/// runs again and no unarchived row is gone.
pub async fn archive(ctx: &AppContext, month: &str, by: Option<Uuid>) -> Result<()> {
    let month = Month::parse(month).ok_or_else(|| job_failed("job_args_invalid"))?;
    holding(ctx, month, Box::pin(archive_held(ctx, month, by))).await
}

async fn archive_held(ctx: &AppContext, month: Month, by: Option<Uuid>) -> Result<()> {
    let keep_days = settings::load(&ctx.db, false).await?.keep_days;
    let due = month.due_on(keep_days) <= Utc::now().date_naive();
    let archive = match of_month(&ctx.db, month).await? {
        Some(archive) => archive,
        None if !due || rows_in(&ctx.db, month).await? == 0 => return Ok(()),
        None => new_archive(&ctx.db, month).await?,
    };
    let archive = match archive.status.as_str() {
        status::RUNNING | status::FAILED => store(ctx, archive, due, by).await?,
        status::COPY_ONLY if due => store(ctx, archive, due, by).await?,
        status::READY if due && archive.rows_removed_at.is_none() => archive,
        // Copied or cleared already, kept for longer again, or an Owner is deleting it.
        _ => return Ok(()),
    };
    let archive = drop_older_files(ctx, archive).await?;
    if archive.status == status::COPY_ONLY {
        return Ok(());
    }
    stored_bytes(ctx, &archive).await?;
    let stored = archive.row_count.unwrap_or_default();
    if i64::try_from(rows_in(&ctx.db, month).await?).unwrap_or(i64::MAX) > stored {
        return Err(job_failed("archive_check_failed"));
    }
    remove_rows(ctx, month).await?;
    let mut archive = archive.into_active_model();
    archive.rows_removed_at = Set(Some(Utc::now().into()));
    archive.updated_at = Set(Utc::now().into());
    archive.update(&ctx.db).await?;
    Ok(())
}

/// Where a version of a month's file is. The next version's name is known before it is
/// written, so a delete also finds a file left by a job that died after its upload.
fn file_key(archive: &Model, version: i32) -> String {
    format!("activity/{}-{version}.zip", archive.pid)
}

/// Writes the month's file beside the one it has, reads it back and checks it, then makes it
/// the month's file.
async fn store(ctx: &AppContext, archive: Model, due: bool, by: Option<Uuid>) -> Result<Model> {
    let month = Month(archive.month);
    let version = archive.version + 1;
    let archive = set_status(&ctx.db, archive, status::RUNNING).await?;
    let Packed { bytes, rows, times } = pack(&ctx.db, month, version, due).await?;
    let Some((first_at, last_at)) = times else {
        return Err(job_failed("archive_check_failed"));
    };
    let mut next = archive.clone();
    next.version = version;
    next.size = Some(i64::try_from(bytes.len()).unwrap_or(i64::MAX));
    next.sha256 = Some(hex(&Sha256::digest(&bytes)));
    next.row_count = Some(rows);
    let key = file_key(&archive, version);
    ctx.storage
        .upload(Path::new(&key), &bytes.into())
        .await
        .map_err(|err| storage_failed(&err))?;
    stored_bytes(ctx, &next).await?;

    let status = if due {
        status::READY
    } else {
        status::COPY_ONLY
    };
    let txn = ctx.db.begin().await?;
    let mut row = archive.into_active_model();
    row.status = Set(status.to_owned());
    row.version = Set(version);
    row.size = Set(next.size);
    row.sha256 = Set(next.sha256);
    row.row_count = Set(next.row_count);
    row.first_at = Set(Some(first_at));
    row.last_at = Set(Some(last_at));
    row.stored_at = Set(Some(Utc::now().into()));
    row.updated_at = Set(Utc::now().into());
    let archive = row.update(&txn).await?;
    let person = person(&txn, by).await?;
    let actor = Actor {
        staff: person.as_ref(),
        ip: None,
    };
    let target = format!("{} v{version} {status}", month.name());
    audit_as(&txn, actor, "activity_archive_created", target).await?;
    txn.commit().await?;
    Ok(archive)
}

async fn person<C: ConnectionTrait>(db: &C, pid: Option<Uuid>) -> Result<Option<staff::Model>> {
    let Some(pid) = pid else {
        return Ok(None);
    };
    Ok(staff::Entity::find()
        .filter(staff::Column::Pid.eq(pid))
        .one(db)
        .await?)
}

/// Deletes a file and makes sure it is gone.
async fn drop_file(ctx: &AppContext, key: &str) -> Result<()> {
    let key = Path::new(key);
    ctx.storage
        .delete(key)
        .await
        .map_err(|err| storage_failed(&err))?;
    let still_there = ctx
        .storage
        .exists(key)
        .await
        .map_err(|err| storage_failed(&err))?;
    if still_there {
        return Err(job_failed("storage_failed"));
    }
    Ok(())
}

/// Deletes the files the current one took the place of. A copy's job does not fail over one
/// that stays: the next version or the month's deletion tries again.
async fn drop_older_files(ctx: &AppContext, archive: Model) -> Result<Model> {
    for version in archive.oldest_file..archive.version {
        if let Err(err) = drop_file(ctx, &file_key(&archive, version)).await {
            return if archive.status == status::COPY_ONLY {
                Ok(archive)
            } else {
                Err(err)
            };
        }
    }
    let version = archive.version;
    let mut archive = archive.into_active_model();
    archive.oldest_file = Set(version);
    Ok(archive.update(&ctx.db).await?)
}

/// The file as storage holds it now, once its size, checksum and row count are right.
///
/// # Errors
///
/// `storage_failed` when it cannot be read, `archive_check_failed` when it is not the file
/// that was written.
async fn stored_bytes(ctx: &AppContext, archive: &Model) -> Result<Vec<u8>> {
    let mismatch = || job_failed("archive_check_failed");
    let (Some(size), Some(sha256), Some(rows)) =
        (archive.size, archive.sha256.clone(), archive.row_count)
    else {
        return Err(mismatch());
    };
    let bytes: Vec<u8> = ctx
        .storage
        .download(Path::new(&file_key(archive, archive.version)))
        .await
        .map_err(|err| storage_failed(&err))?;
    let month = Month(archive.month).name();
    spawn_blocking(move || {
        let right = i64::try_from(bytes.len()) == Ok(size)
            && hex(&Sha256::digest(&bytes)) == sha256
            && counted(&bytes, &month) == Some(rows);
        right.then_some(bytes)
    })
    .await
    .map_err(Error::msg)?
    .ok_or_else(mismatch)
}

async fn remove_rows(ctx: &AppContext, month: Month) -> Result<()> {
    let (from, to) = month.bounds();
    loop {
        let removed = ctx
            .db
            .execute_raw(Statement::from_sql_and_values(
                ctx.db.get_database_backend(),
                "DELETE FROM activity_events WHERE id IN (SELECT id FROM activity_events \
                 WHERE created_at >= $1 AND created_at < $2 ORDER BY id LIMIT $3)",
                [from.into(), to.into(), BATCH.cast_signed().into()],
            ))
            .await?
            .rows_affected();
        if removed < BATCH {
            return Ok(());
        }
    }
}

/// Writes the start of a month's deletion in the audit log and its job, in the caller's
/// transaction. Answers the job, to dispatch after commit.
///
/// # Errors
///
/// `too_recent` for a month with a day in the last [`PROTECTED_DAYS`], `month_busy` while it is
/// being archived or deleted, `nothing_to_delete`, or on a database error.
pub async fn start_delete(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    month: Month,
) -> Result<Uuid> {
    if !month.may_go(Utc::now().date_naive()) {
        return Err(conflict("too_recent"));
    }
    if !month.lock(txn).await? {
        return Err(conflict("month_busy"));
    }
    let archive = match of_month(txn, month).await? {
        Some(archive) if matches!(archive.status.as_str(), status::RUNNING | status::DELETING) => {
            return Err(conflict("month_busy"))
        }
        Some(archive) if archive.status == status::DELETED => {
            return Err(conflict("nothing_to_delete"))
        }
        Some(archive) => archive,
        None if rows_in(txn, month).await? == 0 => return Err(conflict("nothing_to_delete")),
        None => new_archive(txn, month).await?,
    };
    let pid = archive.pid;
    let mut archive = archive.into_active_model();
    archive.status = Set(status::DELETING.to_owned());
    archive.delete_by = Set(actor.staff.map(|person| person.id));
    archive.updated_at = Set(Utc::now().into());
    archive.update(txn).await?;
    audit(txn, actor, "activity_delete_started", month).await?;
    jobs::enqueue(txn, NewJob::activity_delete(pid)).await
}

/// Who asked for a deletion, for what the audit log says of its end.
async fn asked_by<C: ConnectionTrait>(db: &C, archive: &Model) -> Result<Option<staff::Model>> {
    Ok(match archive.delete_by {
        Some(id) => staff::Model::find_by_id(db, id).await?,
        None => None,
    })
}

/// The job that deletes a month: its file, then its rows, then the end in the audit log.
///
/// # Errors
///
/// `month_busy` or `storage_failed`, or on a database error; the job runs again.
pub async fn delete(ctx: &AppContext, archive: Uuid) -> Result<()> {
    let Some(found) = by_pid(&ctx.db, archive).await? else {
        return Ok(());
    };
    let month = Month(found.month);
    holding(ctx, month, Box::pin(delete_held(ctx, month, archive))).await
}

async fn delete_held(ctx: &AppContext, month: Month, archive: Uuid) -> Result<()> {
    let Some(archive) = by_pid(&ctx.db, archive).await? else {
        return Ok(());
    };
    if !matches!(
        archive.status.as_str(),
        status::DELETING | status::DELETE_INCOMPLETE
    ) {
        return Ok(());
    }
    for version in archive.oldest_file..=archive.version + 1 {
        drop_file(ctx, &file_key(&archive, version)).await?;
    }
    remove_rows(ctx, month).await?;
    let txn = ctx.db.begin().await?;
    let person = asked_by(&txn, &archive).await?;
    let mut archive = archive.into_active_model();
    archive.status = Set(status::DELETED.to_owned());
    archive.deleted_at = Set(Some(Utc::now().into()));
    archive.updated_at = Set(Utc::now().into());
    archive.update(&txn).await?;
    let actor = Actor {
        staff: person.as_ref(),
        ip: None,
    };
    audit(&txn, actor, "activity_delete_completed", month).await?;
    txn.commit().await?;
    Ok(())
}

async fn by_pid<C: ConnectionTrait>(db: &C, pid: Uuid) -> Result<Option<Model>> {
    Ok(activity_archives::Entity::find()
        .filter(activity_archives::Column::Pid.eq(pid))
        .one(db)
        .await?)
}

/// After an archive job's last try. The next daily run tries a month that is due again.
///
/// # Errors
///
/// On a database error.
pub async fn archive_gave_up(ctx: &AppContext, month: &str) -> Result<()> {
    let Some(month) = Month::parse(month) else {
        return Ok(());
    };
    let txn = ctx.db.begin().await?;
    if let Some(archive) = of_month(&txn, month).await? {
        let clearing = archive.status == status::READY && archive.rows_removed_at.is_none();
        if archive.status != status::RUNNING && !clearing {
            return Ok(());
        }
        let held = i64::try_from(rows_in(&txn, month).await?).unwrap_or(i64::MAX);
        // Once some rows went, the file holds more than the database: it is never written again.
        if !clearing || Some(held) >= archive.row_count {
            set_status(&txn, archive, status::FAILED).await?;
        }
    }
    audit(&txn, SERVER, "activity_archive_failed", month).await?;
    txn.commit().await?;
    Ok(())
}

/// After a deletion's last try. The Owner can ask for it again.
///
/// # Errors
///
/// On a database error.
pub async fn delete_gave_up(ctx: &AppContext, archive: Uuid) -> Result<()> {
    let txn = ctx.db.begin().await?;
    let Some(archive) = by_pid(&txn, archive).await? else {
        return Ok(());
    };
    if archive.status != status::DELETING {
        return Ok(());
    }
    let month = Month(archive.month);
    let person = asked_by(&txn, &archive).await?;
    set_status(&txn, archive, status::DELETE_INCOMPLETE).await?;
    let actor = Actor {
        staff: person.as_ref(),
        ip: None,
    };
    audit(&txn, actor, "activity_delete_failed", month).await?;
    txn.commit().await?;
    Ok(())
}

async fn set_status<C: ConnectionTrait>(db: &C, archive: Model, to: &str) -> Result<Model> {
    let mut archive = archive.into_active_model();
    archive.status = Set(to.to_owned());
    archive.updated_at = Set(Utc::now().into());
    Ok(archive.update(db).await?)
}

/// How many months wait for another try after a failed archive or deletion.
///
/// # Errors
///
/// On a database error.
pub async fn failed_months<C: ConnectionTrait>(db: &C) -> Result<u64> {
    Ok(activity_archives::Entity::find()
        .filter(
            activity_archives::Column::Status.is_in([status::FAILED, status::DELETE_INCOMPLETE]),
        )
        .count(db)
        .await?)
}

/// A month as the Owner's list shows it.
pub struct Listed {
    pub month: Month,
    pub archive: Option<Model>,
    /// What the database still holds of it.
    pub held: Option<Held>,
}

/// Every month with rows or an archive, newest first.
///
/// # Errors
///
/// On a database error.
pub async fn list<C: ConnectionTrait>(db: &C) -> Result<Vec<Listed>> {
    let mut months: BTreeMap<Month, Listed> = held(db)
        .await?
        .into_iter()
        .map(|held| {
            let month = Month(held.month);
            let listed = Listed {
                month,
                archive: None,
                held: Some(held),
            };
            (month, listed)
        })
        .collect();
    for archive in activity_archives::Entity::find().all(db).await? {
        let month = Month(archive.month);
        months
            .entry(month)
            .or_insert(Listed {
                month,
                archive: None,
                held: None,
            })
            .archive = Some(archive);
    }
    Ok(months.into_values().rev().collect())
}

/// What became of the months whose rows are no longer in the log, newest first.
///
/// For the end of the list: `archived`, `running`, `failed`, `deleted`, `delete_incomplete` or
/// `nothing`, from the log's first month on and within `from` and `to`. A month whose rows are
/// all still listed has no mark.
///
/// # Errors
///
/// On a database error.
pub async fn marks<C: ConnectionTrait>(
    db: &C,
    from: Option<DateTime<Utc>>,
    to: Option<DateTime<Utc>>,
) -> Result<Vec<(Month, &'static str)>> {
    let listed = list(db).await?;
    let Some(first) = listed.last().map(|item| item.month) else {
        return Ok(Vec::new());
    };
    let limit = |at: Option<DateTime<Utc>>| at.map(|at| Month::of(at.date_naive()));
    let oldest = limit(from).map_or(first, |from| from.max(first));
    let now = Month::of(Utc::now().date_naive());
    let mut month = limit(to).map_or(now, |to| to.min(now));
    let mut marks = Vec::new();
    while month >= oldest {
        let mark = match listed.iter().find(|item| item.month == month) {
            None => Some("nothing"),
            Some(Listed {
                archive: Some(archive),
                ..
            }) => match archive.status.as_str() {
                status::READY => Some("archived"),
                status::RUNNING | status::DELETING => Some("running"),
                status::FAILED => Some("failed"),
                status::DELETE_INCOMPLETE => Some("delete_incomplete"),
                status::DELETED => Some("deleted"),
                _ => None,
            },
            Some(_) => None,
        };
        marks.extend(mark.map(|mark| (month, mark)));
        month = Month(month.0 - Months::new(1));
    }
    Ok(marks)
}

impl Model {
    /// Whether there is a checked file to download.
    #[must_use]
    pub fn has_file(&self) -> bool {
        self.stored_at.is_some()
            && matches!(
                self.status.as_str(),
                status::READY | status::COPY_ONLY | status::RUNNING | status::FAILED
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(text: &str) -> NaiveDate {
        text.parse().unwrap()
    }

    #[test]
    fn a_month_is_named_one_way() {
        assert_eq!(Month::parse("2026-08").unwrap().name(), "2026-08");
        for wrong in ["2026-8", "2026-13", "2026-08-01", "", "26-08", "+2026-08"] {
            assert_eq!(Month::parse(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn a_month_is_due_and_may_go_only_once_its_last_day_is_old_enough() {
        let month = Month::parse("2026-08").unwrap();
        assert_eq!(month.due_on(90), day("2026-11-30"));
        assert!(!month.may_go(day("2026-09-30")));
        assert!(month.may_go(day("2026-10-01")));
    }
}
