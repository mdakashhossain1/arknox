use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// One row per timed run (daily, monthly, sweep), for the admin Operations screen.
///
/// Rows are never named from outside (the screen shows the last run of each schedule), so
/// the table has no `pid`. A run that dies before it ends keeps `finished_at` empty. The
/// daily clean-up deletes rows older than 90 days.
const UP: &str = r"
CREATE TABLE schedule_runs (
    id bigserial PRIMARY KEY,
    name varchar NOT NULL CONSTRAINT schedule_runs_name CHECK (name IN ('daily', 'monthly', 'sweep')),
    started_at timestamptz NOT NULL DEFAULT now(),
    finished_at timestamptz,
    outcome varchar CONSTRAINT schedule_runs_outcome CHECK (outcome IN ('ok', 'failed')),
    jobs_started integer NOT NULL DEFAULT 0 CONSTRAINT schedule_runs_jobs CHECK (jobs_started >= 0),
    CONSTRAINT schedule_runs_finished CHECK ((finished_at IS NULL) = (outcome IS NULL))
);

CREATE INDEX schedule_runs_latest ON schedule_runs (name, started_at DESC);
";

const DOWN: &str = r"
DROP TABLE schedule_runs;
";

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        m.get_connection().execute_unprepared(UP).await?;
        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        m.get_connection().execute_unprepared(DOWN).await?;
        Ok(())
    }
}
