use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// A bank transfer a client reports, for a project or to add to the balance, which staff
/// approve or reject. See `docs/specs/projects-billing.md`, "Reporting a bank transfer".
///
/// For a project `amount` is before tax and `tax` is worked out when it is reported, so
/// `amount + tax` is the money claimed; for the balance `tax` is 0. One transfer may wait
/// per project, and one per organization for the balance. A decided row never changes; a
/// waiting one only gets its decision.
const UP: &str = r"
CREATE TABLE bank_transfers (
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    organization_id bigint NOT NULL REFERENCES organizations (id) ON DELETE RESTRICT,
    project_id bigint REFERENCES projects (id) ON DELETE RESTRICT,
    instalment_id bigint,
    currency varchar(3) NOT NULL CHECK (currency ~ '^[A-Z]{3}$'),
    amount bigint NOT NULL CHECK (amount > 0 AND amount <= 10000000000000),
    tax bigint NOT NULL DEFAULT 0 CHECK (tax >= 0),
    reference varchar(100) NOT NULL CHECK (length(btrim(reference)) > 0),
    reference_key varchar NOT NULL
        CHECK (reference_key ~ '^[^[:space:]-]+$' AND reference_key = upper(reference_key)),
    file_id bigint UNIQUE REFERENCES files (id) ON DELETE RESTRICT,
    by_pid uuid NOT NULL,
    request_key uuid NOT NULL UNIQUE,
    status varchar NOT NULL DEFAULT 'pending'
        CHECK (status IN ('pending', 'approved', 'rejected')),
    received bigint CHECK (received > 0 AND received <= 10000000000000),
    reason text CHECK (reason IS NULL OR length(reason) BETWEEN 3 AND 500),
    decided_by_pid uuid,
    decided_by_name varchar,
    decided_at timestamptz,
    -- No foreign key, as for gateway orders: the ledger is append only, and a reference
    -- would change how a refused TRUNCATE of it reads.
    balance_entry_id bigint UNIQUE,
    payment_id bigint UNIQUE REFERENCES project_payments (id) ON DELETE RESTRICT,
    CONSTRAINT bank_transfers_instalment FOREIGN KEY (instalment_id, project_id)
        REFERENCES instalments (id, project_id) ON DELETE RESTRICT,
    CONSTRAINT bank_transfers_instalment_check
        CHECK (instalment_id IS NULL OR project_id IS NOT NULL),
    CONSTRAINT bank_transfers_balance_tax_check CHECK (project_id IS NOT NULL OR tax = 0),
    CONSTRAINT bank_transfers_decision_check CHECK (
        CASE status
            WHEN 'pending' THEN received IS NULL AND reason IS NULL AND decided_at IS NULL
                AND balance_entry_id IS NULL AND payment_id IS NULL
            WHEN 'approved' THEN received IS NOT NULL AND decided_at IS NOT NULL
                AND balance_entry_id IS NOT NULL AND reason IS NULL
            ELSE received IS NULL AND reason IS NOT NULL AND decided_at IS NOT NULL
                AND balance_entry_id IS NULL AND payment_id IS NULL
        END
    ),
    CONSTRAINT bank_transfers_payment_check CHECK (payment_id IS NULL OR project_id IS NOT NULL)
);
CREATE UNIQUE INDEX bank_transfers_one_per_project ON bank_transfers (project_id)
    WHERE status = 'pending' AND project_id IS NOT NULL;
CREATE UNIQUE INDEX bank_transfers_one_for_balance ON bank_transfers (organization_id)
    WHERE status = 'pending' AND project_id IS NULL;
CREATE INDEX idx_bank_transfers_organization ON bank_transfers (organization_id, created_at);
CREATE INDEX idx_bank_transfers_status ON bank_transfers (status, created_at);
CREATE INDEX idx_bank_transfers_reference ON bank_transfers (reference_key);

CREATE OR REPLACE FUNCTION bank_transfers_decided_once() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF OLD.status <> 'pending'
        OR NEW.status = 'pending'
        OR (NEW.id, NEW.pid, NEW.organization_id, NEW.project_id, NEW.instalment_id,
            NEW.currency, NEW.amount, NEW.tax, NEW.reference, NEW.reference_key, NEW.file_id,
            NEW.by_pid, NEW.request_key, NEW.created_at)
           IS DISTINCT FROM
           (OLD.id, OLD.pid, OLD.organization_id, OLD.project_id, OLD.instalment_id,
            OLD.currency, OLD.amount, OLD.tax, OLD.reference, OLD.reference_key, OLD.file_id,
            OLD.by_pid, OLD.request_key, OLD.created_at)
    THEN
        RAISE EXCEPTION 'a bank transfer is only decided, once';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER bank_transfers_decided_once BEFORE UPDATE ON bank_transfers
    FOR EACH ROW EXECUTE FUNCTION bank_transfers_decided_once();
CREATE TRIGGER bank_transfers_no_delete BEFORE DELETE ON bank_transfers
    FOR EACH ROW EXECUTE FUNCTION billing_append_only();
CREATE TRIGGER bank_transfers_no_truncate BEFORE TRUNCATE ON bank_transfers
    FOR EACH STATEMENT EXECUTE FUNCTION billing_append_only();

ALTER TABLE files DROP CONSTRAINT files_kind_check;
ALTER TABLE files ADD CONSTRAINT files_kind_check CHECK (
    kind IN ('logo', 'signature', 'certificate', 'lead', 'proof', 'quotation', 'avatar', 'transfer')
);

ALTER TABLE project_notices
    ADD COLUMN transfer_id bigint REFERENCES bank_transfers (id) ON DELETE RESTRICT;
ALTER TABLE project_notices DROP CONSTRAINT project_notices_kind_check;
ALTER TABLE project_notices ADD CONSTRAINT project_notices_kind_check CHECK (
    kind IN ('amount_changed', 'payment_received', 'payment_reversed', 'project_created',
             'transfer_rejected')
);
";

const DOWN: &str = r"
DELETE FROM project_notices WHERE kind = 'transfer_rejected';
ALTER TABLE project_notices DROP CONSTRAINT project_notices_kind_check;
ALTER TABLE project_notices ADD CONSTRAINT project_notices_kind_check
    CHECK (kind IN ('amount_changed', 'payment_received', 'payment_reversed', 'project_created'));
ALTER TABLE project_notices DROP COLUMN transfer_id;
DROP TABLE bank_transfers;
DROP FUNCTION bank_transfers_decided_once();
DELETE FROM files WHERE kind = 'transfer';
ALTER TABLE files DROP CONSTRAINT files_kind_check;
ALTER TABLE files ADD CONSTRAINT files_kind_check CHECK (
    kind IN ('logo', 'signature', 'certificate', 'lead', 'proof', 'quotation', 'avatar')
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
