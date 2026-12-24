//! The first-time tour. The steps are listed here; the database keeps only what a person has
//! seen, so an id that is not listed is refused and a step added later stays unseen.

use chrono::{DateTime, FixedOffset};
use loco_rs::prelude::*;
use sea_orm::{FromQueryResult, Statement, TransactionTrait};

#[derive(Debug)]
pub struct Step {
    pub id: &'static str,
    /// The release that added the step; a person who has seen an older release sees it once.
    pub since: i16,
}

/// In the order the panel shows them.
pub const STEPS: [Step; 5] = [
    Step {
        id: "balance",
        since: 1,
    },
    Step {
        id: "projects",
        since: 1,
    },
    Step {
        id: "services_store",
        since: 1,
    },
    Step {
        id: "notifications",
        since: 1,
    },
    Step {
        id: "help",
        since: 1,
    },
];

#[must_use]
pub fn find(id: &str) -> Option<&'static Step> {
    STEPS.iter().find(|step| step.id == id)
}

#[must_use]
pub fn current_version() -> i16 {
    STEPS.iter().map(|step| step.since).max().unwrap_or(0)
}

/// What a person has seen; nothing at all for a person with no record.
#[derive(Debug, PartialEq, Eq)]
pub struct Progress {
    pub seen_version: i16,
    pub steps: Vec<&'static str>,
    pub dismissed_at: Option<DateTime<FixedOffset>>,
}

#[derive(FromQueryResult)]
struct Record {
    seen_version: i16,
    dismissed_at: Option<DateTime<FixedOffset>>,
}

#[derive(FromQueryResult)]
struct Seen {
    step_id: String,
}

const READ: &str = "SELECT seen_version, dismissed_at FROM tour_progress WHERE user_id = $1";

const READ_STEPS: &str = "SELECT step_id FROM tour_steps_seen WHERE user_id = $1";

const RECORD: &str = r"
INSERT INTO tour_progress (user_id, seen_version, dismissed_at)
VALUES ($1, $2, CASE WHEN $3 THEN now() END)
ON CONFLICT (user_id) DO UPDATE SET
    seen_version = greatest(tour_progress.seen_version, EXCLUDED.seen_version),
    dismissed_at = coalesce(tour_progress.dismissed_at, EXCLUDED.dismissed_at),
    updated_at = now()";

const SEE: &str = r"
INSERT INTO tour_steps_seen (user_id, step_id)
SELECT $1, unnest($2::text[])
ON CONFLICT (user_id, step_id) DO NOTHING";

/// # Errors
///
/// On a database error.
pub async fn read<C: ConnectionTrait>(db: &C, user_id: i64) -> Result<Progress> {
    let backend = db.get_database_backend();
    let record = Record::find_by_statement(Statement::from_sql_and_values(
        backend,
        READ,
        [user_id.into()],
    ))
    .one(db)
    .await?;
    let seen: Vec<String> = Seen::find_by_statement(Statement::from_sql_and_values(
        backend,
        READ_STEPS,
        [user_id.into()],
    ))
    .all(db)
    .await?
    .into_iter()
    .map(|row| row.step_id)
    .collect();
    Ok(Progress {
        seen_version: record.as_ref().map_or(0, |row| row.seen_version),
        steps: STEPS
            .iter()
            .map(|step| step.id)
            .filter(|id| seen.iter().any(|seen| seen == id))
            .collect(),
        dismissed_at: record.and_then(|row| row.dismissed_at),
    })
}

/// What a person does with the tour.
#[derive(Debug, Clone, Copy)]
pub enum Change {
    Step(&'static Step),
    /// Leaving the tour counts as having seen all of it.
    Skip,
    MarkAllSeen,
}

/// # Errors
///
/// On a database error.
pub async fn apply(db: &DatabaseConnection, user_id: i64, change: Change) -> Result<Progress> {
    let (version, skipped, ids): (i16, bool, Vec<String>) = match change {
        Change::Step(step) => (step.since, false, vec![step.id.to_owned()]),
        Change::Skip | Change::MarkAllSeen => (
            current_version(),
            matches!(change, Change::Skip),
            STEPS.iter().map(|step| step.id.to_owned()).collect(),
        ),
    };
    let txn = db.begin().await?;
    let backend = txn.get_database_backend();
    txn.execute_raw(Statement::from_sql_and_values(
        backend,
        RECORD,
        [user_id.into(), version.into(), skipped.into()],
    ))
    .await?;
    txn.execute_raw(Statement::from_sql_and_values(
        backend,
        SEE,
        [user_id.into(), ids.into()],
    ))
    .await?;
    txn.commit().await?;
    read(db, user_id).await
}
