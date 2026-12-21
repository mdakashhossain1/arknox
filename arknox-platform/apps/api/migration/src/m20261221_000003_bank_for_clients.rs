use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// Whether clients see the bank account in their pay dialogs and on their balance page.
/// Kept apart from `transfers_on`, which waits for clients to report a transfer themselves.
const UP: &str = r"
ALTER TABLE bank_account ADD COLUMN show_to_clients boolean NOT NULL DEFAULT false;
";

const DOWN: &str = r"
ALTER TABLE bank_account DROP COLUMN show_to_clients;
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
