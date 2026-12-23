use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// Recurring services, such as the monthly SEO service: a monthly amount billed to a
/// client organization. Each month's bill is an instalment of one project the service
/// owns, so it is paid like any instalment. One bill per service and month, enforced
/// here. See `docs/specs/seo-service.md`.
const UP: &str = r"
CREATE TABLE recurring_services (
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    organization_id bigint NOT NULL REFERENCES organizations (id) ON DELETE RESTRICT,
    name varchar NOT NULL CHECK (char_length(name) BETWEEN 2 AND 150),
    currency char(3) NOT NULL CHECK (currency ~ '^[A-Z]{3}$'),
    monthly_amount bigint NOT NULL CHECK (monthly_amount > 0 AND monthly_amount <= 10000000000000),
    starts_on date NOT NULL,
    billing_day smallint NOT NULL CHECK (billing_day BETWEEN 1 AND 28),
    due_days smallint NOT NULL DEFAULT 7 CHECK (due_days BETWEEN 0 AND 60),
    next_bill_on date NOT NULL,
    status varchar NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'paused', 'ended')),
    ended_on date,
    project_id bigint UNIQUE REFERENCES projects (id) ON DELETE RESTRICT,
    request_key uuid NOT NULL UNIQUE,
    by_pid uuid NOT NULL,
    by_name varchar NOT NULL DEFAULT '',
    CONSTRAINT recurring_services_ended_check CHECK ((status = 'ended') = (ended_on IS NOT NULL))
);
CREATE INDEX idx_recurring_services_due ON recurring_services (next_bill_on)
    WHERE status = 'active';
CREATE INDEX idx_recurring_services_organization ON recurring_services (organization_id);

CREATE TABLE service_bills (
    created_at timestamptz NOT NULL DEFAULT now(),
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    service_id bigint NOT NULL REFERENCES recurring_services (id) ON DELETE RESTRICT,
    period date NOT NULL CHECK (extract(day FROM period) = 1),
    bill_on date NOT NULL,
    instalment_id bigint NOT NULL UNIQUE REFERENCES instalments (id) ON DELETE RESTRICT,
    CONSTRAINT service_bills_one_per_month UNIQUE (service_id, period)
);
CREATE TRIGGER service_bills_no_update BEFORE UPDATE ON service_bills
    FOR EACH ROW EXECUTE FUNCTION billing_append_only();
CREATE TRIGGER service_bills_no_delete BEFORE DELETE ON service_bills
    FOR EACH ROW EXECUTE FUNCTION billing_append_only();
CREATE TRIGGER service_bills_no_truncate BEFORE TRUNCATE ON service_bills
    FOR EACH STATEMENT EXECUTE FUNCTION billing_append_only();

ALTER TABLE project_notices DROP CONSTRAINT project_notices_kind_check;
ALTER TABLE project_notices ADD CONSTRAINT project_notices_kind_check CHECK (
    kind IN ('amount_changed', 'payment_received', 'payment_reversed', 'project_created',
             'transfer_rejected', 'payment_due', 'service_bill')
);
";

const DOWN: &str = r"
DELETE FROM project_notices WHERE kind = 'service_bill';
ALTER TABLE project_notices DROP CONSTRAINT project_notices_kind_check;
ALTER TABLE project_notices ADD CONSTRAINT project_notices_kind_check CHECK (
    kind IN ('amount_changed', 'payment_received', 'payment_reversed', 'project_created',
             'transfer_rejected', 'payment_due')
);
DROP TABLE service_bills;
DROP TABLE recurring_services;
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
