use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// Invitations to an organization, and the mailed code that makes another owner.
///
/// The link's token is made when the mail is written and only its hash is kept; a row
/// without a hash waits for its mail. "Send again" ends a row and writes a new one, so every
/// mail is a row and rows count for the limits. Rows go with the organization and with the
/// person who invited; the daily clean-up deletes old ones.
const UP: &str = r"
CREATE TABLE organization_invitations (
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL UNIQUE DEFAULT gen_random_uuid(),
    organization_id bigint NOT NULL REFERENCES organizations (id) ON DELETE CASCADE,
    invited_by bigint NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    email varchar NOT NULL CHECK (email = lower(email)),
    role varchar NOT NULL CHECK (role IN ('admin', 'member')),
    token_hash varchar UNIQUE,
    ends_at timestamptz NOT NULL,
    accepted_at timestamptz,
    cancelled_at timestamptz,
    created_at timestamptz NOT NULL DEFAULT now(),
    CHECK (accepted_at IS NULL OR cancelled_at IS NULL)
);
CREATE INDEX organization_invitations_organization_idx
    ON organization_invitations (organization_id, created_at);
CREATE INDEX organization_invitations_inviter_idx
    ON organization_invitations (invited_by, created_at);
CREATE INDEX organization_invitations_email_idx
    ON organization_invitations (email, created_at);
ALTER TABLE account_codes
    DROP CONSTRAINT account_codes_purpose,
    DROP CONSTRAINT account_codes_target,
    DROP CONSTRAINT account_codes_phone_target;
ALTER TABLE account_codes
    ADD CONSTRAINT account_codes_purpose
        CHECK (purpose IN ('delete_account', 'verify_phone', 'make_owner')),
    ADD CONSTRAINT account_codes_target CHECK (CASE purpose
        WHEN 'verify_phone' THEN target IS NOT NULL AND target ~ '^\+[0-9]{8,15}$'
        WHEN 'make_owner' THEN target IS NOT NULL AND target ~ '^[0-9a-f-]{36}:[0-9a-f-]{36}$'
        ELSE target IS NULL END);
";

const DOWN: &str = r"
DROP TABLE organization_invitations;
DELETE FROM account_codes WHERE purpose = 'make_owner';
ALTER TABLE account_codes
    DROP CONSTRAINT account_codes_purpose,
    DROP CONSTRAINT account_codes_target;
ALTER TABLE account_codes
    ADD CONSTRAINT account_codes_purpose CHECK (purpose IN ('delete_account', 'verify_phone')),
    ADD CONSTRAINT account_codes_target CHECK (target ~ '^\+[0-9]{8,15}$'),
    ADD CONSTRAINT account_codes_phone_target CHECK ((purpose = 'verify_phone') = (target IS NOT NULL));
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
