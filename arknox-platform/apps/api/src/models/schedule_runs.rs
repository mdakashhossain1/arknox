//! One row per timed run, written by `jobs::run_schedule`. Rows are never named from outside,
//! so they have no `pid` (`docs/specs/jobs.md`, "Operations screen").

use sea_orm::{prelude::DateTimeWithTimeZone, ConnectionTrait, DbErr, FromQueryResult, Statement};

/// Days a run is kept before the daily clean-up deletes it.
pub const KEEP_DAYS: i32 = 90;

const START: &str = "INSERT INTO schedule_runs (name) VALUES ($1) RETURNING id";

const FINISH: &str = r"
UPDATE schedule_runs SET finished_at = now(), outcome = $2, jobs_started = $3 WHERE id = $1";

const LATEST: &str = r"
SELECT DISTINCT ON (name) name, started_at, finished_at, outcome, jobs_started
FROM schedule_runs
ORDER BY name, started_at DESC";

const LAST_DAILY_OK: &str = r"
SELECT max(finished_at) AS at FROM schedule_runs WHERE name = 'daily' AND outcome = 'ok'";

const PRUNE: &str = r"
DELETE FROM schedule_runs WHERE started_at < now() - make_interval(days => $1)";

#[derive(FromQueryResult)]
struct Id {
    id: i64,
}

#[derive(FromQueryResult)]
struct At {
    at: Option<DateTimeWithTimeZone>,
}

/// The latest run of one schedule.
#[derive(Debug, Clone, FromQueryResult)]
pub struct Run {
    pub name: String,
    pub started_at: DateTimeWithTimeZone,
    pub finished_at: Option<DateTimeWithTimeZone>,
    pub outcome: Option<String>,
    pub jobs_started: i32,
}

/// Writes a run as started and returns its row number, which stays on the server.
///
/// # Errors
///
/// On a database error.
pub async fn start<C: ConnectionTrait>(db: &C, name: &str) -> Result<i64, DbErr> {
    let row = Id::find_by_statement(Statement::from_sql_and_values(
        db.get_database_backend(),
        START,
        [name.into()],
    ))
    .one(db)
    .await?
    .ok_or_else(|| DbErr::RecordNotInserted)?;
    Ok(row.id)
}

/// Marks a run finished, `ok` or not, with how many jobs it handed over.
///
/// # Errors
///
/// On a database error.
pub async fn finish<C: ConnectionTrait>(
    db: &C,
    run: i64,
    ok: bool,
    jobs_started: usize,
) -> Result<(), DbErr> {
    db.execute_raw(Statement::from_sql_and_values(
        db.get_database_backend(),
        FINISH,
        [
            run.into(),
            if ok { "ok" } else { "failed" }.into(),
            i32::try_from(jobs_started).unwrap_or(i32::MAX).into(),
        ],
    ))
    .await?;
    Ok(())
}

/// The latest run of each schedule that has run at least once.
///
/// # Errors
///
/// On a database error.
pub async fn latest<C: ConnectionTrait>(db: &C) -> Result<Vec<Run>, DbErr> {
    Run::find_by_statement(Statement::from_string(db.get_database_backend(), LATEST))
        .all(db)
        .await
}

/// When the daily run last finished well.
///
/// # Errors
///
/// On a database error.
pub async fn last_daily_ok<C: ConnectionTrait>(
    db: &C,
) -> Result<Option<DateTimeWithTimeZone>, DbErr> {
    Ok(At::find_by_statement(Statement::from_string(
        db.get_database_backend(),
        LAST_DAILY_OK,
    ))
    .one(db)
    .await?
    .and_then(|row| row.at))
}

/// Deletes runs older than [`KEEP_DAYS`]. Returns how many went.
///
/// # Errors
///
/// On a database error.
pub async fn prune<C: ConnectionTrait>(db: &C) -> Result<u64, DbErr> {
    let result = db
        .execute_raw(Statement::from_sql_and_values(
            db.get_database_backend(),
            PRUNE,
            [KEEP_DAYS.into()],
        ))
        .await?;
    Ok(result.rows_affected())
}
