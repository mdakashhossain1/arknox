use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// Identity checks run through the verification provider, and its settings. The answer of a
/// check is sealed with the staff key; only the status and masked identifiers are plain. See
/// `docs/specs/kyc-verification.md`.
const UP: &str = r"
CREATE TABLE kyc_settings (
    id smallint PRIMARY KEY CONSTRAINT kyc_settings_single_row CHECK (id = 1),
    updated_at timestamptz NOT NULL DEFAULT now(),
    enabled boolean NOT NULL DEFAULT false,
    authkey_sealed bytea,
    authkey_updated_at timestamptz,
    daily_cap integer NOT NULL DEFAULT 50 CHECK (daily_cap BETWEEN 0 AND 10000),
    user_hourly_cap integer NOT NULL DEFAULT 3 CHECK (user_hourly_cap BETWEEN 1 AND 100),
    validity_months integer NOT NULL DEFAULT 60 CHECK (validity_months BETWEEN 12 AND 120),
    low_balance_at timestamptz,
    provider_failed_at timestamptz
);
INSERT INTO kyc_settings (id) VALUES (1);

CREATE TABLE kyc_verifications (
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    organization_id bigint NOT NULL REFERENCES organizations (id) ON DELETE RESTRICT,
    user_id bigint REFERENCES users (id) ON DELETE SET NULL,
    kind varchar NOT NULL CHECK (kind IN ('digilocker', 'gst', 'pan', 'passport',
        'driving_licence', 'voter_id', 'cin', 'pan_gstin')),
    status varchar NOT NULL DEFAULT 'pending'
        CHECK (status IN ('pending', 'verified', 'failed', 'expired', 'denied')),
    provider_ref varchar UNIQUE,
    subject_masked varchar,
    documents jsonb NOT NULL DEFAULT '[]'::jsonb CHECK (jsonb_typeof(documents) = 'array'),
    result_sealed bytea,
    link_sealed bytea,
    consent_version varchar,
    consent_at timestamptz,
    consent_ip_hash bytea,
    cost_minor bigint NOT NULL DEFAULT 0 CHECK (cost_minor >= 0),
    currency char(3) NOT NULL DEFAULT 'INR' CHECK (currency ~ '^[A-Z]{3}$'),
    error_code varchar,
    session_expires_at timestamptz,
    verified_at timestamptz,
    valid_until timestamptz,
    checked_at timestamptz,
    by_pid uuid NOT NULL,
    by_name varchar NOT NULL DEFAULT '',
    by_staff boolean NOT NULL DEFAULT false
);
CREATE INDEX idx_kyc_verifications_organization ON kyc_verifications (organization_id, created_at DESC);
CREATE INDEX idx_kyc_verifications_user ON kyc_verifications (user_id, created_at DESC);
CREATE INDEX idx_kyc_verifications_pending ON kyc_verifications (id) WHERE status = 'pending';
CREATE UNIQUE INDEX idx_kyc_one_pending_digilocker
    ON kyc_verifications (user_id) WHERE kind = 'digilocker' AND status = 'pending';
";

const DOWN: &str = r"
DROP TABLE kyc_verifications;
DROP TABLE kyc_settings;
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
