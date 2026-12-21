use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// A receipt number for every payment received (not for a reversal), given when the
/// payment is written, from one counter for the company. The counter moves in the
/// payment's transaction, so a payment that rolls back takes no number: numbers have no
/// gaps and are never reused. Existing payments are numbered in the order they were made.
const UP: &str = r"
CREATE TABLE receipt_counter (
    id smallint PRIMARY KEY CHECK (id = 1),
    last bigint NOT NULL DEFAULT 0 CHECK (last >= 0)
);
INSERT INTO receipt_counter (id) VALUES (1);

CREATE TABLE receipts (
    created_at timestamptz NOT NULL DEFAULT now(),
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    number bigint NOT NULL UNIQUE CHECK (number > 0),
    payment_id bigint NOT NULL UNIQUE REFERENCES project_payments (id) ON DELETE RESTRICT
);

INSERT INTO receipts (number, payment_id, created_at)
SELECT row_number() OVER (ORDER BY id), id, created_at FROM project_payments
WHERE amount > 0 ORDER BY id;
UPDATE receipt_counter SET last = (SELECT count(*) FROM receipts);

CREATE OR REPLACE FUNCTION receipts_number() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE
    next bigint;
BEGIN
    UPDATE receipt_counter SET last = last + 1 WHERE id = 1 RETURNING last INTO next;
    INSERT INTO receipts (number, payment_id) VALUES (next, NEW.id);
    RETURN NULL;
END;
$$;
CREATE TRIGGER project_payments_receipt AFTER INSERT ON project_payments
    FOR EACH ROW WHEN (NEW.amount > 0) EXECUTE FUNCTION receipts_number();

CREATE TRIGGER receipts_no_update BEFORE UPDATE ON receipts
    FOR EACH ROW EXECUTE FUNCTION billing_append_only();
CREATE TRIGGER receipts_no_delete BEFORE DELETE ON receipts
    FOR EACH ROW EXECUTE FUNCTION billing_append_only();
CREATE TRIGGER receipts_no_truncate BEFORE TRUNCATE ON receipts
    FOR EACH STATEMENT EXECUTE FUNCTION billing_append_only();
CREATE TRIGGER receipt_counter_no_delete BEFORE DELETE ON receipt_counter
    FOR EACH ROW EXECUTE FUNCTION billing_append_only();
";

const DOWN: &str = r"
DROP TRIGGER project_payments_receipt ON project_payments;
DROP TABLE receipts;
DROP FUNCTION receipts_number();
DROP TABLE receipt_counter;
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
