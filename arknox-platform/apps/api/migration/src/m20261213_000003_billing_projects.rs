use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

const UP: &str = r"
CREATE TABLE projects (
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    organization_id bigint NOT NULL REFERENCES organizations (id) ON DELETE RESTRICT,
    name varchar NOT NULL
        CHECK (char_length(btrim(name)) >= 2 AND char_length(name) <= 150),
    description text NOT NULL DEFAULT '',
    currency varchar NOT NULL CHECK (currency ~ '^[A-Z]{3}$'),
    initial_amount bigint NOT NULL CHECK (initial_amount > 0),
    tax_rate_bp integer NOT NULL CHECK (tax_rate_bp BETWEEN 0 AND 10000),
    status varchar NOT NULL CHECK (status IN ('ongoing', 'on_hold', 'completed')),
    request_key uuid NOT NULL UNIQUE,
    by_pid uuid NOT NULL,
    by_name varchar NOT NULL,
    CONSTRAINT projects_id_currency UNIQUE (id, currency)
);
CREATE INDEX idx_projects_organization ON projects (organization_id);

CREATE TABLE project_changes (
    created_at timestamptz NOT NULL DEFAULT now(),
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    project_id bigint NOT NULL REFERENCES projects (id) ON DELETE RESTRICT,
    delta bigint NOT NULL CHECK (delta <> 0),
    reason varchar NOT NULL
        CHECK (char_length(btrim(reason)) >= 3 AND char_length(reason) <= 500),
    request_key uuid NOT NULL UNIQUE,
    by_pid uuid NOT NULL,
    by_name varchar NOT NULL
);
CREATE INDEX idx_project_changes_project ON project_changes (project_id);

CREATE TABLE instalments (
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    project_id bigint NOT NULL REFERENCES projects (id) ON DELETE RESTRICT,
    title varchar NOT NULL
        CHECK (char_length(btrim(title)) >= 1 AND char_length(title) <= 120),
    amount bigint NOT NULL CHECK (amount > 0),
    due_on date,
    removed_at timestamptz,
    request_key uuid UNIQUE,
    held_at timestamptz,
    unscheduled boolean NOT NULL DEFAULT false,
    CONSTRAINT instalments_id_project UNIQUE (id, project_id)
);
CREATE INDEX idx_instalments_project ON instalments (project_id);
CREATE INDEX idx_instalments_due ON instalments (due_on) WHERE removed_at IS NULL;

CREATE TABLE project_payments (
    created_at timestamptz NOT NULL DEFAULT now(),
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    number bigint NOT NULL UNIQUE,
    project_id bigint NOT NULL,
    currency varchar NOT NULL,
    amount bigint NOT NULL,
    tax bigint NOT NULL,
    tax_rate_bp integer NOT NULL CHECK (tax_rate_bp BETWEEN 0 AND 10000),
    method varchar NOT NULL CHECK (method <> ''),
    reference varchar,
    paid_on date NOT NULL,
    charged_currency varchar CHECK (charged_currency ~ '^[A-Z]{3}$'),
    charged_amount bigint,
    fx_rate numeric CHECK (fx_rate > 0),
    fx_source varchar,
    fx_at timestamptz,
    by_pid uuid,
    by_name varchar NOT NULL DEFAULT '',
    request_key uuid UNIQUE,
    source_key varchar UNIQUE,
    reverses_id bigint UNIQUE,
    reason varchar,
    CONSTRAINT project_payments_id_project UNIQUE (id, project_id),
    FOREIGN KEY (project_id, currency)
        REFERENCES projects (id, currency) ON DELETE RESTRICT,
    FOREIGN KEY (reverses_id, project_id)
        REFERENCES project_payments (id, project_id) ON DELETE RESTRICT,
    CONSTRAINT project_payments_direction_check CHECK (
        CASE
            WHEN reverses_id IS NULL THEN amount > 0 AND tax >= 0
            ELSE amount < 0 AND tax <= 0 AND coalesce(btrim(reason), '') <> ''
        END
    ),
    CONSTRAINT project_payments_charged_check CHECK (
        num_nonnulls(charged_currency, charged_amount, fx_rate, fx_source, fx_at) IN (0, 5)
        AND (charged_amount IS NULL OR sign(charged_amount) = sign(amount))
    )
);
CREATE INDEX idx_project_payments_project ON project_payments (project_id, created_at);

