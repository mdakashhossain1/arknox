use arknox_api::models::_entities::{balance_entries, billing_profiles};
use futures_util::future::join_all;
use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ConnectionTrait, IsolationLevel, TransactionTrait,
};
use serial_test::serial;

use super::billing_support::{
    assert_rejected, balance, blocked_until_commit, database, entry, number, organization, rejects,
    run,
};

const NEVER_NEGATIVE: &str = "balance_entries_balance_after_check";

#[tokio::test]
#[serial]
async fn a_debit_cannot_take_more_than_the_balance() {
    let db = database().await;
    let org = organization(&db).await;

    rejects(&db, &entry(org, "INR", "project", -1), NEVER_NEGATIVE).await;
    run(&db, &entry(org, "INR", "deposit", 1000)).await;
    rejects(&db, &entry(org, "INR", "project", -1001), NEVER_NEGATIVE).await;
    rejects(&db, &entry(org, "USD", "hosting", -1), NEVER_NEGATIVE).await;
    run(&db, &entry(org, "INR", "project", -1000)).await;

    assert_eq!(balance(&db, org, "INR").await, 0);
}

#[tokio::test]
#[serial]
async fn twenty_parallel_debits_stop_at_zero() {
    let db = database().await;
    let org = organization(&db).await;
    run(&db, &entry(org, "INR", "deposit", 1000)).await;

    let debit = entry(org, "INR", "project", -100);
    let results = join_all((0..20).map(|_| db.execute_unprepared(&debit))).await;

    assert_eq!(results.iter().filter(|result| result.is_ok()).count(), 10);
    for result in results.into_iter().filter(Result::is_err) {
        assert_rejected(result, NEVER_NEGATIVE);
    }
    assert_eq!(balance(&db, org, "INR").await, 0);
    assert_eq!(
        number(&db, "SELECT max(seq) FROM balance_entries").await,
        11
    );
}

#[tokio::test]
#[serial]
async fn a_second_debit_waits_for_the_first_and_sees_it() {
    let db = database().await;
    let org = organization(&db).await;
    run(&db, &entry(org, "INR", "deposit", 1000)).await;

    let first = db.begin().await.unwrap();
    run(&first, &entry(org, "INR", "project", -1000)).await;
    let debit = entry(org, "INR", "project", -1);
    let second = blocked_until_commit(first, db.execute_unprepared(&debit)).await;

    assert_rejected(second, NEVER_NEGATIVE);
    assert_eq!(balance(&db, org, "INR").await, 0);
}

#[tokio::test]
#[serial]
async fn a_rolled_back_entry_leaves_no_gap() {
    let db = database().await;
    let org = organization(&db).await;
    let abandoned = db.begin().await.unwrap();
    run(&abandoned, &entry(org, "INR", "deposit", 500)).await;
    abandoned.rollback().await.unwrap();
    run(&db, &entry(org, "INR", "deposit", 100)).await;

    assert_eq!(number(&db, "SELECT seq FROM balance_entries").await, 1);
    assert_eq!(balance(&db, org, "INR").await, 100);
}

#[tokio::test]
#[serial]
async fn a_stale_snapshot_cannot_spend_the_same_money_again() {
    let db = database().await;
    let org = organization(&db).await;
    run(&db, &entry(org, "INR", "deposit", 1000)).await;

    let stale = db
        .begin_with_config(Some(IsolationLevel::RepeatableRead), None)
        .await
        .unwrap();
    number(&stale, "SELECT count(*) FROM balance_entries").await;
    run(&db, &entry(org, "INR", "project", -1000)).await;

    rejects(
        &stale,
        &entry(org, "INR", "project", -1000),
        "balance_entries_sequence",
    )
    .await;
}

#[tokio::test]
#[serial]
async fn the_database_numbers_entries_and_keeps_the_running_sum() {
    let db = database().await;
    let org = organization(&db).await;
    run(
        &db,
        &format!(
            "INSERT INTO balance_entries \
             (organization_id, currency, kind, amount, seq, balance_after) VALUES \
             ({org}, 'INR', 'deposit', 1000, 40, 999999), \
             ({org}, 'INR', 'project', -300, 40, 999999)"
        ),
    )
    .await;
    run(&db, &entry(org, "INR", "extra", 50)).await;
    run(&db, &entry(org, "INR", "refund", -750)).await;

    assert_eq!(
        number(
            &db,
            "SELECT count(*) FROM ( \
             SELECT seq, balance_after, row_number() OVER w AS expected_seq, \
                    sum(amount) OVER w AS expected_balance \
             FROM balance_entries \
             WINDOW w AS (PARTITION BY organization_id, currency ORDER BY id)) entries \
             WHERE seq = expected_seq AND balance_after = expected_balance",
        )
        .await,
        4
    );
    assert_eq!(balance(&db, org, "INR").await, 0);
}

