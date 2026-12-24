use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// What a person has seen of the first-time tour, and which attention items they closed.
/// Both belong to the person; a dismissal is also bound to one organization. Rows go with the
/// person or the organization, and nothing here is named from outside by a row number.
const UP: &str = r"
CREATE TABLE tour_progress (
    user_id bigint PRIMARY KEY REFERENCES users (id) ON DELETE CASCADE,
    seen_version smallint NOT NULL DEFAULT 0 CONSTRAINT tour_progress_version CHECK (seen_version >= 0),
    dismissed_at timestamptz,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE tour_steps_seen (
    user_id bigint NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    step_id text NOT NULL CONSTRAINT tour_steps_seen_step CHECK (char_length(step_id) BETWEEN 1 AND 64),
    seen_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (user_id, step_id)
);

CREATE TABLE attention_dismissals (
    user_id bigint NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    organization_id bigint NOT NULL REFERENCES organizations (id) ON DELETE CASCADE,
    key text NOT NULL CONSTRAINT attention_dismissals_key CHECK (char_length(key) BETWEEN 1 AND 100),
    until timestamptz NOT NULL,
    at_severity smallint NOT NULL,
    at_weight bigint NOT NULL DEFAULT 0,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (user_id, organization_id, key)
);
CREATE INDEX attention_dismissals_organization ON attention_dismissals (organization_id);
";

const DOWN: &str = r"
DROP TABLE attention_dismissals;
DROP TABLE tour_steps_seen;
DROP TABLE tour_progress;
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
