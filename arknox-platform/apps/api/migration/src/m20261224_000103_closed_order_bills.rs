use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// A store order that is cancelled, or refunded with its money or a part of it returned, owes
/// nothing (`docs/specs/store.md`): what is still open on the bills of such orders is taken off
/// (an instalment partly paid is cut to what is paid) and their projects are completed, as the
/// order's own commands do from now on. A refunded order that is still paid in full stays.
const UP: &str = r"
CREATE TEMPORARY TABLE closed_orders ON COMMIT DROP AS
    SELECT o.project_id FROM store_orders o
    WHERE o.status <> 'open' AND o.subtotal > (
        SELECT coalesce(sum(a.amount), 0) FROM payment_allocations a
        WHERE a.project_id = o.project_id
    );
CREATE TEMPORARY TABLE closed_bills ON COMMIT DROP AS
    SELECT i.id, (
        SELECT coalesce(sum(a.amount), 0) FROM payment_allocations a WHERE a.instalment_id = i.id
    )::bigint AS covered
    FROM instalments i
    WHERE i.removed_at IS NULL AND i.project_id IN (SELECT project_id FROM closed_orders);
UPDATE instalments i SET removed_at = now(), updated_at = now()
    FROM closed_bills b WHERE b.id = i.id AND b.covered = 0;
UPDATE instalments i SET amount = b.covered, updated_at = now()
    FROM closed_bills b WHERE b.id = i.id AND b.covered > 0 AND b.covered < i.amount;
UPDATE projects SET status = 'completed', updated_at = now()
    WHERE status <> 'completed' AND id IN (SELECT project_id FROM closed_orders);
SET CONSTRAINTS ALL IMMEDIATE;
SET CONSTRAINTS ALL DEFERRED;
DROP TABLE closed_bills;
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
