use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// The language a client account's mail is written in: the language the person last chose in
/// the panel. Older accounts get English, the language their mail has been in so far.
const UP: &str = r"
ALTER TABLE users ADD COLUMN language varchar(2) NOT NULL DEFAULT 'en'
    CONSTRAINT users_language CHECK (language IN ('en', 'hi', 'ar'));
";

const DOWN: &str = r"
ALTER TABLE users DROP COLUMN language;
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
