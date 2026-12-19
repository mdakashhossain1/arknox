use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

const UP: &str = r"
ALTER TABLE project_notices DROP CONSTRAINT project_notices_kind_check;
ALTER TABLE project_notices ADD CONSTRAINT project_notices_kind_check
    CHECK (kind IN ('amount_changed', 'payment_received', 'payment_reversed'));
";

const DOWN: &str = r"
DELETE FROM project_notices WHERE kind = 'payment_reversed';
ALTER TABLE project_notices DROP CONSTRAINT project_notices_kind_check;
ALTER TABLE project_notices ADD CONSTRAINT project_notices_kind_check
    CHECK (kind IN ('amount_changed', 'payment_received'));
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
