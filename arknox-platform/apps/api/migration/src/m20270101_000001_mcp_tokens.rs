use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// Tokens that let an outside AI tool write website content (`docs/specs/mcp-content.md`)
/// and the record of each call it makes. Only the SHA-256 of a token is kept.
const UP: &str = r"
CREATE TABLE IF NOT EXISTS mcp_tokens (
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    created_at timestamptz NOT NULL DEFAULT now(),
    staff_id bigint NOT NULL REFERENCES staff (id) ON DELETE CASCADE,
    name varchar NOT NULL CONSTRAINT mcp_tokens_name CHECK (char_length(name) BETWEEN 1 AND 80),
    prefix varchar NOT NULL CONSTRAINT mcp_tokens_prefix CHECK (char_length(prefix) BETWEEN 4 AND 12),
    token_hash varchar NOT NULL UNIQUE,
    scope varchar NOT NULL CONSTRAINT mcp_tokens_scope CHECK (scope IN ('read', 'draft', 'publish')),
    expires_at timestamptz NOT NULL,
    rate_limit integer NOT NULL DEFAULT 60 CONSTRAINT mcp_tokens_rate_limit CHECK (rate_limit BETWEEN 1 AND 600),
    allowed_ips jsonb NOT NULL DEFAULT '[]'::jsonb CONSTRAINT mcp_tokens_allowed_ips CHECK (jsonb_typeof(allowed_ips) = 'array'),
    last_used_at timestamptz,
    last_used_ip varchar CONSTRAINT mcp_tokens_last_used_ip CHECK (char_length(last_used_ip) <= 45),
    revoked_at timestamptz,
    revoked_by uuid
);
CREATE INDEX IF NOT EXISTS mcp_tokens_staff_idx ON mcp_tokens (staff_id, created_at DESC);

CREATE TABLE IF NOT EXISTS mcp_calls (
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    created_at timestamptz NOT NULL DEFAULT now(),
    token_id bigint NOT NULL REFERENCES mcp_tokens (id) ON DELETE CASCADE,
    tool varchar NOT NULL CONSTRAINT mcp_calls_tool CHECK (char_length(tool) <= 60),
    outcome varchar NOT NULL CONSTRAINT mcp_calls_outcome CHECK (char_length(outcome) <= 60),
    target varchar CONSTRAINT mcp_calls_target CHECK (char_length(target) <= 200),
    ip varchar CONSTRAINT mcp_calls_ip CHECK (char_length(ip) <= 45)
);
CREATE INDEX IF NOT EXISTS mcp_calls_token_idx ON mcp_calls (token_id, created_at DESC);
CREATE INDEX IF NOT EXISTS mcp_calls_recent_idx ON mcp_calls (created_at DESC, id DESC);
";

const DOWN: &str = r"
DROP TABLE IF EXISTS mcp_calls;
DROP TABLE IF EXISTS mcp_tokens;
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
