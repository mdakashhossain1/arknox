use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// One-time codes a signed-in client asks for before a risky change to their own account,
/// such as deleting it. The code itself is made when its mail is written and only its keyed
/// hash is kept; a row without a hash is still waiting for its mail. Rows go with the
/// account.
const UP: &str = r"
CREATE TABLE account_codes (
    created_at timestamptz NOT NULL DEFAULT now(),
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    user_id bigint NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    purpose varchar NOT NULL CONSTRAINT account_codes_purpose CHECK (purpose IN ('delete_account')),
    code_hash varchar,
    attempts integer NOT NULL DEFAULT 0 CHECK (attempts >= 0),
    expires_at timestamptz,
    used_at timestamptz
);
CREATE INDEX idx_account_codes_user ON account_codes (user_id, purpose, created_at);
";

const DOWN: &str = r"
DROP TABLE account_codes;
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
