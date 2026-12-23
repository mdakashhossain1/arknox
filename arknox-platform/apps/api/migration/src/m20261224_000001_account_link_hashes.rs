use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// Client accounts keep only a hash of the token in a reset or email check link, as staff
/// links do. Links mailed before end, and the person asks for a new one. The indexes serve
/// the lookup by hash and the counts of wrong passwords and of mails asked for.
const UP: &str = r"
UPDATE users SET reset_token = NULL, email_verification_token = NULL
    WHERE reset_token IS NOT NULL OR email_verification_token IS NOT NULL;
ALTER TABLE users RENAME COLUMN reset_token TO reset_token_hash;
ALTER TABLE users RENAME COLUMN email_verification_token TO email_verification_token_hash;
CREATE UNIQUE INDEX users_reset_token_hash_key ON users (reset_token_hash);
CREATE UNIQUE INDEX users_email_verification_token_hash_key
    ON users (email_verification_token_hash);
CREATE INDEX idx_audit_logs_user ON audit_logs (user_id, action, created_at);
CREATE INDEX jobs_kind_created_idx ON jobs (kind, created_at);
";

const DOWN: &str = r"
DROP INDEX jobs_kind_created_idx;
DROP INDEX idx_audit_logs_user;
DROP INDEX users_email_verification_token_hash_key;
DROP INDEX users_reset_token_hash_key;
ALTER TABLE users RENAME COLUMN email_verification_token_hash TO email_verification_token;
ALTER TABLE users RENAME COLUMN reset_token_hash TO reset_token;
UPDATE users SET reset_token = NULL, email_verification_token = NULL;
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