ALTER TABLE balance_entries
    ADD CONSTRAINT balance_entries_payment FOREIGN KEY (payment_id)
    REFERENCES project_payments (id) ON DELETE RESTRICT;

-- A payment number must not tell a row id, so it has a counter of its own and row ids
-- start at a point no two installations share.
CREATE TABLE payment_counter (
    id smallint PRIMARY KEY CHECK (id = 1),
    last_number bigint NOT NULL
);
INSERT INTO payment_counter VALUES (1, 0);
SELECT setval(
    pg_get_serial_sequence('project_payments', 'id'),
    1000000 + floor(random() * 1000000000)::bigint
);

CREATE TABLE payment_allocations (
    created_at timestamptz NOT NULL DEFAULT now(),
    id bigserial PRIMARY KEY,
    payment_id bigint NOT NULL,
    instalment_id bigint NOT NULL,
    project_id bigint NOT NULL,
    amount bigint NOT NULL CHECK (amount <> 0),
    tax bigint NOT NULL,
    CONSTRAINT payment_allocations_payment_instalment UNIQUE (payment_id, instalment_id),
    FOREIGN KEY (payment_id, project_id)
        REFERENCES project_payments (id, project_id) ON DELETE RESTRICT,
    FOREIGN KEY (instalment_id, project_id)
        REFERENCES instalments (id, project_id) ON DELETE RESTRICT,
    CONSTRAINT payment_allocations_tax_check CHECK (tax = 0 OR sign(tax) = sign(amount))
);
CREATE INDEX idx_payment_allocations_instalment ON payment_allocations (instalment_id);

CREATE TABLE bank_references (
    created_at timestamptz NOT NULL DEFAULT now(),
    reference_key varchar PRIMARY KEY
        CHECK (reference_key ~ '^[^[:space:]-]+$' AND reference_key = upper(reference_key)),
    payment_id bigint REFERENCES project_payments (id) ON DELETE RESTRICT
);
CREATE INDEX idx_bank_references_payment ON bank_references (payment_id);

CREATE TABLE project_notices (
    created_at timestamptz NOT NULL DEFAULT now(),
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    project_id bigint NOT NULL REFERENCES projects (id) ON DELETE RESTRICT,
    kind varchar NOT NULL CHECK (kind IN ('amount_changed', 'payment_received')),
    amount bigint,
    from_amount bigint,
    to_amount bigint,
    method varchar,
    read_at timestamptz
);
CREATE INDEX idx_project_notices_project ON project_notices (project_id, created_at);

CREATE VIEW project_totals AS
SELECT
    p.id AS project_id,
    p.initial_amount + coalesce(
        (SELECT sum(c.delta) FROM project_changes c WHERE c.project_id = p.id), 0
    )::bigint AS total,
    s.paid,
    s.scheduled,
    s.overdue,
    s.next_due
FROM projects p
CROSS JOIN billing_settings b
CROSS JOIN LATERAL (
    SELECT
        coalesce(sum(i.covered), 0)::bigint AS paid,
        coalesce(sum(i.amount) FILTER (WHERE i.removed_at IS NULL), 0)::bigint AS scheduled,
        coalesce(
            sum(i.amount - i.covered) FILTER (
                WHERE i.removed_at IS NULL
                    AND i.due_on < (now() AT TIME ZONE b.time_zone)::date
            ), 0
        )::bigint AS overdue,
        min(i.due_on) FILTER (WHERE i.removed_at IS NULL AND i.covered < i.amount) AS next_due
    FROM (
        SELECT
            n.amount,
            n.due_on,
            n.removed_at,
            coalesce(
                (SELECT sum(a.amount) FROM payment_allocations a WHERE a.instalment_id = n.id), 0
            ) AS covered
        FROM instalments n
        WHERE n.project_id = p.id
    ) i
) s;

