use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// Money a gateway took that no balance shows: the order was already paid, or the amount
/// differs. Staff end each one once, by adding it to the balance or by saying it was
/// refunded at the gateway; a decided row never changes.
///
/// Filled from the audit rows written before this table, whose target reads
/// `razorpay pay_X for order order_Y; second payment`. A row whose currency is not one we
/// know has no amount there and stays in the audit log only.
const UP: &str = r"
CREATE TABLE gateway_uncredited (
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL UNIQUE DEFAULT gen_random_uuid(),
    organization_id bigint NOT NULL REFERENCES organizations (id),
    gateway_order_id bigint NOT NULL REFERENCES gateway_orders (id),
    gateway varchar NOT NULL,
    payment varchar NOT NULL,
    amount bigint NOT NULL CHECK (amount > 0),
    currency varchar NOT NULL CHECK (currency ~ '^[A-Z]{3}$'),
    why varchar NOT NULL CHECK (why IN ('order_paid', 'amount_differs')),
    status varchar NOT NULL DEFAULT 'waiting'
        CHECK (status IN ('waiting', 'credited', 'refunded')),
    balance_entry_id bigint UNIQUE REFERENCES balance_entries (id),
    refund varchar,
    note text CHECK (length(note) <= 500),
    decided_by_pid uuid,
    decided_by_name varchar,
    decided_at timestamptz,
    created_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE (gateway, payment),
    UNIQUE (gateway, refund),
    CHECK ((status = 'waiting') = (decided_at IS NULL)),
    CHECK ((status = 'waiting') = (decided_by_pid IS NULL)),
    CHECK ((status = 'credited') = (balance_entry_id IS NOT NULL)),
    CHECK ((status = 'refunded') = (refund IS NOT NULL))
);
CREATE INDEX gateway_uncredited_waiting_idx ON gateway_uncredited (id) WHERE status = 'waiting';
CREATE OR REPLACE FUNCTION gateway_uncredited_decided_once() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF OLD.status <> 'waiting'
        OR (NEW.id, NEW.pid, NEW.organization_id, NEW.gateway_order_id, NEW.gateway,
            NEW.payment, NEW.amount, NEW.currency, NEW.why, NEW.created_at)
           IS DISTINCT FROM
           (OLD.id, OLD.pid, OLD.organization_id, OLD.gateway_order_id, OLD.gateway,
            OLD.payment, OLD.amount, OLD.currency, OLD.why, OLD.created_at)
    THEN
        RAISE EXCEPTION 'an uncredited payment is only decided, once';
    END IF;
    RETURN NEW;
END;
$$;
CREATE TRIGGER gateway_uncredited_decided_once BEFORE UPDATE ON gateway_uncredited
    FOR EACH ROW EXECUTE FUNCTION gateway_uncredited_decided_once();
CREATE TRIGGER gateway_uncredited_no_delete BEFORE DELETE ON gateway_uncredited
    FOR EACH ROW EXECUTE FUNCTION billing_append_only();
CREATE TRIGGER gateway_uncredited_no_truncate BEFORE TRUNCATE ON gateway_uncredited
    FOR EACH STATEMENT EXECUTE FUNCTION billing_append_only();
INSERT INTO gateway_uncredited
    (organization_id, gateway_order_id, gateway, payment, amount, currency, why, created_at)
SELECT o.organization_id, o.id, o.gateway, split_part(a.target, ' ', 2), a.amount, a.currency,
       CASE WHEN a.target LIKE '%; second payment' THEN 'order_paid' ELSE 'amount_differs' END,
       a.created_at
FROM audit_logs a
JOIN gateway_orders o
    ON o.gateway = split_part(a.target, ' ', 1)
   AND o.gateway_order = rtrim(split_part(a.target, ' ', 5), ';')
WHERE a.action = 'gateway_payment_uncredited' AND a.amount > 0 AND a.currency IS NOT NULL
ORDER BY a.id
ON CONFLICT (gateway, payment) DO NOTHING;
";

const DOWN: &str = r"
DROP TABLE gateway_uncredited;
DROP FUNCTION gateway_uncredited_decided_once();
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
