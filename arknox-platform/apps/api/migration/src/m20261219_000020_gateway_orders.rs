use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// An order a client opened at a payment gateway to add money to their balance. The money
/// is credited only by the gateway's signed webhook, once: the row is then marked paid
/// with the payment and the ledger entry it made, and never changes again.
const UP: &str = r"
CREATE TABLE gateway_orders (
    created_at timestamptz NOT NULL DEFAULT now(),
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    organization_id bigint NOT NULL
        REFERENCES billing_profiles (organization_id) ON DELETE RESTRICT,
    gateway varchar NOT NULL CHECK (gateway IN ('razorpay')),
    gateway_order varchar NOT NULL CHECK (gateway_order ~ '^[A-Za-z0-9_]{1,64}$'),
    currency varchar NOT NULL CHECK (currency ~ '^[A-Z]{3}$'),
    amount bigint NOT NULL CHECK (amount > 0 AND amount <= 10000000000000),
    request_key uuid NOT NULL UNIQUE,
    by_pid uuid NOT NULL,
    paid_at timestamptz,
    gateway_payment varchar CHECK (gateway_payment ~ '^[A-Za-z0-9_]{1,64}$'),
    -- No foreign key: the ledger must stay a table nothing references, so that its own
    -- trigger is what refuses a truncate. The id is written in the crediting transaction.
    balance_entry_id bigint UNIQUE,
    CONSTRAINT gateway_orders_order UNIQUE (gateway, gateway_order),
    CONSTRAINT gateway_orders_payment UNIQUE (gateway, gateway_payment),
    CONSTRAINT gateway_orders_paid_check CHECK (
        (paid_at IS NULL) = (gateway_payment IS NULL)
        AND (paid_at IS NULL) = (balance_entry_id IS NULL)
    )
);
CREATE INDEX idx_gateway_orders_organization ON gateway_orders (organization_id, created_at);

SELECT setval(
    pg_get_serial_sequence('gateway_orders', 'id'),
    1000000 + floor(random() * 1000000000)::bigint
);

CREATE OR REPLACE FUNCTION gateway_orders_paid_once() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF OLD.paid_at IS NOT NULL
        OR NEW.paid_at IS NULL
        OR (NEW.id, NEW.pid, NEW.organization_id, NEW.gateway, NEW.gateway_order,
            NEW.currency, NEW.amount, NEW.request_key, NEW.by_pid, NEW.created_at)
           IS DISTINCT FROM
           (OLD.id, OLD.pid, OLD.organization_id, OLD.gateway, OLD.gateway_order,
            OLD.currency, OLD.amount, OLD.request_key, OLD.by_pid, OLD.created_at)
    THEN
        RAISE EXCEPTION 'a gateway order is only marked paid, once';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER gateway_orders_paid_once BEFORE UPDATE ON gateway_orders
    FOR EACH ROW EXECUTE FUNCTION gateway_orders_paid_once();
CREATE TRIGGER gateway_orders_no_delete BEFORE DELETE ON gateway_orders
    FOR EACH ROW EXECUTE FUNCTION billing_append_only();
CREATE TRIGGER gateway_orders_no_truncate BEFORE TRUNCATE ON gateway_orders
    FOR EACH STATEMENT EXECUTE FUNCTION billing_append_only();
";

const DOWN: &str = r"
DROP TABLE gateway_orders;
DROP FUNCTION gateway_orders_paid_once();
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
