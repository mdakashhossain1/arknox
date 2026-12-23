use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// A store order that is cancelled, or refunded with its money returned, owes nothing
/// (`docs/specs/store.md`): the instalments still open on such orders are taken off and their
/// projects completed, as the order's own commands do from now on.
const UP: &str = r"
CREATE TEMPORARY TABLE closed_orders ON COMMIT DROP AS
    SELECT o.project_id FROM store_orders o
    WHERE o.status <> 'open' AND NOT EXISTS (
        SELECT 1 FROM payment_allocations a WHERE a.project_id = o.project_id
        GROUP BY a.project_id HAVING sum(a.amount) > 0
    );
UPDATE instalments SET removed_at = now(), updated_at = now()
    WHERE removed_at IS NULL AND project_id IN (SELECT project_id FROM closed_orders);
UPDATE projects SET status = 'completed', updated_at = now()
    WHERE status <> 'completed' AND id IN (SELECT project_id FROM closed_orders);
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
DROP TABLE closed_orders;
";

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        m.get_connection().execute_unprepared(UP).await?;
        Ok(())
    }

    // The bills stay off: nothing says which ones were open.
    async fn down(&self, _: &SchemaManager) -> Result<(), DbErr> {
        Ok(())
    }
}
