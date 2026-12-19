//! The sales service's own tables: leads and quotations. Sales keeps `project_pid` with no
//! foreign key so it can be deployed apart from billing later.

use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

const UP: &str = r"
CREATE TABLE leads (
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    title varchar NOT NULL CHECK (char_length(btrim(title)) BETWEEN 2 AND 150),
    contact_name varchar NOT NULL CHECK (char_length(btrim(contact_name)) BETWEEN 2 AND 100),
    email varchar CHECK (char_length(email) <= 254),
    phone varchar CHECK (char_length(phone) <= 40),
    country varchar CHECK (country ~ '^[A-Z]{2}$'),
    source varchar NOT NULL CHECK (source IN ('website', 'referral', 'tender', 'gem', 'other')),
    tender_ref varchar CHECK (char_length(tender_ref) <= 100),
    value bigint CHECK (value > 0),
    currency varchar CHECK (currency ~ '^[A-Z]{3}$'),
    status varchar NOT NULL DEFAULT 'new'
        CHECK (status IN ('new', 'talking', 'quoted', 'won', 'lost')),
    lost_reason varchar CHECK (char_length(lost_reason) <= 500),
    requirements_html text NOT NULL DEFAULT '' CHECK (char_length(requirements_html) <= 200000),
    organization_id bigint REFERENCES organizations (id) ON DELETE RESTRICT,
    CONSTRAINT leads_value_currency CHECK ((value IS NULL) = (currency IS NULL)),
    CONSTRAINT leads_lost_reason CHECK (
        (status = 'lost') = (coalesce(btrim(lost_reason), '') <> '')
    ),
    CONSTRAINT leads_tender_ref CHECK (tender_ref IS NULL OR source IN ('tender', 'gem'))
);
CREATE INDEX idx_leads_status ON leads (status, updated_at DESC);
CREATE INDEX idx_leads_organization ON leads (organization_id);

CREATE TABLE lead_files (
    created_at timestamptz NOT NULL DEFAULT now(),
    lead_id bigint NOT NULL REFERENCES leads (id) ON DELETE RESTRICT,
    file_id bigint NOT NULL UNIQUE REFERENCES files (id) ON DELETE RESTRICT,
    PRIMARY KEY (lead_id, file_id)
);

CREATE TABLE quotations (
    created_at timestamptz NOT NULL DEFAULT now(),
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    number integer UNIQUE CHECK (number > 0),
    organization_id bigint NOT NULL REFERENCES organizations (id) ON DELETE RESTRICT,
    lead_id bigint REFERENCES leads (id) ON DELETE RESTRICT,
    current_version integer CHECK (current_version > 0),
    sent_to varchar,
    token_hash varchar UNIQUE,
    token_sealed varchar,
    link_expires_on date,
    viewed_at timestamptz,
    last_viewed_at timestamptz,
    view_count integer NOT NULL DEFAULT 0 CHECK (view_count >= 0),
    withdrawn_at timestamptz,
    accepted_at timestamptz,
    accepted_on date,
    accepted_version integer,
    accepted_via varchar CHECK (accepted_via IN ('link', 'staff')),
    accepted_name varchar,
    accepted_designation varchar,
    accepted_method varchar,
    accepted_reference varchar,
    accepted_note varchar,
    accepted_ip varchar,
    proof_file_id bigint REFERENCES files (id) ON DELETE RESTRICT,
    project_pid uuid UNIQUE,
    CONSTRAINT quotations_token CHECK ((token_hash IS NULL) = (token_sealed IS NULL)),
    CONSTRAINT quotations_acceptance CHECK (
        (accepted_at IS NULL) = (accepted_on IS NULL)
        AND (accepted_at IS NULL) = (accepted_version IS NULL)
        AND (accepted_at IS NULL) = (accepted_via IS NULL)
    ),
    CONSTRAINT quotations_accepted_numbered CHECK (accepted_at IS NULL OR number IS NOT NULL)
);
CREATE INDEX idx_quotations_organization ON quotations (organization_id);
CREATE INDEX idx_quotations_lead ON quotations (lead_id);

CREATE TABLE quotation_versions (
    created_at timestamptz NOT NULL DEFAULT now(),
    id bigserial PRIMARY KEY,
    quotation_id bigint NOT NULL REFERENCES quotations (id) ON DELETE CASCADE,
    n integer NOT NULL CHECK (n > 0),
    revision integer NOT NULL DEFAULT 1 CHECK (revision > 0),
    title varchar NOT NULL DEFAULT '' CHECK (char_length(title) <= 150),
    currency varchar NOT NULL CHECK (currency ~ '^[A-Z]{3}$'),
    valid_until date NOT NULL,
    language varchar NOT NULL DEFAULT 'en' CHECK (language ~ '^[a-z]{2}$'),
    content jsonb NOT NULL DEFAULT '{}'::jsonb,
    tax_rate_bp integer NOT NULL CHECK (tax_rate_bp BETWEEN 0 AND 10000),
    tax_kind varchar NOT NULL CHECK (tax_kind IN ('cgst_sgst', 'igst')),
    subtotal bigint NOT NULL DEFAULT 0 CHECK (subtotal >= 0),
    discount bigint NOT NULL DEFAULT 0 CHECK (discount >= 0),
    tax bigint NOT NULL DEFAULT 0 CHECK (tax >= 0),
    total bigint NOT NULL DEFAULT 0 CHECK (total >= 0),
    snapshot jsonb,
    pdf_file_id bigint REFERENCES files (id) ON DELETE RESTRICT,
    issued_at timestamptz,
    by_pid uuid NOT NULL,
    by_name varchar NOT NULL,
    CONSTRAINT quotation_versions_number UNIQUE (quotation_id, n),
    CONSTRAINT quotation_versions_issued CHECK (
        issued_at IS NULL OR (snapshot IS NOT NULL AND pdf_file_id IS NOT NULL)
    )
);
CREATE UNIQUE INDEX quotation_versions_one_draft ON quotation_versions (quotation_id)
    WHERE issued_at IS NULL;

