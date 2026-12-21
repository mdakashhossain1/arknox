use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// Payment reminders: one a staff member sends for an instalment, or one the daily job
/// sends while automatic reminders are on. Each mails the client's owners and admins the
/// bills still to pay. See `docs/specs/projects-billing.md`, "Payment reminders".
const UP: &str = r"
ALTER TABLE billing_settings
    ADD COLUMN reminders_on boolean NOT NULL DEFAULT false,
    ADD COLUMN reminder_every_days integer NOT NULL DEFAULT 3
        CHECK (reminder_every_days BETWEEN 1 AND 60),
    ADD COLUMN reminder_days_before integer NOT NULL DEFAULT 3
        CHECK (reminder_days_before BETWEEN 0 AND 30);

CREATE TABLE payment_reminders (
    created_at timestamptz NOT NULL DEFAULT now(),
    id bigserial PRIMARY KEY,
    pid uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
    organization_id bigint NOT NULL REFERENCES organizations (id) ON DELETE RESTRICT,
    kind varchar NOT NULL CHECK (kind IN ('manual', 'automatic')),
    instalment_id bigint REFERENCES instalments (id) ON DELETE RESTRICT,
    days_before integer NOT NULL CHECK (days_before BETWEEN 0 AND 30),
    by_pid uuid,
    by_name varchar NOT NULL DEFAULT '',
    CONSTRAINT payment_reminders_manual_check
        CHECK ((kind = 'manual') = (instalment_id IS NOT NULL))
);
CREATE INDEX idx_payment_reminders_organization
    ON payment_reminders (organization_id, created_at);
CREATE TRIGGER payment_reminders_no_update BEFORE UPDATE ON payment_reminders
    FOR EACH ROW EXECUTE FUNCTION billing_append_only();
CREATE TRIGGER payment_reminders_no_delete BEFORE DELETE ON payment_reminders
    FOR EACH ROW EXECUTE FUNCTION billing_append_only();

ALTER TABLE project_notices
    ADD COLUMN due_on date,
    ADD COLUMN reminder_id bigint REFERENCES payment_reminders (id) ON DELETE RESTRICT;
ALTER TABLE project_notices DROP CONSTRAINT project_notices_kind_check;
ALTER TABLE project_notices ADD CONSTRAINT project_notices_kind_check CHECK (
    kind IN ('amount_changed', 'payment_received', 'payment_reversed', 'project_created',
             'transfer_rejected', 'payment_due')
);
";

const DOWN: &str = r"
DELETE FROM project_notices WHERE kind = 'payment_due';
ALTER TABLE project_notices DROP CONSTRAINT project_notices_kind_check;
ALTER TABLE project_notices ADD CONSTRAINT project_notices_kind_check CHECK (
    kind IN ('amount_changed', 'payment_received', 'payment_reversed', 'project_created',
             'transfer_rejected')
);
ALTER TABLE project_notices DROP COLUMN reminder_id, DROP COLUMN due_on;
DROP TABLE payment_reminders;
ALTER TABLE billing_settings
    DROP COLUMN reminder_days_before,
    DROP COLUMN reminder_every_days,
    DROP COLUMN reminders_on;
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
