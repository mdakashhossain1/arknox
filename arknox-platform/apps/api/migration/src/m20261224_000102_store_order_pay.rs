use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// How the client chose to pay an order, so a repeated request can be told from another one
/// under the same key. Orders placed before are left without it.
const UP: &str = r"
ALTER TABLE store_orders ADD COLUMN pay varchar CHECK (pay IN ('balance', 'later'));
";

const DOWN: &str = r"
ALTER TABLE store_orders DROP COLUMN pay;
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