#[tokio::test]
#[serial]
async fn currencies_and_organizations_are_separate() {
    let db = database().await;
    let first = organization(&db).await;
    let second = organization(&db).await;
    run(&db, &entry(first, "INR", "deposit", 1000)).await;
    run(&db, &entry(second, "INR", "deposit", 70)).await;

    rejects(&db, &entry(first, "USD", "project", -1), NEVER_NEGATIVE).await;
    rejects(&db, &entry(second, "INR", "project", -71), NEVER_NEGATIVE).await;
    run(&db, &entry(first, "USD", "deposit", 5)).await;

    assert_eq!(balance(&db, first, "INR").await, 1000);
    assert_eq!(balance(&db, first, "USD").await, 5);
    assert_eq!(balance(&db, second, "INR").await, 70);
    assert_eq!(
        number(&db, "SELECT count(*) FROM balance_entries WHERE seq = 1").await,
        3
    );

    let held = db.begin().await.unwrap();
    run(&held, &entry(first, "INR", "deposit", 1)).await;
    run(&db, &entry(second, "INR", "deposit", 1)).await;
    held.commit().await.unwrap();
}

#[tokio::test]
#[serial]
async fn ledger_entries_cannot_be_changed_or_removed() {
    let db = database().await;
    let org = organization(&db).await;
    run(&db, &entry(org, "INR", "deposit", 1000)).await;

    for statement in [
        "UPDATE balance_entries SET amount = 5",
        "UPDATE balance_entries SET subject = 'x'",
        "DELETE FROM balance_entries",
        "TRUNCATE balance_entries CASCADE",
        "TRUNCATE billing_profiles CASCADE",
    ] {
        rejects(&db, statement, "append only").await;
    }
    rejects(&db, "DELETE FROM billing_profiles", "foreign key").await;
    rejects(&db, "DELETE FROM organizations", "foreign key").await;
    assert_eq!(balance(&db, org, "INR").await, 1000);
}

#[tokio::test]
#[serial]
async fn a_repeated_request_or_gateway_payment_is_refused() {
    let db = database().await;
    let org = organization(&db).await;
    let insert = |column: &str, value: &str| {
        format!(
            "INSERT INTO balance_entries (organization_id, currency, kind, amount, {column}) \
             VALUES ({org}, 'INR', 'deposit', 100, '{value}')"
        )
    };
    let key = "0b0f2a53-35d5-4a53-9a53-1a2b3c4d5e6f";

    run(&db, &insert("request_key", key)).await;
    rejects(
        &db,
        &insert("request_key", key),
        "balance_entries_request_key_key",
    )
    .await;

    let webhook = insert("source_key", "razorpay:pay_1");
    let results = join_all((0..5).map(|_| db.execute_unprepared(&webhook))).await;
    assert_eq!(results.iter().filter(|result| result.is_ok()).count(), 1);
    for result in results.into_iter().filter(Result::is_err) {
        assert_rejected(result, "balance_entries_source_key_key");
    }
    assert_eq!(balance(&db, org, "INR").await, 200);
}

