use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// The store of digital products (`docs/specs/store.md`). An order is paid through billing:
/// it owns one project with one instalment, so it is paid like any bill. Product files are
/// private; a client downloads them through short-lived single-use links, counted per file.
const UP: &str = r"
ALTER TABLE files DROP CONSTRAINT files_kind_check;
ALTER TABLE files ADD CONSTRAINT files_kind_check CHECK (
    kind IN ('logo', 'signature', 'certificate', 'lead', 'proof', 'quotation', 'avatar', 'transfer',
             'content', 'product_image', 'product_file')
);
ALTER TABLE files DROP CONSTRAINT files_content_type_check;
ALTER TABLE files ADD CONSTRAINT files_content_type_check CHECK (content_type IN (
    'application/pdf',
    'image/png',
    'image/jpeg',
    'application/vnd.openxmlformats-officedocument.wordprocessingml.document',
    'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet',
    'application/zip'
));

CREATE TABLE store_categories (
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    slug varchar NOT NULL UNIQUE CHECK (slug ~ '^[a-z0-9]+(-[a-z0-9]+)*$' AND char_length(slug) <= 80),
    name_en varchar NOT NULL CHECK (char_length(btrim(name_en)) BETWEEN 2 AND 80),
    name_hi varchar CHECK (char_length(btrim(name_hi)) BETWEEN 1 AND 80),
    name_ar varchar CHECK (char_length(btrim(name_ar)) BETWEEN 1 AND 80),
    position integer NOT NULL DEFAULT 0
);

CREATE TABLE store_products (
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    slug varchar NOT NULL UNIQUE CHECK (slug ~ '^[a-z0-9]+(-[a-z0-9]+)*$' AND char_length(slug) <= 80),
    category_id bigint REFERENCES store_categories (id) ON DELETE SET NULL,
    title_en varchar NOT NULL CHECK (char_length(btrim(title_en)) BETWEEN 2 AND 150),
    title_hi varchar CHECK (char_length(btrim(title_hi)) BETWEEN 1 AND 150),
    title_ar varchar CHECK (char_length(btrim(title_ar)) BETWEEN 1 AND 150),
    summary_en varchar NOT NULL DEFAULT '' CHECK (char_length(summary_en) <= 300),
    summary_hi varchar CHECK (char_length(summary_hi) <= 300),
    summary_ar varchar CHECK (char_length(summary_ar) <= 300),
    description_en text NOT NULL DEFAULT '' CHECK (char_length(description_en) <= 100000),
    description_hi text CHECK (char_length(description_hi) <= 100000),
    description_ar text CHECK (char_length(description_ar) <= 100000),
    currency char(3) NOT NULL CHECK (currency ~ '^[A-Z]{3}$'),
    price bigint NOT NULL CHECK (price > 0 AND price <= 10000000000000),
    status varchar NOT NULL DEFAULT 'inactive' CHECK (status IN ('active', 'inactive')),
    download_limit smallint NOT NULL DEFAULT 5 CHECK (download_limit BETWEEN 1 AND 100),
    download_days smallint NOT NULL DEFAULT 30 CHECK (download_days BETWEEN 1 AND 3650),
    by_pid uuid NOT NULL,
    by_name varchar NOT NULL DEFAULT ''
);
CREATE INDEX idx_store_products_status ON store_products (status, category_id);

CREATE TABLE store_product_images (
    created_at timestamptz NOT NULL DEFAULT now(),
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    product_id bigint NOT NULL REFERENCES store_products (id) ON DELETE CASCADE,
    file_id bigint NOT NULL UNIQUE REFERENCES files (id) ON DELETE RESTRICT,
    position integer NOT NULL DEFAULT 0
);
CREATE INDEX idx_store_product_images_product ON store_product_images (product_id, position);

CREATE TABLE store_product_files (
    created_at timestamptz NOT NULL DEFAULT now(),
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    product_id bigint NOT NULL REFERENCES store_products (id) ON DELETE RESTRICT,
    file_id bigint NOT NULL UNIQUE REFERENCES files (id) ON DELETE RESTRICT,
    position integer NOT NULL DEFAULT 0,
    removed_at timestamptz
);
CREATE INDEX idx_store_product_files_product ON store_product_files (product_id, position);

