use std::{fmt::Debug, future::Future, pin::pin, time::Duration};

use arknox_api::app::App;
use loco_rs::testing::prelude::*;
use sea_orm::{
    ConnectOptions, ConnectionTrait, Database, DatabaseConnection, DatabaseTransaction, DbErr,
    Statement, TransactionTrait,
};
use tokio::time::timeout;

pub async fn database() -> DatabaseConnection {
    let boot = boot_test::<App>().await.unwrap();
    let mut options = ConnectOptions::new(boot.app_context.config.database.uri.clone());
    options
        .max_connections(25)
        .acquire_timeout(Duration::from_secs(20))
        .sqlx_logging(false);
    Database::connect(options).await.unwrap()
}

pub async fn run<C: ConnectionTrait>(db: &C, sql: &str) {
    db.execute_unprepared(sql)
        .await
        .unwrap_or_else(|error| panic!("{sql}: {error}"));
}

pub async fn number<C: ConnectionTrait>(db: &C, sql: &str) -> i64 {
    db.query_one_raw(Statement::from_string(db.get_database_backend(), sql))
        .await
        .unwrap_or_else(|error| panic!("{sql}: {error}"))
        .unwrap_or_else(|| panic!("no row: {sql}"))
        .try_get_by_index(0)
        .unwrap_or_else(|error| panic!("{sql}: {error}"))
}

/// The expected text is part of the assertion, so a missing table cannot pass for a rejection.
#[track_caller]
pub fn assert_rejected<T: Debug>(result: Result<T, DbErr>, expected: &str) {
    match result {
        Ok(value) => panic!("expected a rejection by {expected}, got {value:?}"),
        Err(error) => assert!(
            error.to_string().contains(expected),
            "expected {expected}, got: {error}"
        ),
    }
}

pub async fn rejects<C: ConnectionTrait>(db: &C, sql: &str, expected: &str) {
    assert_rejected(db.execute_unprepared(sql).await, expected);
}

/// Runs `sql` in one transaction and returns the result of the commit.
pub async fn commit(db: &DatabaseConnection, sql: &str) -> Result<(), DbErr> {
    let txn = db.begin().await?;
    txn.execute_unprepared(sql).await?;
    txn.commit().await
}

/// Asserts that `second` waits until `first` commits, then returns what `second` got.
pub async fn blocked_until_commit<F: Future>(first: DatabaseTransaction, second: F) -> F::Output {
    let mut second = pin!(second);
    assert!(
        timeout(Duration::from_millis(400), &mut second)
            .await
            .is_err(),
        "the second transaction did not wait for the first"
    );
    first.commit().await.unwrap();
    second.await
}

pub async fn organization(db: &DatabaseConnection) -> i64 {
    let id = number(
        db,
        "INSERT INTO organizations (pid, name) VALUES (gen_random_uuid(), 'Asha Studio') \
         RETURNING id",
    )
    .await;
    run(
        db,
        &format!("INSERT INTO billing_profiles (organization_id) VALUES ({id})"),
    )
    .await;
    id
}

pub fn entry(organization: i64, currency: &str, kind: &str, amount: i64) -> String {
    let reason = if matches!(kind, "refund" | "adjustment" | "reversal") {
        "'because'"
    } else {
        "NULL"
    };
    format!(
        "INSERT INTO balance_entries (organization_id, currency, kind, amount, reason) \
         VALUES ({organization}, '{currency}', '{kind}', {amount}, {reason})"
    )
}

pub async fn balance(db: &DatabaseConnection, organization: i64, currency: &str) -> i64 {
    number(
        db,
        &format!(
            "SELECT coalesce((SELECT balance_after FROM balance_entries \
             WHERE organization_id = {organization} AND currency = '{currency}' \
             ORDER BY seq DESC LIMIT 1), 0)"
        ),
    )
    .await
}
