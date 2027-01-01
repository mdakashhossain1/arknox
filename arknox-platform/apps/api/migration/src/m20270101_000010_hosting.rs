use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// Hosted sites that run the Arknox monitor, and one bill per site and finished month. The
/// monitor keeps the invoice; a bill here is the instalment of the site's project that
/// collects it, so it is paid like any instalment. See `docs/specs/hosting.md`.
const UP: &str = r"
CREATE TABLE hosting_sites (
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    organization_id bigint NOT NULL REFERENCES organizations (id) ON DELETE RESTRICT,
    name varchar NOT NULL CHECK (char_length(name) BETWEEN 2 AND 150),
    monitor_url varchar NOT NULL CHECK (char_length(monitor_url) BETWEEN 9 AND 500
        AND monitor_url LIKE 'https://%'),
    secret_sealed bytea NOT NULL,
    currency char(3) NOT NULL CHECK (currency ~ '^[A-Z]{3}$'),
    status varchar NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'paused')),
    billing_from date NOT NULL CHECK (extract(day FROM billing_from) = 1),
    project_id bigint UNIQUE REFERENCES projects (id) ON DELETE RESTRICT,
    health jsonb,
    usage jsonb,
    invoices jsonb,
    cached_at timestamptz,
    cache_failed_at timestamptz,
    mismatches jsonb NOT NULL DEFAULT '[]'::jsonb CHECK (jsonb_typeof(mismatches) = 'array'),
    reconciled_at timestamptz,
    by_pid uuid NOT NULL,
    by_name varchar NOT NULL DEFAULT '',
    CONSTRAINT hosting_sites_one_url_per_client UNIQUE (organization_id, monitor_url)
);
CREATE INDEX idx_hosting_sites_organization ON hosting_sites (organization_id);
CREATE INDEX idx_hosting_sites_active ON hosting_sites (id) WHERE status = 'active';

CREATE TABLE hosting_bills (
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    site_id bigint NOT NULL REFERENCES hosting_sites (id) ON DELETE RESTRICT,
    year smallint NOT NULL CHECK (year BETWEEN 2000 AND 2200),
    month smallint NOT NULL CHECK (month BETWEEN 1 AND 12),
    usd_minor bigint NOT NULL CHECK (usd_minor > 0 AND usd_minor <= 10000000000000),
    currency char(3) NOT NULL CHECK (currency ~ '^[A-Z]{3}$'),
    rate_micros bigint NOT NULL CHECK (rate_micros > 0),
    rate_source varchar NOT NULL,
    rated_at timestamptz NOT NULL,
    amount bigint NOT NULL CHECK (amount > 0 AND amount <= 10000000000000),
    tax_rate_bp integer NOT NULL CHECK (tax_rate_bp BETWEEN 0 AND 10000),
    instalment_id bigint NOT NULL UNIQUE REFERENCES instalments (id) ON DELETE RESTRICT,
    remote_paid_at timestamptz,
    mismatch varchar CHECK (mismatch IN ('paid_here_unpaid_there', 'paid_there_unpaid_here')),
    CONSTRAINT hosting_bills_one_per_month UNIQUE (site_id, year, month)
);
CREATE INDEX idx_hosting_bills_unsent ON hosting_bills (site_id) WHERE remote_paid_at IS NULL;
";

const DOWN: &str = r"
DROP TABLE hosting_bills;
DROP TABLE hosting_sites;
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
