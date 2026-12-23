use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// Who bought and downloaded is read from the account by its public id, not kept with the
/// records, so it goes when the account does (`docs/specs/account-extras.md`). A download row
/// stays append only but for that: a client's name may be blanked and their address cleared.
const UP: &str = r"
CREATE OR REPLACE FUNCTION store_downloads_forget_only() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF OLD.by_user_pid IS NULL
        OR to_jsonb(NEW) - 'by_name' - 'ip' IS DISTINCT FROM to_jsonb(OLD) - 'by_name' - 'ip'
        OR NEW.by_name <> ''
        OR NEW.ip IS NOT NULL
    THEN
        RAISE EXCEPTION 'store_downloads is append only';
    END IF;
    RETURN NEW;
END;
$$;
DROP TRIGGER store_downloads_no_update ON store_downloads;
CREATE TRIGGER store_downloads_no_update BEFORE UPDATE ON store_downloads
    FOR EACH ROW EXECUTE FUNCTION store_downloads_forget_only();

-- Accounts that are gone already.
UPDATE projects p SET by_name = '' FROM store_orders o
    WHERE o.project_id = p.id AND NOT EXISTS (SELECT 1 FROM users u WHERE u.pid = p.by_pid);
UPDATE store_orders o SET by_name = ''
    WHERE NOT EXISTS (SELECT 1 FROM users u WHERE u.pid = o.by_user_pid);
UPDATE store_downloads d SET by_name = '', ip = NULL
    WHERE d.by_user_pid IS NOT NULL
        AND NOT EXISTS (SELECT 1 FROM users u WHERE u.pid = d.by_user_pid);
";

const DOWN: &str = r"
DROP TRIGGER store_downloads_no_update ON store_downloads;
CREATE TRIGGER store_downloads_no_update BEFORE UPDATE ON store_downloads
    FOR EACH ROW EXECUTE FUNCTION billing_append_only();
DROP FUNCTION store_downloads_forget_only();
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
