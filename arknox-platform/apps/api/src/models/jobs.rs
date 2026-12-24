//! The job outbox. Delivery and handlers live in `crate::jobs`.

use chrono::{Duration, Utc};
use sea_orm::{
    entity::prelude::*, FromQueryResult, Order, PaginatorTrait, QueryOrder, QuerySelect, Statement,
};

pub use super::_entities::jobs::{ActiveModel, Column, Entity, Model};

impl ActiveModelBehavior for ActiveModel {}

/// Every status a job can have, in the order the staff screen lists them.
pub const STATUSES: [&str; 4] = ["failed", "queued", "running", "done"];

/// How many jobs one page of the staff list holds.
pub const PAGE_SIZE: u64 = 25;

/// How many jobs have each status.
#[derive(Debug, Clone, FromQueryResult)]
pub struct StatusCount {
    pub status: String,
    pub count: i64,
}

const STATUS_COUNTS: &str = "SELECT status, count(*) AS count FROM jobs GROUP BY status";

/// One page of the staff list, newest first.
#[derive(Debug, Default)]
pub struct JobList {
    pub items: Vec<Model>,
    pub total: u64,
}

/// How long a running job may go silent before another delivery may take it over.
pub const STALE_RUNNING_MINUTES: i32 = 15;

/// What a delivery found when it tried to take a job.
#[derive(Debug)]
pub enum Claim {
    /// The job is now running here.
    Taken(Box<Model>),
    /// Done or failed already, or unknown: nothing to do.
    Finished,
    /// Another delivery is running it.
    Busy,
}

#[derive(FromQueryResult)]
struct Sends {
    sends: i32,
}

const INSERT: &str = r"
INSERT INTO jobs (pid, kind, args, unique_key)
VALUES ($1, $2, $3, $4)
ON CONFLICT (unique_key) DO NOTHING
RETURNING pid";

const CLAIM: &str = r"
UPDATE jobs
SET status = 'running', attempts = attempts + 1, started_at = now(), updated_at = now()
WHERE pid = $1
  AND (status = 'queued'
       OR (status = 'running' AND started_at < now() - make_interval(mins => $2)))
RETURNING *";

// Only the delivery that holds the claim (same attempt) may finish it. A job put back
// in the queue counts as just sent, so the sweep leaves it to the retry under way.
const FINISH: &str = r"
UPDATE jobs
SET status = $2, last_error = $3, updated_at = now(),
    finished_at = CASE WHEN $2 IN ('done', 'failed') THEN now() END,
    sent_at = CASE WHEN $2 = 'queued' THEN now() ELSE sent_at END
WHERE id = $1 AND status = 'running' AND attempts = $4";

// A waiting job of the same kind and arguments is closed when a newer one replaces it.
const SUPERSEDE: &str = r"
UPDATE jobs
SET status = 'done', last_error = 'superseded', finished_at = now(), updated_at = now()
WHERE kind = $1 AND args = $2 AND status IN ('queued', 'failed')";

const NEXT_SEND: &str = r"
UPDATE jobs SET sends = sends + 1, updated_at = now()
WHERE pid = $1 AND status IN ('queued', 'running')
RETURNING sends";

const SENT: &str = r"
UPDATE jobs SET sent_at = now(), updated_at = now() WHERE pid = $1";

const WAITING: &str = r"
SELECT pid FROM jobs
WHERE (status = 'queued'
       AND COALESCE(sent_at, created_at) < now() - make_interval(mins => $1))
   OR (status = 'running' AND started_at < now() - make_interval(mins => $2))
ORDER BY created_at
LIMIT $3";

const RETRY: &str = r"
UPDATE jobs
SET status = 'queued', attempts = 0, finished_at = NULL, updated_at = now()
WHERE pid = $1 AND status = 'failed'
RETURNING *";

// Rows another request is putting back are passed over, so two at once never answer the same job.
const RETRY_FAILED: &str = r"
UPDATE jobs
SET status = 'queued', attempts = 0, finished_at = NULL, updated_at = now()
WHERE id IN (
    SELECT id FROM jobs
    WHERE status = 'failed' AND ($1::text IS NULL OR kind = $1)
    ORDER BY created_at, id
    LIMIT $2
    FOR UPDATE SKIP LOCKED
)
RETURNING *";

// Oldest first, so a run cut short by the limit leaves only newer rows.
const PRUNE_DONE: &str = r"
DELETE FROM jobs
WHERE id IN (
    SELECT id FROM jobs
    WHERE status = 'done' AND finished_at < now() - make_interval(days => $1)
    ORDER BY finished_at
    LIMIT $2
)";

