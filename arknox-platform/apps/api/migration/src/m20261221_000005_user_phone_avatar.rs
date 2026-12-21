use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// A client's own phone number and profile photo.
///
/// The phone belongs to the person, not to the organization (`client_profiles.phone` is the
/// organization's contact). It is stored in E.164 form with the country the person picked, so
/// the panel can show the number under the right calling code; the two are set and cleared
/// together. It is not verified. The photo is a private file only the person sees; removing
/// the file row clears it.
const UP: &str = r"
ALTER TABLE files DROP CONSTRAINT files_kind_check;
ALTER TABLE files ADD CONSTRAINT files_kind_check CHECK (
    kind IN ('logo', 'signature', 'certificate', 'lead', 'proof', 'quotation', 'avatar')
);

ALTER TABLE users
    ADD COLUMN phone varchar CONSTRAINT users_phone CHECK (phone ~ '^\+[0-9]{8,15}$'),
    ADD COLUMN phone_country varchar(2)
        CONSTRAINT users_phone_country CHECK (phone_country ~ '^[A-Z]{2}$'),
    ADD COLUMN avatar_file_id bigint REFERENCES files (id) ON DELETE SET NULL,
    ADD CONSTRAINT users_phone_with_country CHECK ((phone IS NULL) = (phone_country IS NULL));

CREATE UNIQUE INDEX users_avatar_file ON users (avatar_file_id);
";

const DOWN: &str = r"
DROP INDEX users_avatar_file;
ALTER TABLE users
    DROP CONSTRAINT users_phone_with_country,
    DROP COLUMN avatar_file_id,
    DROP COLUMN phone_country,
    DROP COLUMN phone;

DELETE FROM files WHERE kind = 'avatar';
ALTER TABLE files DROP CONSTRAINT files_kind_check;
ALTER TABLE files ADD CONSTRAINT files_kind_check CHECK (
    kind IN ('logo', 'signature', 'certificate', 'lead', 'proof', 'quotation')
);
";

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        m.get_connection().execute_unprepared(UP).await?;
        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        // Only the rows go: the photo bytes in storage are not removed on rollback, so they
        // stay until deleted from the storage bucket by hand.
        m.get_connection().execute_unprepared(DOWN).await?;
        Ok(())
    }
}
