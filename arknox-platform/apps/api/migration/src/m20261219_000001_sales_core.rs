//! Platform records that sales, and later invoices, read: private files, the company's
//! own facts and certificates, a sales profile for each client, and the bank account.

use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

const UP: &str = r"
CREATE TABLE files (
    created_at timestamptz NOT NULL DEFAULT now(),
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    kind varchar NOT NULL
        CHECK (kind IN ('logo', 'signature', 'certificate', 'lead', 'proof', 'quotation')),
    storage_key varchar NOT NULL UNIQUE CHECK (storage_key ~ '^files/[0-9a-f-]{36}$'),
    name varchar NOT NULL CHECK (char_length(btrim(name)) BETWEEN 1 AND 200),
    content_type varchar NOT NULL CHECK (content_type IN (
        'application/pdf',
        'image/png',
        'image/jpeg',
        'application/vnd.openxmlformats-officedocument.wordprocessingml.document',
        'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet'
    )),
    size bigint NOT NULL CHECK (size > 0),
    sha256 varchar NOT NULL CHECK (sha256 ~ '^[0-9a-f]{64}$'),
    by_pid uuid NOT NULL,
    by_name varchar NOT NULL
);

CREATE TABLE company_profile (
    id smallint PRIMARY KEY CONSTRAINT company_profile_single_row CHECK (id = 1),
    updated_at timestamptz NOT NULL DEFAULT now(),
    legal_name varchar NOT NULL DEFAULT '' CHECK (char_length(legal_name) <= 200),
    trade_name varchar NOT NULL DEFAULT '' CHECK (char_length(trade_name) <= 200),
    business_type varchar NOT NULL DEFAULT 'proprietorship' CHECK (business_type IN (
        'proprietorship', 'partnership', 'llp', 'private_limited', 'other'
    )),
    address text NOT NULL DEFAULT '' CHECK (char_length(address) <= 500),
    city varchar NOT NULL DEFAULT '' CHECK (char_length(city) <= 100),
    region varchar NOT NULL DEFAULT '' CHECK (char_length(region) <= 100),
    postal_code varchar NOT NULL DEFAULT '' CHECK (char_length(postal_code) <= 20),
    country varchar NOT NULL DEFAULT '' CHECK (country = '' OR country ~ '^[A-Z]{2}$'),
    website varchar NOT NULL DEFAULT '' CHECK (char_length(website) <= 200),
    email varchar NOT NULL DEFAULT '' CHECK (char_length(email) <= 254),
    phone varchar NOT NULL DEFAULT '' CHECK (char_length(phone) <= 40),
    logo_file_id bigint REFERENCES files (id) ON DELETE RESTRICT,
    signature_file_id bigint REFERENCES files (id) ON DELETE RESTRICT,
    signer_name varchar NOT NULL DEFAULT '' CHECK (char_length(signer_name) <= 100),
    signer_role varchar NOT NULL DEFAULT '' CHECK (char_length(signer_role) <= 100),
    signature_on boolean NOT NULL DEFAULT false,
    default_terms text NOT NULL DEFAULT '' CHECK (char_length(default_terms) <= 100000)
);
INSERT INTO company_profile (id) VALUES (1);

CREATE TABLE certificates (
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    name varchar NOT NULL CHECK (char_length(btrim(name)) BETWEEN 1 AND 120),
    number varchar NOT NULL DEFAULT '' CHECK (char_length(number) <= 120),
    valid_from date,
    valid_until date,
    next_audit_on date,
    file_id bigint UNIQUE REFERENCES files (id) ON DELETE RESTRICT,
    on_documents boolean NOT NULL DEFAULT true,
    CONSTRAINT certificates_dates CHECK (valid_until IS NULL OR valid_from IS NULL OR valid_until >= valid_from)
);

CREATE TABLE client_profiles (
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    organization_id bigint PRIMARY KEY REFERENCES organizations (id) ON DELETE RESTRICT,
    legal_name varchar NOT NULL CHECK (char_length(btrim(legal_name)) BETWEEN 2 AND 100),
    contact_name varchar NOT NULL DEFAULT '' CHECK (char_length(contact_name) <= 100),
    phone varchar NOT NULL DEFAULT '' CHECK (char_length(phone) <= 40),
    country varchar NOT NULL DEFAULT '' CHECK (country = '' OR country ~ '^[A-Z]{2}$'),
    region varchar NOT NULL DEFAULT '' CHECK (char_length(region) <= 100),
    tax_id varchar NOT NULL DEFAULT '' CHECK (char_length(tax_id) <= 40),
    address text NOT NULL DEFAULT '' CHECK (char_length(address) <= 500)
);

CREATE TABLE bank_account (
    id smallint PRIMARY KEY CONSTRAINT bank_account_single_row CHECK (id = 1),
    updated_at timestamptz NOT NULL DEFAULT now(),
    holder varchar NOT NULL DEFAULT '' CHECK (char_length(holder) <= 100),
    bank_name varchar NOT NULL DEFAULT '' CHECK (char_length(bank_name) <= 100),
    account_number varchar NOT NULL DEFAULT '' CHECK (account_number ~ '^[0-9A-Z]{0,34}$'),
    ifsc varchar NOT NULL DEFAULT '' CHECK (ifsc ~ '^([A-Z]{4}0[0-9A-Z]{6})?$'),
    upi_id varchar NOT NULL DEFAULT '' CHECK (char_length(upi_id) <= 100),
    swift varchar NOT NULL DEFAULT '' CHECK (swift ~ '^([A-Z0-9]{8}|[A-Z0-9]{11})?$'),
    instructions text NOT NULL DEFAULT '' CHECK (char_length(instructions) <= 1000),
    transfers_on boolean NOT NULL DEFAULT false,
    on_documents boolean NOT NULL DEFAULT true
);
INSERT INTO bank_account (id) VALUES (1);

CREATE OR REPLACE FUNCTION single_row_no_delete() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    RAISE EXCEPTION '% keeps exactly one row', TG_TABLE_NAME;
END;
$$;
CREATE TRIGGER company_profile_no_delete BEFORE DELETE ON company_profile
    FOR EACH ROW EXECUTE FUNCTION single_row_no_delete();
CREATE TRIGGER bank_account_no_delete BEFORE DELETE ON bank_account
    FOR EACH ROW EXECUTE FUNCTION single_row_no_delete();
";

const DOWN: &str = r"
DROP TABLE bank_account;
DROP TABLE client_profiles;
DROP TABLE certificates;
DROP TABLE company_profile;
DROP TABLE files;
DROP FUNCTION single_row_no_delete();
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
