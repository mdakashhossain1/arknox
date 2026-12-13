use arknox_api::{app::App, models::audit_logs};
use loco_rs::testing::prelude::*;
use sea_orm::{ConnectionTrait, EntityTrait};
use serial_test::serial;

#[tokio::test]
#[serial]
async fn audit_rows_cannot_be_changed_or_removed() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    audit_logs::Model::record(db, None, None, "auth.login", None)
        .await
        .unwrap();

    for statement in [
        "UPDATE audit_logs SET action = 'other'",
        "DELETE FROM audit_logs",
        "TRUNCATE audit_logs",
    ] {
        assert!(db.execute_unprepared(statement).await.is_err());
    }
    let rows = audit_logs::Entity::find().all(db).await.unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].action, "auth.login");
    assert!(!rows[0].pid.is_nil());
}

#[tokio::test]
#[serial]
async fn the_staff_tables_reject_an_unknown_role() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let insert = |role: &str| {
        format!(
            "INSERT INTO staff (pid, email, name, role, invited_at) \
             VALUES (gen_random_uuid(), '{role}@example.org', '', '{role}', now())"
        )
    };
    assert!(db.execute_unprepared(&insert("owner")).await.is_ok());
    assert!(db.execute_unprepared(&insert("intern")).await.is_err());
}