CREATE TABLE quotation_counter (
    id smallint PRIMARY KEY CONSTRAINT quotation_counter_single_row CHECK (id = 1),
    last integer NOT NULL CHECK (last >= 0)
);
INSERT INTO quotation_counter VALUES (1, 0);

CREATE TABLE quotation_codes (
    created_at timestamptz NOT NULL DEFAULT now(),
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    quotation_id bigint NOT NULL REFERENCES quotations (id) ON DELETE CASCADE,
    email varchar NOT NULL,
    code_hash varchar,
    attempts integer NOT NULL DEFAULT 0 CHECK (attempts >= 0),
    expires_at timestamptz,
    used_at timestamptz
);
CREATE INDEX idx_quotation_codes_quotation ON quotation_codes (quotation_id, created_at);

CREATE TABLE quotation_activity (
    created_at timestamptz NOT NULL DEFAULT now(),
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    quotation_id bigint NOT NULL REFERENCES quotations (id) ON DELETE CASCADE,
    kind varchar NOT NULL
        CHECK (kind IN ('issued', 'email', 'opened', 'link', 'accepted', 'withdrawn')),
    email varchar,
    mail_state varchar CHECK (mail_state IN ('queued', 'sent', 'failed')),
    by_name varchar NOT NULL DEFAULT ''
);
CREATE INDEX idx_quotation_activity_quotation ON quotation_activity (quotation_id, created_at);

-- An issued version is a document a client may have read: it never changes again.
CREATE OR REPLACE FUNCTION quotation_versions_keep_issued() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    IF OLD.issued_at IS NOT NULL THEN
        RAISE EXCEPTION 'an issued quotation version cannot be changed or deleted';
    END IF;
    IF TG_OP = 'DELETE' THEN
        RETURN OLD;
    END IF;
    RETURN NEW;
END;
$$;
CREATE TRIGGER quotation_versions_keep_issued BEFORE UPDATE OR DELETE ON quotation_versions
    FOR EACH ROW EXECUTE FUNCTION quotation_versions_keep_issued();
CREATE TRIGGER quotation_versions_no_truncate BEFORE TRUNCATE ON quotation_versions
    FOR EACH STATEMENT EXECUTE FUNCTION quotation_versions_keep_issued_truncate();

CREATE OR REPLACE FUNCTION quotations_keep_record() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF TG_OP = 'DELETE' THEN
        IF OLD.number IS NOT NULL THEN
            RAISE EXCEPTION 'a numbered quotation cannot be deleted';
        END IF;
        RETURN OLD;
    END IF;
    IF OLD.number IS NOT NULL AND NEW.number IS DISTINCT FROM OLD.number THEN
        RAISE EXCEPTION 'a quotation number cannot change';
    END IF;
    IF NEW.organization_id <> OLD.organization_id THEN
        RAISE EXCEPTION 'a quotation cannot move to another client';
    END IF;
    IF OLD.accepted_at IS NOT NULL AND (
        NEW.accepted_at, NEW.accepted_on, NEW.accepted_version, NEW.accepted_via,
        NEW.accepted_name, NEW.accepted_designation, NEW.accepted_method,
        NEW.accepted_reference, NEW.accepted_note, NEW.accepted_ip, NEW.proof_file_id,
        NEW.project_pid
    ) IS DISTINCT FROM (
        OLD.accepted_at, OLD.accepted_on, OLD.accepted_version, OLD.accepted_via,
        OLD.accepted_name, OLD.accepted_designation, OLD.accepted_method,
        OLD.accepted_reference, OLD.accepted_note, OLD.accepted_ip, OLD.proof_file_id,
        OLD.project_pid
    ) THEN
        RAISE EXCEPTION 'an acceptance cannot be changed';
    END IF;
    RETURN NEW;
END;
$$;
CREATE TRIGGER quotations_keep_record BEFORE UPDATE OR DELETE ON quotations
    FOR EACH ROW EXECUTE FUNCTION quotations_keep_record();
";

const DOWN: &str = r"
DROP TABLE quotation_activity;
DROP TABLE quotation_codes;
DROP TABLE quotation_counter;
DROP TABLE quotation_versions;
DROP TABLE quotations;
DROP TABLE lead_files;
DROP TABLE leads;
DROP FUNCTION quotations_keep_record();
DROP FUNCTION quotation_versions_keep_issued();
DROP FUNCTION quotation_versions_keep_issued_truncate();
";

/// Truncating would remove issued versions without running the row trigger.
const TRUNCATE_GUARD: &str = r"
CREATE OR REPLACE FUNCTION quotation_versions_keep_issued_truncate() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    IF EXISTS (SELECT 1 FROM quotation_versions WHERE issued_at IS NOT NULL) THEN
        RAISE EXCEPTION 'issued quotation versions cannot be truncated';
    END IF;
    RETURN NULL;
END;
$$;
";

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        let db = m.get_connection();
        db.execute_unprepared(TRUNCATE_GUARD).await?;
        db.execute_unprepared(UP).await?;
        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        m.get_connection().execute_unprepared(DOWN).await?;
        Ok(())
    }
}