-- A repeatable read snapshot would still be stale after waiting for a row lock.
CREATE OR REPLACE FUNCTION billing_refuse_stale_snapshot() RETURNS void LANGUAGE plpgsql AS $$
BEGIN
    IF current_setting('transaction_isolation') = 'repeatable read' THEN
        RAISE EXCEPTION 'money cannot be written under repeatable read';
    END IF;
END;
$$;

CREATE OR REPLACE FUNCTION billing_no_delete() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    RAISE EXCEPTION '% cannot be deleted', TG_TABLE_NAME;
END;
$$;

CREATE OR REPLACE FUNCTION projects_fixed_terms() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF (NEW.organization_id, NEW.currency, NEW.initial_amount, NEW.tax_rate_bp)
        IS DISTINCT FROM
        (OLD.organization_id, OLD.currency, OLD.initial_amount, OLD.tax_rate_bp)
    THEN
        RAISE EXCEPTION 'the agreed terms of a project cannot be changed';
    END IF;
    RETURN NEW;
END;
$$;

CREATE OR REPLACE FUNCTION instalments_protect_covered() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE
    covered numeric;
BEGIN
    SELECT coalesce(sum(amount), 0) INTO covered
        FROM payment_allocations WHERE instalment_id = OLD.id;
    IF covered >= OLD.amount THEN
        RAISE EXCEPTION 'a fully covered instalment cannot be changed';
    END IF;
    IF NEW.project_id <> OLD.project_id THEN
        RAISE EXCEPTION 'an instalment cannot move to another project';
    END IF;
    IF NEW.removed_at IS NOT NULL AND covered > 0 THEN
        RAISE EXCEPTION 'a covered instalment cannot be removed';
    END IF;
    IF NEW.amount < covered THEN
        RAISE EXCEPTION 'instalment amount is below what is covered';
    END IF;
    RETURN NEW;
END;
$$;

CREATE OR REPLACE FUNCTION payment_allocations_within_instalment() RETURNS trigger
LANGUAGE plpgsql AS $$
DECLARE
    target record;
    is_reversal boolean;
    covered numeric;
BEGIN
    PERFORM billing_refuse_stale_snapshot();
    SELECT amount, removed_at INTO target
        FROM instalments WHERE id = NEW.instalment_id FOR NO KEY UPDATE;
    IF target.removed_at IS NOT NULL THEN
        RAISE EXCEPTION 'a removed instalment takes no payment';
    END IF;
    SELECT reverses_id IS NOT NULL INTO is_reversal
        FROM project_payments WHERE id = NEW.payment_id;
    IF is_reversal <> (NEW.amount < 0) THEN
        RAISE EXCEPTION 'allocation direction does not match its payment';
    END IF;
    SELECT coalesce(sum(amount), 0) INTO covered
        FROM payment_allocations WHERE instalment_id = NEW.instalment_id;
    IF covered + NEW.amount NOT BETWEEN 0 AND target.amount THEN
        RAISE EXCEPTION 'allocation is outside the instalment amount';
    END IF;
    RETURN NEW;
END;
$$;

CREATE OR REPLACE FUNCTION project_payments_check_reversal() RETURNS trigger
LANGUAGE plpgsql AS $$
DECLARE
    original record;
BEGIN
    SELECT amount, tax, reverses_id INTO original
        FROM project_payments WHERE id = NEW.reverses_id;
    IF original.reverses_id IS NOT NULL THEN
        RAISE EXCEPTION 'only an unreversed payment can be reversed';
    END IF;
    IF NEW.amount <> -original.amount OR NEW.tax <> -original.tax THEN
        RAISE EXCEPTION 'a reversal must take back the whole payment';
    END IF;
    RETURN NEW;
