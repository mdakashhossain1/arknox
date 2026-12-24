use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// Refunds and disputes a gateway reported, one row each, so staff can take the money back
/// from the balance (`docs/specs/payments-razorpay.md`). A refund or a lost dispute waits; an
/// open or won dispute does not. `never_added` is a refund that was left out when staff added
/// the payment to the balance. A taken or closed row never changes.
///
/// Filled from the audit rows written before this table, whose target reads
/// `razorpay refund.processed rfnd_X of pay_Y for order order_Z`, sometimes with `, <words>`.
///
/// Going down fails once money was taken back: its ledger entries cannot be removed.
const UP: &str = r"
CREATE TABLE gateway_reversals (
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL UNIQUE DEFAULT gen_random_uuid(),
    organization_id bigint NOT NULL REFERENCES organizations (id),
    gateway_order_id bigint NOT NULL REFERENCES gateway_orders (id),
    gateway varchar NOT NULL,
    payment varchar NOT NULL,
    kind varchar NOT NULL CHECK (kind IN ('refund', 'dispute')),
    reference varchar NOT NULL,
    amount bigint NOT NULL CHECK (amount > 0),
    currency varchar NOT NULL CHECK (currency ~ '^[A-Z]{3}$'),
    status varchar NOT NULL
        CHECK (status IN ('open', 'won', 'waiting', 'never_added', 'taken', 'closed')),
    balance_entry_id bigint UNIQUE REFERENCES balance_entries (id),
    note text CHECK (length(note) <= 500),
    decided_by_pid uuid,
    decided_by_name varchar,
    decided_at timestamptz,
    created_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE (gateway, reference),
    CHECK (kind = 'dispute' OR status NOT IN ('open', 'won')),
    CHECK ((status IN ('taken', 'closed')) = (decided_at IS NOT NULL)),
    CHECK ((status IN ('taken', 'closed')) = (decided_by_pid IS NOT NULL)),
    CHECK ((status = 'taken') = (balance_entry_id IS NOT NULL)),
    CHECK (status <> 'closed' OR note IS NOT NULL)
);
CREATE INDEX gateway_reversals_payment_idx ON gateway_reversals (gateway, payment);
CREATE INDEX gateway_reversals_waiting_idx ON gateway_reversals (id)
    WHERE status IN ('open', 'waiting');
CREATE OR REPLACE FUNCTION gateway_reversals_decided_once() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF OLD.status IN ('taken', 'closed')
        OR (NEW.status IN ('taken', 'closed')
            AND (OLD.status <> 'waiting' OR NEW.amount <> OLD.amount))
        OR (NEW.id, NEW.pid, NEW.organization_id, NEW.gateway_order_id, NEW.gateway,
            NEW.payment, NEW.kind, NEW.reference, NEW.currency, NEW.created_at)
           IS DISTINCT FROM
           (OLD.id, OLD.pid, OLD.organization_id, OLD.gateway_order_id, OLD.gateway,
            OLD.payment, OLD.kind, OLD.reference, OLD.currency, OLD.created_at)
    THEN
        RAISE EXCEPTION 'a gateway reversal is only decided, once';
    END IF;
    RETURN NEW;
END;
$$;
CREATE TRIGGER gateway_reversals_decided_once BEFORE UPDATE ON gateway_reversals
    FOR EACH ROW EXECUTE FUNCTION gateway_reversals_decided_once();
CREATE TRIGGER gateway_reversals_no_delete BEFORE DELETE ON gateway_reversals
    FOR EACH ROW EXECUTE FUNCTION billing_append_only();
CREATE TRIGGER gateway_reversals_no_truncate BEFORE TRUNCATE ON gateway_reversals
    FOR EACH STATEMENT EXECUTE FUNCTION billing_append_only();
INSERT INTO gateway_reversals
    (organization_id, gateway_order_id, gateway, payment, kind, reference, amount, currency,
     status, created_at)
SELECT o.organization_id, o.id, o.gateway, split_part(a.target, ' ', 5),
       CASE WHEN a.target LIKE '% refund.%' THEN 'refund' ELSE 'dispute' END,
       split_part(a.target, ' ', 3),
       (array_agg(a.amount ORDER BY a.id DESC))[1], (array_agg(a.currency ORDER BY a.id DESC))[1],
       CASE WHEN a.target LIKE '% refund.%' THEN 'waiting'
            WHEN bool_or(a.target LIKE '% payment.dispute.won %') THEN 'won'
            WHEN bool_or(a.target LIKE '% payment.dispute.lost %') THEN 'waiting'
            ELSE 'open' END,
       min(a.created_at)
FROM audit_logs a
JOIN gateway_orders o
    ON o.gateway = split_part(a.target, ' ', 1)
   AND o.gateway_order = rtrim(split_part(a.target, ' ', 8), ',')
WHERE a.action = 'gateway_payment_reversed' AND a.amount > 0 AND a.currency IS NOT NULL
GROUP BY o.id, split_part(a.target, ' ', 5), split_part(a.target, ' ', 3),
    a.target LIKE '% refund.%'
ORDER BY min(a.id)
ON CONFLICT (gateway, reference) DO NOTHING;
UPDATE gateway_reversals r SET status = 'never_added'
FROM gateway_uncredited u
WHERE r.kind = 'refund' AND u.gateway = r.gateway AND u.payment = r.payment
    AND u.status = 'credited' AND r.created_at <= u.decided_at;
ALTER TABLE balance_entries
    DROP CONSTRAINT balance_entries_kind_check,
    DROP CONSTRAINT balance_entries_direction_check;
ALTER TABLE balance_entries
    ADD CONSTRAINT balance_entries_kind_check CHECK (kind IN ('deposit', 'extra', 'project',
        'hosting', 'refund', 'adjustment', 'reversal', 'gateway_refund', 'dispute')),
    ADD CONSTRAINT balance_entries_direction_check CHECK (CASE
        WHEN kind IN ('deposit', 'extra') THEN amount > 0
        WHEN kind IN ('project', 'hosting', 'refund', 'gateway_refund', 'dispute') THEN amount < 0
        ELSE true END);
";

const DOWN: &str = r"
ALTER TABLE balance_entries
    DROP CONSTRAINT balance_entries_kind_check,
    DROP CONSTRAINT balance_entries_direction_check;
ALTER TABLE balance_entries
    ADD CONSTRAINT balance_entries_kind_check CHECK (kind IN ('deposit', 'extra', 'project',
        'hosting', 'refund', 'adjustment', 'reversal')),
    ADD CONSTRAINT balance_entries_direction_check CHECK (CASE
        WHEN kind IN ('deposit', 'extra') THEN amount > 0
        WHEN kind IN ('project', 'hosting', 'refund') THEN amount < 0
        ELSE true END);
DROP TABLE gateway_reversals;
DROP FUNCTION gateway_reversals_decided_once();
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
