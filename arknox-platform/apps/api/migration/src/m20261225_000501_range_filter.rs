use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

const UP: &str = r"
ALTER TABLE billing_settings
    ADD COLUMN fiscal_year_start_month smallint NOT NULL DEFAULT 1
    CONSTRAINT billing_settings_fiscal_month_check CHECK (fiscal_year_start_month BETWEEN 1 AND 12);

CREATE INDEX IF NOT EXISTS idx_users_created_at ON users (created_at);
CREATE INDEX IF NOT EXISTS idx_api_keys_created_at ON api_keys (created_at);
CREATE INDEX IF NOT EXISTS idx_api_keys_revoked_at ON api_keys (revoked_at) WHERE revoked_at IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_project_payments_paid_on ON project_payments (paid_on);
CREATE INDEX IF NOT EXISTS idx_project_payments_project_paid_on ON project_payments (project_id, paid_on);
CREATE INDEX IF NOT EXISTS idx_store_orders_created_at ON store_orders (created_at DESC);
CREATE INDEX IF NOT EXISTS idx_leads_created_at ON leads (created_at);
CREATE INDEX IF NOT EXISTS idx_quotations_created_at ON quotations (created_at);
CREATE INDEX IF NOT EXISTS idx_jobs_created_at ON jobs (created_at);
";

const DOWN: &str = r"
DROP INDEX IF EXISTS idx_jobs_created_at;
DROP INDEX IF EXISTS idx_quotations_created_at;
DROP INDEX IF EXISTS idx_leads_created_at;
DROP INDEX IF EXISTS idx_store_orders_created_at;
DROP INDEX IF EXISTS idx_project_payments_project_paid_on;
DROP INDEX IF EXISTS idx_project_payments_paid_on;
DROP INDEX IF EXISTS idx_api_keys_revoked_at;
DROP INDEX IF EXISTS idx_api_keys_created_at;
DROP INDEX IF EXISTS idx_users_created_at;
ALTER TABLE billing_settings DROP COLUMN fiscal_year_start_month;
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
