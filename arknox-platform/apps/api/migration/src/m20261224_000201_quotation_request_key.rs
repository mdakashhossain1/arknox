use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// The `Idempotency-Key` a new quotation was asked for with, so that the same request sent
/// twice answers the first quotation. Older rows and copies have none.
const UP: &str = "ALTER TABLE quotations ADD COLUMN request_key uuid UNIQUE;";

const DOWN: &str = "ALTER TABLE quotations DROP COLUMN request_key;";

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
