use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

const UP: &str = r"
CREATE TABLE contact_messages (
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    created_at timestamptz NOT NULL DEFAULT now(),
    name varchar NOT NULL CONSTRAINT contact_messages_name CHECK (char_length(name) BETWEEN 2 AND 100),
    email varchar NOT NULL CONSTRAINT contact_messages_email CHECK (char_length(email) BETWEEN 3 AND 254),
    phone varchar NOT NULL CONSTRAINT contact_messages_phone CHECK (char_length(phone) <= 25),
    service varchar NOT NULL CONSTRAINT contact_messages_service CHECK (service IN (
        'App Development', 'Web Development', 'Source Code Purchase', 'Consultation', 'Other'
    )),
    message varchar NOT NULL CONSTRAINT contact_messages_message CHECK (char_length(message) BETWEEN 1 AND 1000),
    ip varchar CONSTRAINT contact_messages_ip CHECK (char_length(ip) <= 45),
    country char(2) CONSTRAINT contact_messages_country CHECK (country ~ '^[A-Z]{2}$'),
    status varchar NOT NULL DEFAULT 'new' CONSTRAINT contact_messages_status CHECK (status IN ('new', 'handled')),
    handled_by uuid,
    handled_at timestamptz,
    CONSTRAINT contact_messages_handled CHECK ((status = 'handled') = (handled_at IS NOT NULL))
);
CREATE INDEX contact_messages_created_idx ON contact_messages (created_at DESC, pid);
CREATE INDEX contact_messages_email_idx ON contact_messages (email, created_at);
";

const DOWN: &str = r"
DROP TABLE contact_messages;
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
