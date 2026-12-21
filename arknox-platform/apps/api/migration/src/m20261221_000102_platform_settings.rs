use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// Platform settings staff change in Settings > General and Sign-in methods: maintenance
/// mode with its text per language, the public social links, and the Cloudflare Turnstile
/// bot check. The Turnstile secret is kept encrypted with the staff keys and never read back
/// to a page.
const UP: &str = r#"
CREATE TABLE platform_settings (
    id smallint PRIMARY KEY CONSTRAINT platform_settings_single_row CHECK (id = 1),
    updated_at timestamptz NOT NULL DEFAULT now(),
    maintenance_on boolean NOT NULL DEFAULT false,
    maintenance_text jsonb NOT NULL DEFAULT '{}'
        CONSTRAINT platform_settings_maintenance_text CHECK (jsonb_typeof(maintenance_text) = 'object'),
    bot_check_required boolean NOT NULL DEFAULT false,
    bot_check_site_key varchar NOT NULL DEFAULT ''
        CONSTRAINT platform_settings_site_key CHECK (bot_check_site_key ~ '^[A-Za-z0-9_-]{0,100}$'),
    bot_check_secret bytea,
    bot_check_secret_updated_at timestamptz
);
INSERT INTO platform_settings (id) VALUES (1);

CREATE TABLE social_links (
    created_at timestamptz NOT NULL DEFAULT now(),
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    platform varchar NOT NULL CONSTRAINT social_links_platform CHECK (
        platform IN ('facebook', 'instagram', 'x', 'linkedin', 'youtube', 'github', 'whatsapp')
    ),
    url varchar NOT NULL CONSTRAINT social_links_url CHECK (
        url ~ '^https://[^\s<>"]+$' AND char_length(url) <= 300
    ),
    active boolean NOT NULL DEFAULT true
);
"#;

const DOWN: &str = r"
DROP TABLE social_links;
DROP TABLE platform_settings;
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
