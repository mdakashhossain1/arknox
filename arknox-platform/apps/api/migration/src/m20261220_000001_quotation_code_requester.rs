use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// Who asked for each quotation code: the address (an IPv4 address or an IPv6 /64), so one
/// address can ask for only a few codes an hour across all quotations, and the hash of a
/// ticket handed to the asking browser, so only that browser's tries count against the code.
const UP: &str = r"
ALTER TABLE quotation_codes ADD COLUMN requested_from varchar(64);
ALTER TABLE quotation_codes ADD COLUMN ticket_hash varchar(64);
CREATE INDEX quotation_codes_requested_from ON quotation_codes (requested_from, created_at)
    WHERE requested_from IS NOT NULL;
";

const DOWN: &str = r"
DROP INDEX quotation_codes_requested_from;
ALTER TABLE quotation_codes DROP COLUMN ticket_hash;
ALTER TABLE quotation_codes DROP COLUMN requested_from;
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
