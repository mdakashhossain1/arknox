use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// A notice, and a mail to the client's owners and admins, when a project is created.
const UP: &str = r"
ALTER TABLE project_notices DROP CONSTRAINT project_notices_kind_check;
ALTER TABLE project_notices ADD CONSTRAINT project_notices_kind_check
    CHECK (kind IN ('amount_changed', 'payment_received', 'payment_reversed', 'project_created'));
";

const DOWN: &str = r"
DELETE FROM project_notices WHERE kind = 'project_created';
ALTER TABLE project_notices DROP CONSTRAINT project_notices_kind_check;
ALTER TABLE project_notices ADD CONSTRAINT project_notices_kind_check
    CHECK (kind IN ('amount_changed', 'payment_received', 'payment_reversed'));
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
