use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// An Owner can suspend an organization: its API keys stop and no new key is made.
/// The three columns are set and cleared together; the audit log keeps the history.
const UP: &str = r"
ALTER TABLE organizations
    ADD COLUMN suspended_at timestamptz,
    ADD COLUMN suspension_reason text,
    ADD COLUMN suspended_by bigint REFERENCES staff (id),
    ADD CONSTRAINT organizations_suspension_whole CHECK (
        (suspended_at IS NULL AND suspension_reason IS NULL AND suspended_by IS NULL)
        OR (suspended_at IS NOT NULL AND suspension_reason IS NOT NULL AND suspended_by IS NOT NULL)
    );
";

const DOWN: &str = r"
ALTER TABLE organizations
    DROP CONSTRAINT organizations_suspension_whole,
    DROP COLUMN suspended_by,
    DROP COLUMN suspension_reason,
    DROP COLUMN suspended_at;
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
