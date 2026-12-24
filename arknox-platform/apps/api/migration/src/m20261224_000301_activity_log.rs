use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// The activity log (`docs/specs/activity-log.md`): light events (layer 2), their monthly
/// archives (layer 3) and the settings, with what recognises a sign-in from a new device or
/// country. `audit_logs` (layer 1) and its triggers are not touched.
const UP: &str = r"
CREATE TABLE activity_events (
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    created_at timestamptz NOT NULL DEFAULT now(),
    last_at timestamptz NOT NULL DEFAULT now(),
    event varchar NOT NULL CONSTRAINT activity_events_event CHECK (event IN (
        'bank_details_viewed', 'data_exported', 'receipt_downloaded', 'file_downloaded',
        'client_data_viewed', 'sign_in_new_device', 'sign_in_new_country',
        'sign_in_failed_repeated', 'code_failed_repeated', 'access_denied_repeated'
    )),
    count integer NOT NULL DEFAULT 1 CONSTRAINT activity_events_count CHECK (count > 0),
    actor_kind varchar NOT NULL
        CONSTRAINT activity_events_actor_kind CHECK (actor_kind IN ('staff', 'customer')),
    actor_pid uuid NOT NULL,
    organization_pid uuid,
    subject_pid uuid,
    network varchar CONSTRAINT activity_events_network CHECK (
        network ~ '^([0-9]{1,3}[.]){3}0/24$' OR network ~ '^[0-9a-f:]{2,20}/48$'
    ),
    country char(2) CONSTRAINT activity_events_country CHECK (country ~ '^[A-Z]{2}$'),
    device varchar CONSTRAINT activity_events_device CHECK (device ~ '^[a-z]{1,10}/[a-z]{1,10}$'),
    over_limit boolean NOT NULL DEFAULT false,
    CONSTRAINT activity_events_over_limit CHECK (
        NOT over_limit OR (organization_pid IS NULL AND subject_pid IS NULL
            AND network IS NULL AND country IS NULL AND device IS NULL)
    )
);
CREATE INDEX activity_events_created_idx ON activity_events (created_at, pid);
CREATE INDEX activity_events_actor_idx ON activity_events (actor_pid, created_at);

CREATE OR REPLACE FUNCTION activity_events_keep_recent() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF OLD.created_at > now() - interval '30 days' THEN
        RAISE EXCEPTION 'activity_events of the last 30 days are kept';
    END IF;
    RETURN OLD;
END $$;
CREATE TRIGGER activity_events_keep_recent BEFORE DELETE ON activity_events
    FOR EACH ROW EXECUTE FUNCTION activity_events_keep_recent();

CREATE TABLE activity_attempts (
    actor_pid uuid NOT NULL,
    event varchar NOT NULL,
    started_at timestamptz NOT NULL DEFAULT now(),
    count integer NOT NULL DEFAULT 1,
    PRIMARY KEY (actor_pid, event)
);

CREATE TABLE activity_write_failures (
    day date NOT NULL,
    event varchar NOT NULL,
    count integer NOT NULL DEFAULT 1,
    last_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (day, event)
);

CREATE TABLE activity_settings (
    id smallint PRIMARY KEY CONSTRAINT activity_settings_single_row CHECK (id = 1),
    updated_at timestamptz NOT NULL DEFAULT now(),
    keep_days integer NOT NULL DEFAULT 90
        CONSTRAINT activity_settings_keep_days CHECK (keep_days BETWEEN 30 AND 365),
    archive_keep_months integer
        CONSTRAINT activity_settings_archive_months CHECK (archive_keep_months BETWEEN 3 AND 120),
    audit_keep_years integer
        CONSTRAINT activity_settings_audit_years CHECK (audit_keep_years BETWEEN 1 AND 50)
);
INSERT INTO activity_settings (id) VALUES (1);

CREATE TABLE activity_archives (
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    month date NOT NULL UNIQUE
        CONSTRAINT activity_archives_month CHECK (extract(day FROM month) = 1),
    status varchar NOT NULL DEFAULT 'running' CONSTRAINT activity_archives_status CHECK (
        status IN ('running', 'copy_only', 'ready', 'failed', 'deleting', 'delete_incomplete',
            'deleted')
    ),
    version integer NOT NULL DEFAULT 0,
    oldest_file integer NOT NULL DEFAULT 1,
    size bigint,
    sha256 varchar,
    row_count bigint,
    first_at timestamptz,
    last_at timestamptz,
    stored_at timestamptz,
    rows_removed_at timestamptz,
    delete_by bigint REFERENCES staff (id) ON DELETE SET NULL,
    deleted_at timestamptz,
    CONSTRAINT activity_archives_stored CHECK (
        status NOT IN ('copy_only', 'ready') OR (version > 0 AND size > 0
            AND sha256 IS NOT NULL AND row_count > 0 AND first_at IS NOT NULL
            AND last_at IS NOT NULL AND stored_at IS NOT NULL)
    ),
    CONSTRAINT activity_archives_removed CHECK (
        rows_removed_at IS NULL OR status NOT IN ('running', 'copy_only', 'failed')
    )
);

CREATE TABLE activity_download_links (
    id bigserial PRIMARY KEY,
    created_at timestamptz NOT NULL DEFAULT now(),
    token_hash varchar NOT NULL UNIQUE,
    archive_id bigint NOT NULL REFERENCES activity_archives (id) ON DELETE CASCADE,
    staff_id bigint NOT NULL REFERENCES staff (id) ON DELETE CASCADE,
    expires_at timestamptz NOT NULL,
    used_at timestamptz
);

CREATE TABLE known_sign_ins (
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    created_at timestamptz NOT NULL DEFAULT now(),
    last_seen_at timestamptz NOT NULL DEFAULT now(),
    person_pid uuid NOT NULL,
    kind varchar NOT NULL
        CONSTRAINT known_sign_ins_kind CHECK (kind IN ('device', 'country')),
    value varchar NOT NULL,
    UNIQUE (person_pid, kind, value)
);

CREATE TABLE client_sign_ins (
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    created_at timestamptz NOT NULL DEFAULT now(),
    user_id bigint NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    country char(2),
    device varchar
);
CREATE INDEX client_sign_ins_user_idx ON client_sign_ins (user_id, created_at DESC);
";

const DOWN: &str = r"
DROP TABLE client_sign_ins;
DROP TABLE known_sign_ins;
DROP TABLE activity_download_links;
DROP TABLE activity_archives;
DROP TABLE activity_settings;
DROP TABLE activity_write_failures;
DROP TABLE activity_attempts;
DROP TABLE activity_events;
DROP FUNCTION activity_events_keep_recent();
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
