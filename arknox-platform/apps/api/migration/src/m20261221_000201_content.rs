use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// Website content staff manage in the admin's Content area: blog posts with categories,
/// FAQ groups and items, testimonials, portfolio items with their images, and home page
/// banners. Each row keeps its words per language in `texts` (English required, Hindi and
/// Arabic optional, never machine-translated). Images are `files` rows of kind `content`.
/// See `docs/specs/content.md`.
const UP: &str = r#"
ALTER TABLE files DROP CONSTRAINT files_kind_check;
ALTER TABLE files ADD CONSTRAINT files_kind_check CHECK (
    kind IN ('logo', 'signature', 'certificate', 'lead', 'proof', 'quotation', 'avatar', 'transfer',
             'content')
);

CREATE TABLE content_categories (
    created_at timestamptz NOT NULL DEFAULT now(),
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    slug varchar NOT NULL UNIQUE CONSTRAINT content_categories_slug CHECK (
        slug ~ '^[a-z0-9]+(-[a-z0-9]+)*$' AND char_length(slug) <= 80
    ),
    texts jsonb NOT NULL CONSTRAINT content_categories_texts CHECK (jsonb_typeof(texts) = 'object'),
    position integer NOT NULL DEFAULT 0
);

CREATE TABLE content_posts (
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    slug varchar NOT NULL UNIQUE CONSTRAINT content_posts_slug CHECK (
        slug ~ '^[a-z0-9]+(-[a-z0-9]+)*$' AND char_length(slug) <= 80
    ),
    texts jsonb NOT NULL CONSTRAINT content_posts_texts CHECK (jsonb_typeof(texts) = 'object'),
    category_id bigint REFERENCES content_categories (id) ON DELETE SET NULL,
    tags jsonb NOT NULL DEFAULT '[]' CONSTRAINT content_posts_tags CHECK (jsonb_typeof(tags) = 'array'),
    cover_file_id bigint REFERENCES files (id),
    author_name varchar NOT NULL CONSTRAINT content_posts_author CHECK (
        char_length(author_name) BETWEEN 1 AND 100
    ),
    created_by uuid NOT NULL,
    -- Published with a future time is "scheduled": public once the time has come.
    published boolean NOT NULL DEFAULT false,
    publish_at timestamptz,
    -- Set once the website has been asked to rebuild for this post going public, so a
    -- scheduled post's rebuild is asked for once (task content_due).
    announced boolean NOT NULL DEFAULT false,
    CONSTRAINT content_posts_publish_at CHECK (NOT published OR publish_at IS NOT NULL)
);
CREATE INDEX content_posts_public ON content_posts (publish_at DESC) WHERE published;
CREATE INDEX content_posts_category ON content_posts (category_id);

CREATE TABLE content_faq_groups (
    created_at timestamptz NOT NULL DEFAULT now(),
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    texts jsonb NOT NULL CONSTRAINT content_faq_groups_texts CHECK (jsonb_typeof(texts) = 'object'),
    position integer NOT NULL DEFAULT 0
);

CREATE TABLE content_faqs (
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    group_id bigint NOT NULL REFERENCES content_faq_groups (id),
    texts jsonb NOT NULL CONSTRAINT content_faqs_texts CHECK (jsonb_typeof(texts) = 'object'),
    shown boolean NOT NULL DEFAULT true,
    position integer NOT NULL DEFAULT 0
);
CREATE INDEX content_faqs_group ON content_faqs (group_id, position);

CREATE TABLE content_testimonials (
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    name varchar NOT NULL CONSTRAINT content_testimonials_name CHECK (
        char_length(name) BETWEEN 1 AND 100
    ),
    texts jsonb NOT NULL CONSTRAINT content_testimonials_texts CHECK (jsonb_typeof(texts) = 'object'),
    photo_file_id bigint REFERENCES files (id),
    rating smallint CONSTRAINT content_testimonials_rating CHECK (rating BETWEEN 1 AND 5),
    shown boolean NOT NULL DEFAULT false,
    position integer NOT NULL DEFAULT 0
);

CREATE TABLE content_portfolio (
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    slug varchar NOT NULL UNIQUE CONSTRAINT content_portfolio_slug CHECK (
        slug ~ '^[a-z0-9]+(-[a-z0-9]+)*$' AND char_length(slug) <= 80
    ),
    client varchar NOT NULL DEFAULT '' CONSTRAINT content_portfolio_client CHECK (
        char_length(client) <= 100
    ),
    link varchar CONSTRAINT content_portfolio_link CHECK (
        link ~ '^https://[^\s<>"]+$' AND char_length(link) <= 300
    ),
    tags jsonb NOT NULL DEFAULT '[]' CONSTRAINT content_portfolio_tags CHECK (jsonb_typeof(tags) = 'array'),
    texts jsonb NOT NULL CONSTRAINT content_portfolio_texts CHECK (jsonb_typeof(texts) = 'object'),
    shown boolean NOT NULL DEFAULT false,
    position integer NOT NULL DEFAULT 0
);

-- A portfolio item needs at least one image; exactly one is primary (checked on save).
CREATE TABLE content_portfolio_images (
    id bigserial PRIMARY KEY,
    portfolio_id bigint NOT NULL REFERENCES content_portfolio (id) ON DELETE CASCADE,
    file_id bigint NOT NULL REFERENCES files (id),
    position integer NOT NULL DEFAULT 0,
    is_primary boolean NOT NULL DEFAULT false,
    CONSTRAINT content_portfolio_images_once UNIQUE (portfolio_id, file_id)
);
CREATE UNIQUE INDEX content_portfolio_images_primary
    ON content_portfolio_images (portfolio_id) WHERE is_primary;

CREATE TABLE content_banners (
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    texts jsonb NOT NULL CONSTRAINT content_banners_texts CHECK (jsonb_typeof(texts) = 'object'),
    image_file_id bigint REFERENCES files (id),
    -- A page of the website ("/contact") or an https address.
    link varchar CONSTRAINT content_banners_link CHECK (
        (link ~ '^/[A-Za-z0-9/_-]*$' OR link ~ '^https://[^\s<>"]+$') AND char_length(link) <= 300
    ),
    starts_at timestamptz,
    ends_at timestamptz,
    shown boolean NOT NULL DEFAULT false,
    position integer NOT NULL DEFAULT 0,
    CONSTRAINT content_banners_dates CHECK (starts_at IS NULL OR ends_at IS NULL OR ends_at > starts_at)
);
"#;

const DOWN: &str = r"
DROP TABLE content_banners;
DROP TABLE content_portfolio_images;
DROP TABLE content_portfolio;
DROP TABLE content_testimonials;
DROP TABLE content_faqs;
DROP TABLE content_faq_groups;
DROP TABLE content_posts;
DROP TABLE content_categories;
DELETE FROM files WHERE kind = 'content';
ALTER TABLE files DROP CONSTRAINT files_kind_check;
ALTER TABLE files ADD CONSTRAINT files_kind_check CHECK (
    kind IN ('logo', 'signature', 'certificate', 'lead', 'proof', 'quotation', 'avatar', 'transfer')
);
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