#[derive(FromQueryResult)]
struct Pid {
    pid: Uuid,
}

/// Longest error text kept on a row; the full error goes to the log.
const ERROR_LENGTH: usize = 500;

fn short(error: &str) -> String {
    error.chars().take(ERROR_LENGTH).collect()
}

impl Model {
    /// How many jobs of this kind and arguments were written in the last `seconds`. With
    /// `useful`, those that failed or were replaced before they ran are left out.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn written_within<C: ConnectionTrait>(
        db: &C,
        kind: &str,
        args: &Json,
        seconds: i64,
        useful: bool,
    ) -> Result<u64, DbErr> {
        let written = Entity::find()
            .filter(Column::Kind.eq(kind))
            .filter(Column::Args.eq(args.clone()))
            .filter(Column::CreatedAt.gt(Utc::now() - Duration::seconds(seconds)));
        let written = if useful {
            // A failed job that a newer one replaced is `done` with this note.
            written.filter(Column::Status.ne("failed")).filter(
                sea_orm::Condition::any()
                    .add(Column::LastError.is_null())
                    .add(Column::LastError.ne("superseded")),
            )
        } else {
            written
        };
        written.count(db).await
    }

    /// Writes a job row, normally inside the caller's transaction. With a `unique_key`
    /// that is already taken, nothing is written and the existing job's pid is returned.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn insert<C: ConnectionTrait>(
        db: &C,
        kind: &str,
        args: Json,
        unique_key: Option<&str>,
    ) -> Result<Uuid, DbErr> {
        let backend = db.get_database_backend();
        let inserted = Pid::find_by_statement(Statement::from_sql_and_values(
            backend,
            INSERT,
            [
                Uuid::new_v4().into(),
                kind.into(),
                args.into(),
                unique_key.map(str::to_owned).into(),
            ],
        ))
        .one(db)
        .await?;
        if let Some(row) = inserted {
            return Ok(row.pid);
        }
        Entity::find()
            .filter(Column::UniqueKey.eq(unique_key))
            .one(db)
            .await?
            .map(|job| job.pid)
            .ok_or_else(|| DbErr::RecordNotFound("jobs".to_owned()))
    }

    /// Closes queued or failed jobs of this kind with these arguments, so they never run.
    /// A job already running is left to finish.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn supersede<C: ConnectionTrait>(
        db: &C,
        kind: &str,
        args: Json,
    ) -> Result<(), DbErr> {
        db.execute_raw(Statement::from_sql_and_values(
            db.get_database_backend(),
            SUPERSEDE,
            [kind.into(), args.into()],
        ))
        .await?;
        Ok(())
    }

    /// # Errors
    ///
    /// On a database error.
    pub async fn find_by_pid<C: ConnectionTrait>(db: &C, pid: Uuid) -> Result<Option<Self>, DbErr> {
        Entity::find().filter(Column::Pid.eq(pid)).one(db).await
    }

    /// Takes a queued job, or a running one whose delivery went silent.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn claim<C: ConnectionTrait>(db: &C, pid: Uuid) -> Result<Claim, DbErr> {
        let taken = Entity::find()
            .from_raw_sql(Statement::from_sql_and_values(
                db.get_database_backend(),
                CLAIM,
                [pid.into(), STALE_RUNNING_MINUTES.into()],
            ))
            .one(db)
            .await?;
        if let Some(job) = taken {
            return Ok(Claim::Taken(Box::new(job)));
        }
        Ok(match Self::find_by_pid(db, pid).await? {
            Some(job) if job.status == "running" => Claim::Busy,
            _ => Claim::Finished,
        })
    }

    async fn set_status<C: ConnectionTrait>(
        &self,
        db: &C,
        status: &str,
        error: Option<&str>,
    ) -> Result<(), DbErr> {
        db.execute_raw(Statement::from_sql_and_values(
            db.get_database_backend(),
            FINISH,
            [
                self.id.into(),
                status.into(),
                error.map(short).into(),
                self.attempts.into(),
            ],
        ))
        .await?;
        Ok(())
    }

    /// # Errors
    ///
    /// On a database error.
    pub async fn mark_done<C: ConnectionTrait>(&self, db: &C) -> Result<(), DbErr> {
        self.set_status(db, "done", None).await
    }

    /// The last attempt failed; staff can retry it.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn mark_failed<C: ConnectionTrait>(&self, db: &C, error: &str) -> Result<(), DbErr> {
        self.set_status(db, "failed", Some(error)).await
    }

    /// Back to the queue for the next delivery.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn release<C: ConnectionTrait>(&self, db: &C, error: &str) -> Result<(), DbErr> {
        self.set_status(db, "queued", Some(error)).await
    }

    /// Numbers a new delivery before it is handed over, so a number is never used twice.
    /// `None` when the job is unknown, done or failed.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn next_send<C: ConnectionTrait>(db: &C, pid: Uuid) -> Result<Option<i32>, DbErr> {
        Ok(Sends::find_by_statement(Statement::from_sql_and_values(
            db.get_database_backend(),
            NEXT_SEND,
            [pid.into()],
        ))
        .one(db)
        .await?
        .map(|row| row.sends))
    }

    /// Records that a delivery was handed over.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn mark_sent<C: ConnectionTrait>(db: &C, pid: Uuid) -> Result<(), DbErr> {
        db.execute_raw(Statement::from_sql_and_values(
            db.get_database_backend(),
            SENT,
            [pid.into()],
        ))
        .await?;
        Ok(())
    }

    /// Jobs whose delivery seems lost: queued and not sent for `quiet_minutes`, or
    /// running and silent for longer than [`STALE_RUNNING_MINUTES`]. Oldest first.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn waiting<C: ConnectionTrait>(
        db: &C,
        quiet_minutes: i32,
        limit: u64,
    ) -> Result<Vec<Uuid>, DbErr> {
        let rows = Pid::find_by_statement(Statement::from_sql_and_values(
            db.get_database_backend(),
            WAITING,
            [
                quiet_minutes.into(),
                STALE_RUNNING_MINUTES.into(),
                i64::try_from(limit).unwrap_or(i64::MAX).into(),
            ],
        ))
        .all(db)
        .await?;
        Ok(rows.into_iter().map(|row| row.pid).collect())
    }

    /// Puts a failed job back in the queue with fresh attempts. `None` when the job is
    /// unknown or not failed.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn retry<C: ConnectionTrait>(db: &C, pid: Uuid) -> Result<Option<Self>, DbErr> {
        Entity::find()
            .from_raw_sql(Statement::from_sql_and_values(
                db.get_database_backend(),
                RETRY,
                [pid.into()],
            ))
            .one(db)
            .await
    }

    /// Puts up to `limit` failed jobs back in the queue with fresh attempts: the oldest
    /// first, of one kind or of all. Answers them in the order they were written.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn retry_failed<C: ConnectionTrait>(
        db: &C,
        kind: Option<&str>,
        limit: u64,
    ) -> Result<Vec<Self>, DbErr> {
        let mut jobs = Entity::find()
            .from_raw_sql(Statement::from_sql_and_values(
                db.get_database_backend(),
                RETRY_FAILED,
                [
                    kind.map(str::to_owned).into(),
                    i64::try_from(limit).unwrap_or(i64::MAX).into(),
                ],
            ))
            .all(db)
            .await?;
        jobs.sort_by_key(|job| (job.created_at, job.id));
        Ok(jobs)
    }

    /// Deletes up to `limit` jobs that finished as `done` more than `days` days ago.
    /// Queued, running and failed jobs are never touched. Returns how many went.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn prune_done<C: ConnectionTrait>(
        db: &C,
        days: i32,
        limit: u64,
    ) -> Result<u64, DbErr> {
        let result = db
            .execute_raw(Statement::from_sql_and_values(
                db.get_database_backend(),
                PRUNE_DONE,
                [days.into(), i64::try_from(limit).unwrap_or(i64::MAX).into()],
            ))
            .await?;
        Ok(result.rows_affected())
    }

    /// How many jobs have each status.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn status_counts<C: ConnectionTrait>(db: &C) -> Result<Vec<StatusCount>, DbErr> {
        StatusCount::find_by_statement(Statement::from_string(
            db.get_database_backend(),
            STATUS_COUNTS,
        ))
        .all(db)
        .await
    }

    /// One page of jobs, newest first, optionally of one status and one kind. `page`
    /// counts from 1.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn listed<C: ConnectionTrait>(
        db: &C,
        status: Option<&str>,
        kind: Option<&str>,
        page: u64,
    ) -> Result<JobList, DbErr> {
        let mut query = Entity::find();
        if let Some(status) = status {
            query = query.filter(Column::Status.eq(status));
        }
        if let Some(kind) = kind {
            query = query.filter(Column::Kind.eq(kind));
        }
        let total = query.clone().count(db).await?;
        let items = query
            .order_by(Column::CreatedAt, Order::Desc)
            .order_by(Column::Id, Order::Desc)
            .offset(page.saturating_sub(1).saturating_mul(PAGE_SIZE))
            .limit(PAGE_SIZE)
            .all(db)
            .await?;
        Ok(JobList { items, total })
    }
}
