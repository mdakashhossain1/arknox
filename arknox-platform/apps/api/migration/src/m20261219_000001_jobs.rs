use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

// The outbox of background jobs. A row is written in the same transaction as the
// change that needs it; delivery happens after commit. `args` holds public ids only.
const UP: &str = r"
CREATE TABLE jobs (
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL UNIQUE,
    kind text NOT NULL CHECK (length(kind) BETWEEN 1 AND 64),
    args jsonb NOT NULL DEFAULT '{}'::jsonb,
    unique_key text UNIQUE CHECK (length(unique_key) BETWEEN 1 AND 200),
    status text NOT NULL DEFAULT 'queued'
        CHECK (status IN ('queued', 'running', 'done', 'failed')),
    attempts integer NOT NULL DEFAULT 0 CHECK (attempts >= 0),
    sends integer NOT NULL DEFAULT 0 CHECK (sends >= 0),
    last_error text CHECK (length(last_error) <= 500),
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    sent_at timestamptz,
    started_at timestamptz,
    finished_at timestamptz
);
CREATE INDEX jobs_queued_idx ON jobs ((COALESCE(sent_at, created_at))) WHERE status = 'queued';
CREATE INDEX jobs_running_idx ON jobs (started_at) WHERE status = 'running';
CREATE INDEX jobs_failed_idx ON jobs (finished_at) WHERE status = 'failed';
";

const DOWN: &str = r"
DROP TABLE jobs;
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
