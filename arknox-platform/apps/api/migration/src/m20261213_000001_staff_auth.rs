use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

const UP: &str = r"
CREATE TABLE staff (
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL UNIQUE,
    email varchar NOT NULL UNIQUE CHECK (email = lower(btrim(email))),
    name varchar NOT NULL,
    role varchar NOT NULL CHECK (role IN ('owner', 'support', 'finance')),
    password_hash varchar,
    password_changed_at timestamptz,
    totp_secret bytea,
    totp_pending_secret bytea,
    totp_confirmed_at timestamptz,
    totp_last_step bigint,
    failed_password_count integer NOT NULL DEFAULT 0,
    password_locked_until timestamptz,
    failed_code_count integer NOT NULL DEFAULT 0,
    code_locked_until timestamptz,
    code_lock_level integer NOT NULL DEFAULT 0,
    link_token_hash varchar UNIQUE,
    link_expires_at timestamptz,
    invited_at timestamptz NOT NULL,
    activated_at timestamptz,
    disabled_at timestamptz,
    last_sign_in_at timestamptz
);

CREATE TABLE staff_sessions (
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL UNIQUE,
    staff_id bigint NOT NULL REFERENCES staff (id) ON DELETE CASCADE,
    step varchar NOT NULL CHECK (step IN ('code', 'setup', 'ready')),
    last_seen_at timestamptz NOT NULL,
    reauth_until timestamptz,
    revoked_at timestamptz
);
CREATE INDEX idx_staff_sessions_staff ON staff_sessions (staff_id);

CREATE TABLE staff_backup_codes (
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    id bigserial PRIMARY KEY,
    staff_id bigint NOT NULL REFERENCES staff (id) ON DELETE CASCADE,
    code_hash bytea NOT NULL,
    key_id varchar NOT NULL,
    used_at timestamptz
);
CREATE INDEX idx_staff_backup_codes_staff ON staff_backup_codes (staff_id);

ALTER TABLE audit_logs
    ADD COLUMN pid uuid NOT NULL DEFAULT gen_random_uuid(),
    ADD COLUMN staff_id bigint,
    ADD COLUMN actor_pid uuid,
    ADD COLUMN actor_name varchar,
    ADD COLUMN target varchar,
    ADD COLUMN reason varchar,
    ADD COLUMN amount bigint,
    ADD COLUMN claimed bigint,
    ADD COLUMN currency varchar;
CREATE UNIQUE INDEX idx_audit_logs_pid ON audit_logs (pid);
CREATE INDEX idx_audit_logs_created ON audit_logs (created_at, pid);
CREATE INDEX idx_audit_logs_staff ON audit_logs (staff_id, created_at);

CREATE OR REPLACE FUNCTION audit_logs_append_only() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    RAISE EXCEPTION 'audit_logs is append only';
END;
$$;
CREATE TRIGGER audit_logs_append_only BEFORE UPDATE OR DELETE ON audit_logs
    FOR EACH ROW EXECUTE FUNCTION audit_logs_append_only();
CREATE TRIGGER audit_logs_no_truncate BEFORE TRUNCATE ON audit_logs
    FOR EACH STATEMENT EXECUTE FUNCTION audit_logs_append_only();
";

const DOWN: &str = r"
DROP TRIGGER audit_logs_append_only ON audit_logs;
DROP TRIGGER audit_logs_no_truncate ON audit_logs;
DROP FUNCTION audit_logs_append_only();
DROP INDEX idx_audit_logs_pid;
DROP INDEX idx_audit_logs_created;
DROP INDEX idx_audit_logs_staff;
ALTER TABLE audit_logs
    DROP COLUMN pid,
    DROP COLUMN staff_id,
    DROP COLUMN actor_pid,
    DROP COLUMN actor_name,
    DROP COLUMN target,
    DROP COLUMN reason,
    DROP COLUMN amount,
    DROP COLUMN claimed,
    DROP COLUMN currency;
DROP TABLE staff_backup_codes;
DROP TABLE staff_sessions;
DROP TABLE staff;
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
