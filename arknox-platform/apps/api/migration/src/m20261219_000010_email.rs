use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

const UP: &str = r"
CREATE TABLE mail_connections (
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL UNIQUE,
    name varchar NOT NULL,
    host varchar NOT NULL,
    port integer NOT NULL CHECK (port BETWEEN 1 AND 65535),
    encryption varchar NOT NULL CHECK (encryption IN ('ssl', 'tls', 'none')),
    username varchar NOT NULL,
    password_secret bytea NOT NULL,
    password_updated_at timestamptz NOT NULL,
    last_send_at timestamptz,
    last_send_ok boolean,
    CHECK ((last_send_at IS NULL) = (last_send_ok IS NULL))
);

CREATE TABLE mail_senders (
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL UNIQUE,
    from_name varchar NOT NULL,
    from_address varchar NOT NULL,
    reply_to varchar,
    connection_id bigint NOT NULL REFERENCES mail_connections (id) ON DELETE RESTRICT,
    is_default boolean NOT NULL DEFAULT false,
    enabled boolean NOT NULL DEFAULT true,
    CHECK (enabled OR NOT is_default)
);
CREATE INDEX idx_mail_senders_connection ON mail_senders (connection_id);
CREATE UNIQUE INDEX idx_mail_senders_one_default ON mail_senders (is_default) WHERE is_default;

CREATE TABLE mail_purposes (
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    purpose varchar PRIMARY KEY
        CHECK (purpose IN ('account', 'billing', 'hosting', 'sales', 'general', 'marketing')),
    sender_id bigint NOT NULL REFERENCES mail_senders (id) ON DELETE RESTRICT
);
CREATE INDEX idx_mail_purposes_sender ON mail_purposes (sender_id);
";

const DOWN: &str = r"
DROP TABLE mail_purposes;
DROP TABLE mail_senders;
DROP TABLE mail_connections;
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
