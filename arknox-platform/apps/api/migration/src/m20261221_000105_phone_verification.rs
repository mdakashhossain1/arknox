use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// Checking the profile phone number with a code sent by SMS. A code remembers the number it
/// went to, so it proves only that number; changing the number clears the check.
const UP: &str = r"
ALTER TABLE users ADD COLUMN phone_verified_at timestamptz,
    ADD CONSTRAINT users_phone_verified_with_phone CHECK (phone_verified_at IS NULL OR phone IS NOT NULL);

ALTER TABLE account_codes DROP CONSTRAINT account_codes_purpose;
ALTER TABLE account_codes
    ADD CONSTRAINT account_codes_purpose CHECK (purpose IN ('delete_account', 'verify_phone')),
    ADD COLUMN target varchar CONSTRAINT account_codes_target CHECK (target ~ '^\+[0-9]{8,15}$'),
    ADD CONSTRAINT account_codes_phone_target CHECK ((purpose = 'verify_phone') = (target IS NOT NULL));
";

const DOWN: &str = r"
DELETE FROM account_codes WHERE purpose = 'verify_phone';
ALTER TABLE account_codes
    DROP CONSTRAINT account_codes_phone_target,
    DROP COLUMN target,
    DROP CONSTRAINT account_codes_purpose;
ALTER TABLE account_codes
    ADD CONSTRAINT account_codes_purpose CHECK (purpose IN ('delete_account'));
ALTER TABLE users DROP CONSTRAINT users_phone_verified_with_phone, DROP COLUMN phone_verified_at;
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
