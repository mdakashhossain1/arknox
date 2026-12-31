use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// Cashfree as a second gateway. Its checkout needs the order's `payment_session_id` again when
/// a request is repeated, so the order keeps it; it is set when the order is opened and never
/// changes. Razorpay orders leave it empty. Every statement can run again, because a rollback
/// keeps these changes and the migration then runs once more.
const UP: &str = r"
ALTER TABLE gateway_orders DROP CONSTRAINT IF EXISTS gateway_orders_gateway_check;
ALTER TABLE gateway_orders
    ADD CONSTRAINT gateway_orders_gateway_check CHECK (gateway IN ('razorpay', 'cashfree')),
    ADD COLUMN IF NOT EXISTS gateway_session varchar;
ALTER TABLE gateway_orders DROP CONSTRAINT IF EXISTS gateway_orders_gateway_session;
ALTER TABLE gateway_orders
    ADD CONSTRAINT gateway_orders_gateway_session CHECK (length(gateway_session) <= 2048);

CREATE OR REPLACE FUNCTION gateway_orders_paid_once() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF OLD.paid_at IS NOT NULL
        OR NEW.paid_at IS NULL
        OR (NEW.id, NEW.pid, NEW.organization_id, NEW.gateway, NEW.gateway_order,
            NEW.currency, NEW.amount, NEW.request_key, NEW.by_pid, NEW.created_at,
            NEW.project_id, NEW.instalment_id, NEW.gateway_session)
           IS DISTINCT FROM
           (OLD.id, OLD.pid, OLD.organization_id, OLD.gateway, OLD.gateway_order,
            OLD.currency, OLD.amount, OLD.request_key, OLD.by_pid, OLD.created_at,
            OLD.project_id, OLD.instalment_id, OLD.gateway_session)
    THEN
        RAISE EXCEPTION 'a gateway order is only marked paid, once';
    END IF;
    RETURN NEW;
END;
$$;
";

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        m.get_connection().execute_unprepared(UP).await?;
        Ok(())
    }

    // Gateway orders are an append-only money trail: once Cashfree rows exist they can be
    // neither deleted nor squeezed back into a Razorpay-only check, so rolling back keeps them.
    async fn down(&self, _m: &SchemaManager) -> Result<(), DbErr> {
        Ok(())
    }
}
