use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

const UP: &str = r"
ALTER TABLE gateway_orders DROP CONSTRAINT IF EXISTS gateway_orders_request_key_key;
ALTER TABLE gateway_orders DROP CONSTRAINT IF EXISTS gateway_orders_organization_request_key;
ALTER TABLE gateway_orders
    ADD CONSTRAINT gateway_orders_organization_request_key UNIQUE (organization_id, request_key);
";

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        m.get_connection().execute_unprepared(UP).await?;
        Ok(())
    }

    // The per-organization key is the weaker rule: rows made under it may repeat a key across
    // organizations, so the global one cannot be put back.
    async fn down(&self, _m: &SchemaManager) -> Result<(), DbErr> {
        Ok(())
    }
}