END;
$$;

CREATE OR REPLACE FUNCTION project_payments_match_parts() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE
    checked bigint;
    payment record;
    parts record;
BEGIN
    IF TG_TABLE_NAME = 'project_payments' THEN
        checked := NEW.id;
    ELSE
        checked := NEW.payment_id;
    END IF;
    SELECT amount, tax, reverses_id INTO payment FROM project_payments WHERE id = checked;
    SELECT coalesce(sum(amount), 0) AS amount, coalesce(sum(tax), 0) AS tax INTO parts
        FROM payment_allocations WHERE payment_id = checked;
    IF parts.amount <> payment.amount OR parts.tax <> payment.tax OR (
        payment.reverses_id IS NOT NULL AND EXISTS (
            SELECT instalment_id, amount, tax FROM payment_allocations WHERE payment_id = checked
            EXCEPT
            SELECT instalment_id, -amount, -tax FROM payment_allocations
                WHERE payment_id = payment.reverses_id
        )
    ) THEN
        RAISE EXCEPTION 'payment does not match its allocations';
    END IF;
    RETURN NULL;
END;
$$;

CREATE OR REPLACE FUNCTION projects_check_schedule() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE
    total numeric;
    scheduled numeric;
BEGIN
    PERFORM billing_refuse_stale_snapshot();
    SELECT initial_amount INTO total
        FROM projects WHERE id = NEW.project_id FOR NO KEY UPDATE;
    SELECT total + coalesce(sum(delta), 0) INTO total
        FROM project_changes WHERE project_id = NEW.project_id;
    SELECT coalesce(sum(amount), 0) INTO scheduled
        FROM instalments WHERE project_id = NEW.project_id AND removed_at IS NULL;
    IF total <= 0 THEN
        RAISE EXCEPTION 'project total must stay above zero';
    END IF;
    IF scheduled > total THEN
        RAISE EXCEPTION 'live instalments are above the project total';
    END IF;
    RETURN NULL;
END;
$$;

-- A wrongly recorded bank reference must be usable again once its payment is reversed.
CREATE OR REPLACE FUNCTION bank_references_release() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF NOT EXISTS (SELECT 1 FROM project_payments WHERE reverses_id = OLD.payment_id) THEN
        RAISE EXCEPTION 'bank_references is append only until the payment is reversed';
    END IF;
    RETURN OLD;
END;
$$;

CREATE OR REPLACE FUNCTION project_payments_take_number() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    IF NEW.number IS NOT NULL THEN
        RAISE EXCEPTION 'payment numbers are assigned by the database';
    END IF;
    UPDATE payment_counter SET last_number = last_number + 1
        RETURNING last_number INTO NEW.number;
    RETURN NEW;
END;
$$;

CREATE TRIGGER project_payments_take_number BEFORE INSERT ON project_payments
    FOR EACH ROW EXECUTE FUNCTION project_payments_take_number();
CREATE TRIGGER projects_fixed_terms BEFORE UPDATE ON projects
    FOR EACH ROW EXECUTE FUNCTION projects_fixed_terms();
CREATE TRIGGER projects_no_delete BEFORE DELETE ON projects
    FOR EACH ROW EXECUTE FUNCTION billing_no_delete();
CREATE TRIGGER projects_no_truncate BEFORE TRUNCATE ON projects
    FOR EACH STATEMENT EXECUTE FUNCTION billing_no_delete();

CREATE TRIGGER instalments_protect_covered BEFORE UPDATE ON instalments
    FOR EACH ROW EXECUTE FUNCTION instalments_protect_covered();
CREATE TRIGGER instalments_no_delete BEFORE DELETE ON instalments
    FOR EACH ROW EXECUTE FUNCTION billing_no_delete();
CREATE TRIGGER instalments_no_truncate BEFORE TRUNCATE ON instalments
    FOR EACH STATEMENT EXECUTE FUNCTION billing_no_delete();
