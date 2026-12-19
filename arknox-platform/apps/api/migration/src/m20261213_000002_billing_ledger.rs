use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

const UP: &str = r"
ALTER TABLE organizations ADD COLUMN billing_email varchar;
CREATE UNIQUE INDEX idx_organizations_billing_email ON organizations (lower(billing_email))
    WHERE billing_email IS NOT NULL;

ALTER TABLE audit_logs
    ADD COLUMN balance_before bigint,
    ADD COLUMN balance_after bigint;

CREATE TABLE billing_settings (
    id smallint PRIMARY KEY CONSTRAINT billing_settings_single_row CHECK (id = 1),
    tax_rate_bp integer NOT NULL CHECK (tax_rate_bp BETWEEN 0 AND 10000),
    time_zone varchar NOT NULL DEFAULT 'Asia/Kolkata'
        CHECK ((timestamp '2000-01-01' AT TIME ZONE time_zone) IS NOT NULL),
    updated_at timestamptz NOT NULL DEFAULT now()
);
INSERT INTO billing_settings (id, tax_rate_bp) VALUES (1, 1800);

CREATE TABLE billing_profiles (
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    organization_id bigint PRIMARY KEY REFERENCES organizations (id) ON DELETE RESTRICT,
    auto_pay_hosting boolean NOT NULL DEFAULT true,
    auto_pay_projects boolean NOT NULL DEFAULT true
);

CREATE TABLE balance_entries (
    created_at timestamptz NOT NULL DEFAULT now(),
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    organization_id bigint NOT NULL
        REFERENCES billing_profiles (organization_id) ON DELETE RESTRICT,
    currency varchar NOT NULL CHECK (currency ~ '^[A-Z]{3}$'),
    seq bigint NOT NULL,
    amount bigint NOT NULL CHECK (amount <> 0),
    balance_after bigint NOT NULL CHECK (balance_after BETWEEN 0 AND 9000000000000000),
    kind varchar NOT NULL CHECK (
        kind IN ('deposit', 'extra', 'project', 'hosting', 'refund', 'adjustment', 'reversal')
    ),
    payment_id bigint,
    subject varchar,
    reason varchar,
    by_pid uuid,
    by_name varchar NOT NULL DEFAULT '',
    request_key uuid UNIQUE,
    source_key varchar UNIQUE,
    CONSTRAINT balance_entries_sequence UNIQUE (organization_id, currency, seq),
    CONSTRAINT balance_entries_direction_check CHECK (
        CASE
            WHEN kind IN ('deposit', 'extra') THEN amount > 0
            WHEN kind IN ('project', 'hosting', 'refund') THEN amount < 0
            ELSE true
        END
    ),
    CONSTRAINT balance_entries_reason_check CHECK (
        kind NOT IN ('refund', 'adjustment', 'reversal') OR coalesce(btrim(reason), '') <> ''
    )
);
CREATE UNIQUE INDEX balance_entries_payment_kind ON balance_entries (payment_id, kind)
    WHERE payment_id IS NOT NULL;
CREATE INDEX idx_balance_entries_history
    ON balance_entries (organization_id, created_at, pid);

CREATE OR REPLACE FUNCTION billing_append_only() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    RAISE EXCEPTION '% is append only', TG_TABLE_NAME;
END;
$$;

CREATE OR REPLACE FUNCTION balance_entries_number() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE
    previous_seq bigint;
    previous_balance bigint;
BEGIN
    PERFORM 1 FROM billing_profiles
        WHERE organization_id = NEW.organization_id FOR NO KEY UPDATE;
    SELECT seq, balance_after INTO previous_seq, previous_balance FROM balance_entries
        WHERE organization_id = NEW.organization_id AND currency = NEW.currency
        ORDER BY seq DESC LIMIT 1;
    NEW.seq := coalesce(previous_seq, 0) + 1;
    NEW.balance_after := coalesce(previous_balance, 0) + NEW.amount;
    RETURN NEW;
END;
$$;

CREATE TRIGGER balance_entries_number BEFORE INSERT ON balance_entries
    FOR EACH ROW EXECUTE FUNCTION balance_entries_number();
CREATE TRIGGER balance_entries_append_only BEFORE UPDATE OR DELETE ON balance_entries
    FOR EACH ROW EXECUTE FUNCTION billing_append_only();
CREATE TRIGGER balance_entries_no_truncate BEFORE TRUNCATE ON balance_entries
    FOR EACH STATEMENT EXECUTE FUNCTION billing_append_only();
";

const DOWN: &str = r"
DROP TABLE balance_entries;
DROP TABLE billing_profiles;
DROP TABLE billing_settings;
DROP FUNCTION balance_entries_number();
DROP FUNCTION billing_append_only();
ALTER TABLE audit_logs
    DROP COLUMN balance_before,
    DROP COLUMN balance_after;
DROP INDEX idx_organizations_billing_email;
ALTER TABLE organizations DROP COLUMN billing_email;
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
