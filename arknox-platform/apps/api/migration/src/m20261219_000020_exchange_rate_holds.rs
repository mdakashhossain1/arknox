use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// A published rate that moved too far from the stored one, or the first rate of a
/// currency that clients already hold. While a hold is pending, no balance in that
/// currency pays a converted bill and no new rate is stored for it; staff decide.
///
/// `day_micros` and `day_rated_at` keep the newest stored rate that was at least 23 hours
/// older than the rate that replaced it, so a jump is also measured over about a day.
const UP: &str = r"
ALTER TABLE exchange_rates
    ADD COLUMN day_micros bigint CHECK (day_micros > 0 AND day_micros <= 1000000000000000),
    ADD COLUMN day_rated_at timestamptz,
    ADD CHECK ((day_micros IS NULL) = (day_rated_at IS NULL));
CREATE TABLE exchange_rate_holds (
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL UNIQUE,
    currency varchar NOT NULL CHECK (currency ~ '^[A-Z]{3}$' AND currency <> 'USD'),
    per_usd_micros bigint NOT NULL CHECK (per_usd_micros > 0 AND per_usd_micros <= 1000000000000000),
    previous_micros bigint CHECK (previous_micros > 0 AND previous_micros <= 1000000000000000),
    source varchar NOT NULL CHECK (source <> ''),
    rated_at timestamptz NOT NULL,
    status varchar NOT NULL DEFAULT 'pending'
        CHECK (status IN ('pending', 'confirmed', 'rejected', 'superseded')),
    decided_by bigint REFERENCES staff (id) ON DELETE SET NULL,
    decided_at timestamptz,
    reason text CHECK (length(reason) <= 500),
    created_at timestamptz NOT NULL DEFAULT now(),
    CHECK ((status = 'pending') = (decided_at IS NULL)),
    CHECK (status IN ('confirmed', 'rejected') OR decided_by IS NULL),
    CHECK (status = 'rejected' OR reason IS NULL)
);
CREATE UNIQUE INDEX exchange_rate_holds_one_pending ON exchange_rate_holds (currency)
    WHERE status = 'pending';
CREATE INDEX exchange_rate_holds_created_idx ON exchange_rate_holds (created_at DESC);
";

const DOWN: &str = r"
DROP TABLE exchange_rate_holds;
ALTER TABLE exchange_rates DROP COLUMN day_micros, DROP COLUMN day_rated_at;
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
