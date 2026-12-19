use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// Sending a quotation by mail and changing its view link (sales build step 10).
/// `request_key` makes a repeated send with the same `Idempotency-Key` send nothing new;
/// `mail` keeps the copy addresses, subject, message and whether the PDF was attached, so
/// the job writes the mail when it runs and a failed one can be sent again; `version` is
/// the version the mail carried.
const UP: &str = r"
ALTER TABLE quotation_activity
    ADD COLUMN request_key uuid UNIQUE,
    ADD COLUMN mail jsonb,
    ADD COLUMN version integer CHECK (version > 0),
    DROP CONSTRAINT quotation_activity_kind_check,
    ADD CONSTRAINT quotation_activity_kind_check CHECK (
        kind IN ('issued', 'email', 'opened', 'link', 'link_revoked', 'accepted', 'withdrawn')
    ),
    ADD CONSTRAINT quotation_activity_mail CHECK (
        (kind = 'email') = (email IS NOT NULL AND mail_state IS NOT NULL AND mail IS NOT NULL)
    );
";

const DOWN: &str = r"
DELETE FROM quotation_activity WHERE kind = 'link_revoked';
ALTER TABLE quotation_activity
    DROP CONSTRAINT quotation_activity_mail,
    DROP CONSTRAINT quotation_activity_kind_check,
    ADD CONSTRAINT quotation_activity_kind_check CHECK (
        kind IN ('issued', 'email', 'opened', 'link', 'accepted', 'withdrawn')
    ),
    DROP COLUMN version,
    DROP COLUMN mail,
    DROP COLUMN request_key;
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
