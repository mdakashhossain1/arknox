use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// Google sign-in for clients. The OAuth client is set in the admin; its secret is kept
/// encrypted with the staff keys and never read back to a page. A linked account keeps only
/// Google's stable account number (`sub`), not the Google address or profile.
const UP: &str = r"
ALTER TABLE platform_settings
    ADD COLUMN google_on boolean NOT NULL DEFAULT false,
    ADD COLUMN google_client_id varchar NOT NULL DEFAULT ''
        CONSTRAINT platform_settings_google_client_id
        CHECK (google_client_id ~ '^[A-Za-z0-9._-]{0,200}$'),
    ADD COLUMN google_client_secret bytea,
    ADD COLUMN google_client_secret_updated_at timestamptz;

CREATE TABLE google_identities (
    created_at timestamptz NOT NULL DEFAULT now(),
    id bigserial PRIMARY KEY,
    user_id bigint NOT NULL UNIQUE REFERENCES users (id) ON DELETE CASCADE,
    subject varchar NOT NULL UNIQUE
        CONSTRAINT google_identities_subject CHECK (subject ~ '^[A-Za-z0-9_-]{1,255}$'),
    last_used_at timestamptz
);
";

const DOWN: &str = r"
DROP TABLE google_identities;
ALTER TABLE platform_settings
    DROP COLUMN google_client_secret_updated_at,
    DROP COLUMN google_client_secret,
    DROP COLUMN google_client_id,
    DROP COLUMN google_on;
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
