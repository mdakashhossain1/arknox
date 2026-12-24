use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// `project_totals` reads the billing time zone as one value instead of joining the settings
/// row. Postgres never gathers statistics for a table that small and guessed it to hold
/// hundreds of rows, so every list with totals looked expensive enough to compile first (JIT),
/// which took over a second. The columns and what they mean are the same.
const UP: &str = r"
CREATE OR REPLACE VIEW project_totals AS
SELECT
    p.id AS project_id,
    p.initial_amount + coalesce(
        (SELECT sum(c.delta) FROM project_changes c WHERE c.project_id = p.id), 0
    )::bigint AS total,
    s.paid,
    s.scheduled,
    s.overdue,
    s.next_due
FROM projects p
CROSS JOIN LATERAL (
    SELECT
        coalesce(sum(i.covered), 0)::bigint AS paid,
        coalesce(sum(i.amount) FILTER (WHERE i.removed_at IS NULL), 0)::bigint AS scheduled,
        coalesce(
            sum(i.amount - i.covered) FILTER (
                WHERE i.removed_at IS NULL
                    AND i.due_on < (now() AT TIME ZONE (SELECT time_zone FROM billing_settings))::date
            ), 0
        )::bigint AS overdue,
        min(i.due_on) FILTER (WHERE i.removed_at IS NULL AND i.covered < i.amount) AS next_due
    FROM (
        SELECT
            n.amount,
            n.due_on,
            n.removed_at,
            coalesce(
                (SELECT sum(a.amount) FROM payment_allocations a WHERE a.instalment_id = n.id), 0
            ) AS covered
        FROM instalments n
        WHERE n.project_id = p.id
    ) i
) s;
";

const DOWN: &str = r"
CREATE OR REPLACE VIEW project_totals AS
SELECT
    p.id AS project_id,
    p.initial_amount + coalesce(
        (SELECT sum(c.delta) FROM project_changes c WHERE c.project_id = p.id), 0
    )::bigint AS total,
    s.paid,
    s.scheduled,
    s.overdue,
    s.next_due
FROM projects p
CROSS JOIN billing_settings b
CROSS JOIN LATERAL (
    SELECT
        coalesce(sum(i.covered), 0)::bigint AS paid,
        coalesce(sum(i.amount) FILTER (WHERE i.removed_at IS NULL), 0)::bigint AS scheduled,
        coalesce(
            sum(i.amount - i.covered) FILTER (
                WHERE i.removed_at IS NULL
                    AND i.due_on < (now() AT TIME ZONE b.time_zone)::date
            ), 0
        )::bigint AS overdue,
        min(i.due_on) FILTER (WHERE i.removed_at IS NULL AND i.covered < i.amount) AS next_due
    FROM (
        SELECT
            n.amount,
            n.due_on,
            n.removed_at,
            coalesce(
                (SELECT sum(a.amount) FROM payment_allocations a WHERE a.instalment_id = n.id), 0
            ) AS covered
        FROM instalments n
        WHERE n.project_id = p.id
    ) i
) s;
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
