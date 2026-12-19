use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// The newest rate per currency, as the provider published it. Converted payments
/// copy the rate, source and time, so a row here can be replaced.
const UP: &str = r"
CREATE TABLE exchange_rates (
    currency varchar PRIMARY KEY CHECK (currency ~ '^[A-Z]{3}$' AND currency <> 'USD'),
    per_usd_micros bigint NOT NULL CHECK (per_usd_micros > 0 AND per_usd_micros <= 1000000000000000),
    source varchar NOT NULL CHECK (source <> ''),
    rated_at timestamptz NOT NULL,
    fetched_at timestamptz NOT NULL DEFAULT now()
);
";

const DOWN: &str = r"
DROP TABLE exchange_rates;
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