#[tokio::test]
#[serial]
async fn entries_must_be_well_formed() {
    let db = database().await;
    let org = organization(&db).await;
    run(&db, &entry(org, "INR", "deposit", 1000)).await;

    for (statement, constraint) in [
        (
            entry(org, "INR", "deposit", 0),
            "balance_entries_amount_check",
        ),
        (
            entry(org, "INR", "deposit", -1),
            "balance_entries_direction_check",
        ),
        (
            entry(org, "INR", "extra", -1),
            "balance_entries_direction_check",
        ),
        (
            entry(org, "INR", "project", 1),
            "balance_entries_direction_check",
        ),
        (
            entry(org, "INR", "hosting", 1),
            "balance_entries_direction_check",
        ),
        (
            entry(org, "INR", "refund", 1),
            "balance_entries_direction_check",
        ),
        (entry(org, "INR", "bonus", 1), "balance_entries_kind_check"),
        (
            entry(org, "inr", "deposit", 1),
            "balance_entries_currency_check",
        ),
        (
            entry(org, "RUPEE", "deposit", 1),
            "balance_entries_currency_check",
        ),
        (
            entry(org, "INR", "deposit", 9_000_000_000_000_000),
            NEVER_NEGATIVE,
        ),
        (entry(org + 1000, "INR", "deposit", 1), "foreign key"),
    ] {
        rejects(&db, &statement, constraint).await;
    }
    for kind in ["refund", "adjustment", "reversal"] {
        for reason in ["NULL", "'   '"] {
            rejects(
                &db,
                &format!(
                    "INSERT INTO balance_entries (organization_id, currency, kind, amount, reason) \
                     VALUES ({org}, 'INR', '{kind}', -1, {reason})"
                ),
                "balance_entries_reason_check",
            )
            .await;
        }
    }
    run(&db, &entry(org, "INR", "adjustment", -1)).await;
    run(&db, &entry(org, "INR", "reversal", 1)).await;
}

#[tokio::test]
#[serial]
async fn settings_and_profiles_start_with_their_defaults() {
    let db = database().await;
    assert_eq!(
        number(
            &db,
            "SELECT count(*) FROM billing_settings \
             WHERE id = 1 AND tax_rate_bp = 1800 AND time_zone = 'Asia/Kolkata'",
        )
        .await,
        1
    );
    rejects(
        &db,
        "INSERT INTO billing_settings (id, tax_rate_bp) VALUES (2, 1)",
        "billing_settings_single_row",
    )
    .await;
    for (value, constraint) in [
        ("tax_rate_bp = -1", "billing_settings_tax_rate_bp_check"),
        ("tax_rate_bp = 10001", "billing_settings_tax_rate_bp_check"),
        ("time_zone = 'Mars/Olympus'", "time zone"),
    ] {
        rejects(
            &db,
            &format!("UPDATE billing_settings SET {value}"),
            constraint,
        )
        .await;
    }

    let org = organization(&db).await;
    assert_eq!(
        number(
            &db,
            "SELECT count(*) FROM billing_profiles \
             WHERE auto_pay_hosting AND auto_pay_projects",
        )
        .await,
        1
    );
    rejects(
        &db,
        &format!("INSERT INTO billing_profiles (organization_id) VALUES ({org})"),
        "billing_profiles_pkey",
    )
    .await;
}

#[tokio::test]
#[serial]
async fn a_billing_email_belongs_to_one_organization_whatever_its_case() {
    let db = database().await;
    let first = organization(&db).await;
    let second = organization(&db).await;
    let set = |id: i64, email: &str| {
        format!("UPDATE organizations SET billing_email = '{email}' WHERE id = {id}")
    };
    run(&db, &set(first, "a@example.org")).await;

    rejects(
        &db,
        &set(second, "A@Example.org"),
        "idx_organizations_billing_email",
    )
    .await;
}

#[tokio::test]
#[serial]
async fn the_audit_log_can_hold_the_balance_around_a_change() {
    let db = database().await;
    run(
        &db,
        "INSERT INTO audit_logs (action, balance_before, balance_after) \
         VALUES ('balance_adjusted', 100, 90)",
    )
    .await;
    assert_eq!(
        number(&db, "SELECT balance_before - balance_after FROM audit_logs").await,
        10
    );
}

#[tokio::test]
#[serial]
async fn the_entities_leave_the_numbering_to_the_database() {
    let db = database().await;
    let org = organization(&db).await;
    let profile = billing_profiles::ActiveModel {
        organization_id: Set(org + 1),
        ..Default::default()
    };
    assert_rejected(profile.insert(&db).await, "foreign key");

    let row = balance_entries::ActiveModel {
        organization_id: Set(org),
        currency: Set("INR".to_owned()),
        kind: Set("deposit".to_owned()),
        amount: Set(250),
        ..Default::default()
    }
    .insert(&db)
    .await
    .unwrap();

    assert_eq!((row.seq, row.balance_after), (1, 250));
    assert_eq!(row.by_name, "");
    assert!(!row.pid.is_nil());
}
