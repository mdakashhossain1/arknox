use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// The staff Operations list reads one status, newest first, 25 rows a page; `done` rows
/// are kept 90 days, so the list needs an index rather than a sort of the whole status.
const UP: &str = r"
CREATE INDEX jobs_status_newest_idx ON jobs (status, created_at DESC, id DESC);
";

const DOWN: &str = r"
DROP INDEX jobs_status_newest_idx;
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
