use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// A gateway order may be for one project, and for one of its instalments first. The
/// webhook then pays that project from the money; the rest stays in the balance. Both
/// columns are frozen with the rest of the row.
const UP: &str = r"
ALTER TABLE gateway_orders
    ADD COLUMN project_id bigint REFERENCES projects (id) ON DELETE RESTRICT,
    ADD COLUMN instalment_id bigint,
    ADD CONSTRAINT gateway_orders_instalment FOREIGN KEY (instalment_id, project_id)
        REFERENCES instalments (id, project_id) ON DELETE RESTRICT,
    ADD CONSTRAINT gateway_orders_instalment_check
        CHECK (instalment_id IS NULL OR project_id IS NOT NULL);
CREATE INDEX idx_gateway_orders_project ON gateway_orders (project_id)
    WHERE project_id IS NOT NULL;

CREATE OR REPLACE FUNCTION gateway_orders_paid_once() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF OLD.paid_at IS NOT NULL
        OR NEW.paid_at IS NULL
        OR (NEW.id, NEW.pid, NEW.organization_id, NEW.gateway, NEW.gateway_order,
            NEW.currency, NEW.amount, NEW.request_key, NEW.by_pid, NEW.created_at,
            NEW.project_id, NEW.instalment_id)
           IS DISTINCT FROM
           (OLD.id, OLD.pid, OLD.organization_id, OLD.gateway, OLD.gateway_order,
            OLD.currency, OLD.amount, OLD.request_key, OLD.by_pid, OLD.created_at,
            OLD.project_id, OLD.instalment_id)
    THEN
        RAISE EXCEPTION 'a gateway order is only marked paid, once';
    END IF;
    RETURN NEW;
END;
$$;
";

const DOWN: &str = r"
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
DROP INDEX idx_gateway_orders_project;
ALTER TABLE gateway_orders
    DROP CONSTRAINT gateway_orders_instalment_check,
    DROP CONSTRAINT gateway_orders_instalment,
    DROP COLUMN instalment_id,
    DROP COLUMN project_id;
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
