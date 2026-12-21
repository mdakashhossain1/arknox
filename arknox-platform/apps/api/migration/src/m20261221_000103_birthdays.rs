use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// An optional birthday on the client's own profile, for a short wish by mail on the day.
/// Month and day are set together; the year is optional and only kept beside them. The wish
/// can be switched off. Nothing else about the person is stored for it.
const UP: &str = r"
ALTER TABLE users
    ADD COLUMN birth_month smallint CONSTRAINT users_birth_month CHECK (birth_month BETWEEN 1 AND 12),
    ADD COLUMN birth_day smallint CONSTRAINT users_birth_day CHECK (birth_day BETWEEN 1 AND 31),
    ADD COLUMN birth_year smallint CONSTRAINT users_birth_year CHECK (birth_year BETWEEN 1900 AND 2100),
    ADD COLUMN birthday_mail boolean NOT NULL DEFAULT true,
    ADD CONSTRAINT users_birthday_whole CHECK ((birth_month IS NULL) = (birth_day IS NULL)),
    ADD CONSTRAINT users_birth_year_with_day CHECK (birth_year IS NULL OR birth_day IS NOT NULL),
    ADD CONSTRAINT users_birthday_real CHECK (
        birth_day IS NULL
        OR birth_day <= CASE WHEN birth_month = 2 THEN 29
                             WHEN birth_month IN (4, 6, 9, 11) THEN 30
                             ELSE 31 END
    );
CREATE INDEX users_birthday ON users (birth_month, birth_day) WHERE birth_month IS NOT NULL;
";

const DOWN: &str = r"
DROP INDEX users_birthday;
ALTER TABLE users
    DROP CONSTRAINT users_birthday_real,
    DROP CONSTRAINT users_birth_year_with_day,
    DROP CONSTRAINT users_birthday_whole,
    DROP COLUMN birthday_mail,
    DROP COLUMN birth_year,
    DROP COLUMN birth_day,
    DROP COLUMN birth_month;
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