CREATE TABLE store_orders (
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    number varchar NOT NULL UNIQUE CHECK (number ~ '^SO-[0-9]{5,}$'),
    organization_id bigint NOT NULL REFERENCES organizations (id) ON DELETE RESTRICT,
    project_id bigint NOT NULL UNIQUE REFERENCES projects (id) ON DELETE RESTRICT,
    instalment_id bigint NOT NULL UNIQUE REFERENCES instalments (id) ON DELETE RESTRICT,
    currency char(3) NOT NULL CHECK (currency ~ '^[A-Z]{3}$'),
    subtotal bigint NOT NULL CHECK (subtotal > 0),
    status varchar NOT NULL DEFAULT 'open' CHECK (status IN ('open', 'cancelled', 'refunded')),
    status_note varchar CHECK (char_length(status_note) <= 500),
    request_key uuid NOT NULL UNIQUE,
    by_user_pid uuid NOT NULL,
    by_name varchar NOT NULL DEFAULT ''
);
CREATE INDEX idx_store_orders_organization ON store_orders (organization_id, created_at DESC);
-- Owned by the column, so it goes with the table.
CREATE SEQUENCE store_order_number OWNED BY store_orders.number;

CREATE TABLE store_order_items (
    created_at timestamptz NOT NULL DEFAULT now(),
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    order_id bigint NOT NULL REFERENCES store_orders (id) ON DELETE RESTRICT,
    product_id bigint NOT NULL REFERENCES store_products (id) ON DELETE RESTRICT,
    title varchar NOT NULL,
    price bigint NOT NULL CHECK (price > 0),
    download_limit smallint NOT NULL,
    download_days smallint NOT NULL,
    CONSTRAINT store_order_items_once UNIQUE (order_id, product_id)
);

CREATE TABLE store_download_links (
    created_at timestamptz NOT NULL DEFAULT now(),
    id bigserial PRIMARY KEY,
    token_hash varchar NOT NULL UNIQUE CHECK (token_hash ~ '^[0-9a-f]{64}$'),
    item_id bigint NOT NULL REFERENCES store_order_items (id) ON DELETE CASCADE,
    product_file_id bigint NOT NULL REFERENCES store_product_files (id) ON DELETE CASCADE,
    user_id bigint NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    expires_at timestamptz NOT NULL,
    used_at timestamptz
);

CREATE TABLE store_downloads (
    created_at timestamptz NOT NULL DEFAULT now(),
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    item_id bigint NOT NULL REFERENCES store_order_items (id) ON DELETE RESTRICT,
    product_file_id bigint NOT NULL REFERENCES store_product_files (id) ON DELETE RESTRICT,
    by_user_pid uuid,
    by_staff_pid uuid,
    by_name varchar NOT NULL DEFAULT '',
    ip varchar,
    CONSTRAINT store_downloads_by CHECK ((by_user_pid IS NULL) <> (by_staff_pid IS NULL))
);
CREATE INDEX idx_store_downloads_item ON store_downloads (item_id, product_file_id);
CREATE TRIGGER store_downloads_no_update BEFORE UPDATE ON store_downloads
    FOR EACH ROW EXECUTE FUNCTION billing_append_only();
CREATE TRIGGER store_downloads_no_delete BEFORE DELETE ON store_downloads
    FOR EACH ROW EXECUTE FUNCTION billing_append_only();
";

const DOWN: &str = r"
DROP TABLE store_downloads;
DROP TABLE store_download_links;
DROP TABLE store_order_items;
DROP TABLE store_orders;
DROP TABLE store_product_files;
DROP TABLE store_product_images;
DROP TABLE store_products;
DROP TABLE store_categories;
DELETE FROM files WHERE kind IN ('product_image', 'product_file');
ALTER TABLE files DROP CONSTRAINT files_content_type_check;
ALTER TABLE files ADD CONSTRAINT files_content_type_check CHECK (content_type IN (
    'application/pdf',
    'image/png',
    'image/jpeg',
    'application/vnd.openxmlformats-officedocument.wordprocessingml.document',
    'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet'
));
ALTER TABLE files DROP CONSTRAINT files_kind_check;
ALTER TABLE files ADD CONSTRAINT files_kind_check CHECK (
    kind IN ('logo', 'signature', 'certificate', 'lead', 'proof', 'quotation', 'avatar', 'transfer',
             'content')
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
