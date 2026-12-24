use arknox_api::{
    billing::{self, Posting},
    models::{balance_entries, instalments, project_payments},
    views::billing::clients_by_id,
};
use loco_rs::Error;
use sea_orm::{EntityTrait, TransactionTrait};
use serial_test::serial;

use super::billing_support::{balance, database, number, organization, run};

fn posting(organization: i64, amount: i64) -> Posting<'static> {
    Posting {
        organization_id: organization,
        currency: "INR",
        kind: "adjustment",
        amount,
        payment: None,
        subject: None,
        reason: Some("because".to_owned()),
        actor: None,
        request_key: None,
        source_key: None,
    }
}

fn code(error: Error) -> String {
    match error {
        Error::CustomError(_, detail) => detail.error.unwrap_or_default(),
        other => panic!("not a coded error: {other}"),
    }
}

#[tokio::test]
#[serial]
async fn an_entry_stays_within_the_caps() {
    let db = database().await;
    let organization = organization(&db).await;
    let txn = db.begin().await.unwrap();
    for amount in [0, 10_000_000_000_001, -10_000_000_000_001, i64::MIN] {
        let error = billing::post(&txn, posting(organization, amount))
            .await
            .unwrap_err();
        assert_eq!(code(error), "invalid_amount", "{amount}");
    }
    let error = billing::post(&txn, posting(organization, -1))
        .await
        .unwrap_err();
    assert_eq!(code(error), "insufficient_balance");
    txn.commit().await.unwrap();

    run(
        &db,
        &format!(
            "INSERT INTO balance_entries (organization_id, currency, kind, amount) \
             VALUES ({organization}, 'INR', 'deposit', 8999999999999999)"
        ),
    )
    .await;
    let txn = db.begin().await.unwrap();
    let error = billing::post(&txn, posting(organization, 2))
        .await
        .unwrap_err();
    assert_eq!(code(error), "invalid_amount");
    billing::post(&txn, posting(organization, 1)).await.unwrap();
    txn.commit().await.unwrap();
    assert_eq!(
        balance(&db, organization, "INR").await,
        9_000_000_000_000_000
    );
}

#[tokio::test]
#[serial]
async fn an_entry_cannot_name_a_payment_of_another_organization() {
    let db = database().await;
    let theirs = organization(&db).await;
    let mine = organization(&db).await;
    let project = number(
        &db,
        &format!(
            "INSERT INTO projects (organization_id, name, currency, initial_amount, tax_rate_bp, \
             status, request_key, by_pid, by_name) VALUES ({theirs}, 'Site', 'INR', 100, 0, \
             'ongoing', gen_random_uuid(), gen_random_uuid(), 'Riya') RETURNING id"
        ),
    )
    .await;
    let instalment = number(
        &db,
        &format!(
            "INSERT INTO instalments (project_id, title, amount) VALUES ({project}, 'A', 100) \
             RETURNING id"
        ),
    )
    .await;
    super::billing_support::commit(
        &db,
        &format!(
            "INSERT INTO project_payments (project_id, currency, amount, tax, tax_rate_bp, \
             method, paid_on) VALUES ({project}, 'INR', 100, 0, 0, 'cash', now()::date); \
             INSERT INTO payment_allocations (payment_id, instalment_id, project_id, amount, tax) \
             SELECT id, {instalment}, {project}, 100, 0 FROM project_payments"
        ),
    )
    .await
    .unwrap();
    let payment = project_payments::Entity::find()
        .one(&db)
        .await
        .unwrap()
        .unwrap();

    let txn = db.begin().await.unwrap();
    let mut entry = posting(mine, 100);
    entry.payment = Some(&payment);
    assert!(billing::post(&txn, entry).await.is_err());
    let mut entry = posting(theirs, 100);
    entry.payment = Some(&payment);
    billing::post(&txn, entry).await.unwrap();
    txn.commit().await.unwrap();
    assert_eq!(
        balance_entries::Entity::find()
            .all(&db)
            .await
            .unwrap()
            .len(),
        1
    );
}

/// `PostgreSQL` takes at most 65,535 bound values in a statement; the lists of ids the billing
/// pages read by can grow past that.
#[tokio::test]
#[serial]
async fn records_are_read_by_more_ids_than_a_statement_may_bind() {
    let db = database().await;
    let ids: Vec<i64> = (1..=70_000).collect();
    let live = instalments::Model::live_of(&db, ids.clone()).await.unwrap();
    assert_eq!(live.len(), 0);
    let payments = project_payments::Model::of_projects(&db, ids.clone())
        .await
        .unwrap();
    assert_eq!(payments.len(), 0);
    assert!(clients_by_id(&db, ids).await.unwrap().is_empty());
}