CREATE CONSTRAINT TRIGGER instalments_within_total AFTER INSERT OR UPDATE ON instalments
    DEFERRABLE INITIALLY DEFERRED
    FOR EACH ROW EXECUTE FUNCTION projects_check_schedule();
CREATE CONSTRAINT TRIGGER project_changes_keep_schedule AFTER INSERT ON project_changes
    DEFERRABLE INITIALLY DEFERRED
    FOR EACH ROW EXECUTE FUNCTION projects_check_schedule();

CREATE TRIGGER project_payments_check_reversal BEFORE INSERT ON project_payments
    FOR EACH ROW WHEN (NEW.reverses_id IS NOT NULL)
    EXECUTE FUNCTION project_payments_check_reversal();
CREATE TRIGGER payment_allocations_within_instalment BEFORE INSERT ON payment_allocations
    FOR EACH ROW EXECUTE FUNCTION payment_allocations_within_instalment();
CREATE CONSTRAINT TRIGGER project_payments_match_parts AFTER INSERT ON project_payments
    DEFERRABLE INITIALLY DEFERRED
    FOR EACH ROW EXECUTE FUNCTION project_payments_match_parts();
CREATE CONSTRAINT TRIGGER payment_allocations_match_parts AFTER INSERT ON payment_allocations
    DEFERRABLE INITIALLY DEFERRED
    FOR EACH ROW EXECUTE FUNCTION project_payments_match_parts();

CREATE TRIGGER project_changes_append_only BEFORE UPDATE OR DELETE ON project_changes
    FOR EACH ROW EXECUTE FUNCTION billing_append_only();
CREATE TRIGGER project_changes_no_truncate BEFORE TRUNCATE ON project_changes
    FOR EACH STATEMENT EXECUTE FUNCTION billing_append_only();
CREATE TRIGGER project_payments_append_only BEFORE UPDATE OR DELETE ON project_payments
    FOR EACH ROW EXECUTE FUNCTION billing_append_only();
CREATE TRIGGER project_payments_no_truncate BEFORE TRUNCATE ON project_payments
    FOR EACH STATEMENT EXECUTE FUNCTION billing_append_only();
CREATE TRIGGER payment_allocations_append_only BEFORE UPDATE OR DELETE ON payment_allocations
    FOR EACH ROW EXECUTE FUNCTION billing_append_only();
CREATE TRIGGER payment_allocations_no_truncate BEFORE TRUNCATE ON payment_allocations
    FOR EACH STATEMENT EXECUTE FUNCTION billing_append_only();
CREATE TRIGGER bank_references_no_update BEFORE UPDATE ON bank_references
    FOR EACH ROW EXECUTE FUNCTION billing_append_only();
CREATE TRIGGER bank_references_release BEFORE DELETE ON bank_references
    FOR EACH ROW EXECUTE FUNCTION bank_references_release();
CREATE TRIGGER bank_references_no_truncate BEFORE TRUNCATE ON bank_references
    FOR EACH STATEMENT EXECUTE FUNCTION billing_append_only();
";

const DOWN: &str = r"
DROP VIEW project_totals;
ALTER TABLE balance_entries DROP CONSTRAINT balance_entries_payment;
DROP TABLE project_notices;
DROP TABLE bank_references;
DROP TABLE payment_allocations;
DROP TABLE project_payments;
DROP TABLE payment_counter;
DROP TABLE instalments;
DROP TABLE project_changes;
DROP TABLE projects;
DROP FUNCTION bank_references_release();
DROP FUNCTION project_payments_take_number();
DROP FUNCTION projects_check_schedule();
DROP FUNCTION project_payments_match_parts();
DROP FUNCTION project_payments_check_reversal();
DROP FUNCTION payment_allocations_within_instalment();
DROP FUNCTION instalments_protect_covered();
DROP FUNCTION projects_fixed_terms();
DROP FUNCTION billing_no_delete();
DROP FUNCTION billing_refuse_stale_snapshot();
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
