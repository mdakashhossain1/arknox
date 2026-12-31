use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// One identity table for every sign-in provider (Google, GitHub, Claude, `ChatGPT`) and the
/// settings of the three new ones, shaped like Google's. Linked accounts keep only the
/// provider's stable account id, never an address, a profile or a token. Google's rows move
/// over unchanged; `opened_account` is true for them so unlinking stays blocked until the
/// person has another way to sign in.
const UP: &str = r"
ALTER TABLE platform_settings
    ADD COLUMN github_on boolean NOT NULL DEFAULT false,
    ADD COLUMN github_client_id varchar NOT NULL DEFAULT ''
        CONSTRAINT platform_settings_github_client_id
        CHECK (github_client_id ~ '^[A-Za-z0-9._-]{0,200}$'),
    ADD COLUMN github_client_secret bytea,
    ADD COLUMN github_client_secret_updated_at timestamptz,
    ADD COLUMN claude_on boolean NOT NULL DEFAULT false,
    ADD COLUMN claude_client_id varchar NOT NULL DEFAULT ''
        CONSTRAINT platform_settings_claude_client_id
        CHECK (claude_client_id ~ '^[A-Za-z0-9._-]{0,200}$'),
    ADD COLUMN claude_client_secret bytea,
    ADD COLUMN claude_client_secret_updated_at timestamptz,
    ADD COLUMN chatgpt_on boolean NOT NULL DEFAULT false,
    ADD COLUMN chatgpt_client_id varchar NOT NULL DEFAULT ''
        CONSTRAINT platform_settings_chatgpt_client_id
        CHECK (chatgpt_client_id ~ '^[A-Za-z0-9._-]{0,200}$'),
    ADD COLUMN chatgpt_client_secret bytea,
    ADD COLUMN chatgpt_client_secret_updated_at timestamptz;

CREATE TABLE oauth_identities (
    created_at timestamptz NOT NULL DEFAULT now(),
    id bigserial PRIMARY KEY,
    user_id bigint NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    provider varchar NOT NULL
        CONSTRAINT oauth_identities_provider
        CHECK (provider IN ('google', 'github', 'claude', 'chatgpt')),
    subject varchar NOT NULL
        CONSTRAINT oauth_identities_subject CHECK (subject ~ '^[A-Za-z0-9_.:|-]{1,255}$'),
    last_used_at timestamptz,
    opened_account boolean NOT NULL DEFAULT false,
    CONSTRAINT oauth_identities_provider_subject UNIQUE (provider, subject),
    CONSTRAINT oauth_identities_user_provider UNIQUE (user_id, provider)
);

INSERT INTO oauth_identities (created_at, user_id, provider, subject, last_used_at, opened_account)
SELECT created_at, user_id, 'google', subject, last_used_at, true FROM google_identities;

DROP TABLE google_identities;
";

const DOWN: &str = r"
CREATE TABLE google_identities (
    created_at timestamptz NOT NULL DEFAULT now(),
    id bigserial PRIMARY KEY,
    user_id bigint NOT NULL UNIQUE REFERENCES users (id) ON DELETE CASCADE,
    subject varchar NOT NULL UNIQUE
        CONSTRAINT google_identities_subject CHECK (subject ~ '^[A-Za-z0-9_-]{1,255}$'),
    last_used_at timestamptz
);
INSERT INTO google_identities (created_at, user_id, subject, last_used_at)
SELECT created_at, user_id, subject, last_used_at FROM oauth_identities
WHERE provider = 'google' AND subject ~ '^[A-Za-z0-9_-]{1,255}$';
DROP TABLE oauth_identities;
ALTER TABLE platform_settings
    DROP COLUMN chatgpt_client_secret_updated_at,
    DROP COLUMN chatgpt_client_secret,
    DROP COLUMN chatgpt_client_id,
    DROP COLUMN chatgpt_on,
    DROP COLUMN claude_client_secret_updated_at,
    DROP COLUMN claude_client_secret,
    DROP COLUMN claude_client_id,
    DROP COLUMN claude_on,
    DROP COLUMN github_client_secret_updated_at,
    DROP COLUMN github_client_secret,
    DROP COLUMN github_client_id,
    DROP COLUMN github_on;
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
