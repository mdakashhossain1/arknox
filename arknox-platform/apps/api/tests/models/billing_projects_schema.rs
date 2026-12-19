use arknox_api::models::{
    _entities::{instalments, payment_allocations, project_payments, projects},
    project_totals,
};
use futures_util::future::join_all;
use migration::{Migrator, MigratorTrait};
use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ConnectionTrait, DatabaseConnection, EntityTrait,
    IsolationLevel, TransactionTrait,
};
use serial_test::serial;

use super::billing_support::{
    assert_rejected, balance, blocked_until_commit, commit, database, entry, number, organization,
    rejects, run,
};

const ALLOCATION_RANGE: &str = "allocation is outside the instalment amount";
const SCHEDULE_TOTAL: &str = "live instalments are above the project total";
const PARTS: &str = "payment does not match its allocations";

struct Project {
    organization: i64,
    id: i64,
}

async fn project(db: &DatabaseConnection, amount: i64) -> Project {
    let organization = organization(db).await;
    let id = number(
        db,
        &format!(
            "INSERT INTO projects \
             (organization_id, name, currency, initial_amount, tax_rate_bp, status, request_key, \
              by_pid, by_name) \
             VALUES ({organization}, 'Shop website', 'INR', {amount}, 1800, 'ongoing', \
                     gen_random_uuid(), gen_random_uuid(), 'Riya') RETURNING id"
        ),
    )
    .await;
    Project { organization, id }
}

async fn instalment(db: &DatabaseConnection, project: &Project, amount: i64) -> i64 {
    number(db, &new_instalment(project, amount)).await
}

fn new_instalment(project: &Project, amount: i64) -> String {
    format!(
        "INSERT INTO instalments (project_id, title, amount) \
         VALUES ({}, 'Design', {amount}) RETURNING id",
        project.id
    )
}

fn change(project: &Project, delta: i64) -> String {
    format!(
        "INSERT INTO project_changes (project_id, delta, reason, request_key, by_pid, by_name) \
         VALUES ({}, {delta}, 'scope', gen_random_uuid(), gen_random_uuid(), 'Riya')",
        project.id
    )
}

fn new_payment(project: &Project, amount: i64, tax: i64) -> String {
    format!(
        "INSERT INTO project_payments \
         (project_id, currency, amount, tax, tax_rate_bp, method, paid_on) \
         VALUES ({}, 'INR', {amount}, {tax}, 1800, 'cash', CURRENT_DATE) RETURNING id",
        project.id
    )
}

fn allocation(payment: &str, instalment: i64, project: &Project, amount: i64, tax: i64) -> String {
    format!(
        "INSERT INTO payment_allocations (payment_id, instalment_id, project_id, amount, tax) \
         VALUES ({payment}, {instalment}, {}, {amount}, {tax})",
        project.id
    )
}

/// One transaction writes the payment and its allocation, as the application does.
async fn pay(db: &DatabaseConnection, project: &Project, instalment: i64, amount: i64) -> i64 {
    let tax = amount * 18 / 100;
    let txn = db.begin().await.unwrap();
    let payment = number(&txn, &new_payment(project, amount, tax)).await;
    run(
        &txn,
        &allocation(&payment.to_string(), instalment, project, amount, tax),
    )
    .await;
    txn.commit().await.unwrap();
    payment
}

/// An allocation whose payment matches it, so only the instalment rules can refuse it.
fn whole_payment(project: &Project, instalment: i64, amount: i64) -> String {
    format!(
        "WITH payment AS ({}) \
         INSERT INTO payment_allocations (payment_id, instalment_id, project_id, amount, tax) \
         SELECT id, {instalment}, {}, {amount}, 0 FROM payment",
        new_payment(project, amount, 0),
        project.id
    )
}

fn reversal_of(payment: i64) -> String {
    format!(
        "INSERT INTO project_payments \
         (project_id, currency, amount, tax, tax_rate_bp, method, paid_on, reverses_id, reason) \
         SELECT project_id, currency, -amount, -tax, tax_rate_bp, method, CURRENT_DATE, id, \
                'wrong project' \
         FROM project_payments WHERE id = {payment} RETURNING id"
    )
}

fn mirrored_allocations(reversal: i64, payment: i64) -> String {
    format!(
        "INSERT INTO payment_allocations (payment_id, instalment_id, project_id, amount, tax) \
         SELECT {reversal}, instalment_id, project_id, -amount, -tax \
         FROM payment_allocations WHERE payment_id = {payment}"
    )
}

async fn covered(db: &DatabaseConnection, instalment: i64) -> i64 {
    number(
        db,
        &format!(
            "SELECT coalesce(sum(amount), 0)::bigint FROM payment_allocations \
             WHERE instalment_id = {instalment}"
        ),
    )
    .await
}

#[tokio::test]
#[serial]
async fn money_records_cannot_be_changed_or_removed() {
    let db = database().await;
    let project = project(&db, 1000).await;
    let due = instalment(&db, &project, 400).await;
    pay(&db, &project, due, 100).await;
    run(&db, &change(&project, 50)).await;

    for table in ["project_payments", "payment_allocations", "project_changes"] {
        let column = if table == "project_changes" {
            "delta = 1"
        } else {
            "amount = 1"
        };
        for statement in [
            format!("UPDATE {table} SET {column}"),
            format!("DELETE FROM {table}"),
            format!("TRUNCATE {table} CASCADE"),
        ] {
            rejects(&db, &statement, "append only").await;
        }
    }
    for statement in ["TRUNCATE projects CASCADE", "TRUNCATE instalments CASCADE"] {
        rejects(&db, statement, "cannot be").await;
    }
    assert!(db
        .execute_unprepared("TRUNCATE organizations CASCADE")
        .await
        .is_err());
    assert_eq!(covered(&db, due).await, 100);
}

#[tokio::test]
#[serial]
async fn an_instalment_cannot_be_covered_beyond_its_amount() {
    let db = database().await;
    let project = project(&db, 1000).await;
    let due = instalment(&db, &project, 400).await;

    assert_rejected(
        commit(&db, &whole_payment(&project, due, 401)).await,
        ALLOCATION_RANGE,
    );
    pay(&db, &project, due, 300).await;
    assert_rejected(
        commit(&db, &whole_payment(&project, due, 101)).await,
        ALLOCATION_RANGE,
    );
    pay(&db, &project, due, 100).await;
    assert_rejected(
        commit(&db, &whole_payment(&project, due, 1)).await,
        ALLOCATION_RANGE,
    );
    assert_eq!(covered(&db, due).await, 400);
}

#[tokio::test]
#[serial]
async fn a_second_full_payment_waits_for_the_first_and_is_refused() {
    let db = database().await;
    let project = project(&db, 1000).await;
    let due = instalment(&db, &project, 400).await;

    let first = db.begin().await.unwrap();
    run(&first, &whole_payment(&project, due, 400)).await;
    let again = whole_payment(&project, due, 400);
    let second = blocked_until_commit(first, commit(&db, &again)).await;

    assert_rejected(second, ALLOCATION_RANGE);
    assert_eq!(covered(&db, due).await, 400);
}

#[tokio::test]
#[serial]
async fn parallel_payments_never_cover_more_than_the_instalment() {
    let db = database().await;
    let project = project(&db, 1000).await;
    let due = instalment(&db, &project, 400).await;

    let part = whole_payment(&project, due, 100);
    let results = join_all((0..10).map(|_| commit(&db, &part))).await;

    assert_eq!(results.iter().filter(|result| result.is_ok()).count(), 4);
    for result in results.into_iter().filter(Result::is_err) {
        assert_rejected(result, ALLOCATION_RANGE);
    }
    assert_eq!(covered(&db, due).await, 400);
}

#[tokio::test]
#[serial]
async fn money_is_not_written_from_a_repeatable_read_snapshot() {
    let db = database().await;
    let project = project(&db, 1000).await;
    let due = instalment(&db, &project, 400).await;

    for statement in [
        whole_payment(&project, due, 100),
        new_instalment(&project, 100),
        change(&project, -100),
    ] {
        let txn = db
            .begin_with_config(Some(IsolationLevel::RepeatableRead), None)
            .await
            .unwrap();
        let result = match txn.execute_unprepared(&statement).await {
            Ok(_) => txn.commit().await,
            Err(error) => Err(error),
        };
        assert_rejected(result, "repeatable read");
    }
}

#[tokio::test]
#[serial]
async fn a_payment_must_match_its_allocations() {
    let db = database().await;
    let project = project(&db, 1000).await;
    let due = instalment(&db, &project, 400).await;

    assert_rejected(commit(&db, &new_payment(&project, 100, 18)).await, PARTS);
    for (amount, tax) in [(99, 18), (101, 18), (100, 17)] {
        let txn = db.begin().await.unwrap();
        let payment = number(&txn, &new_payment(&project, 100, 18)).await;
        run(
            &txn,
            &allocation(&payment.to_string(), due, &project, amount, tax),
        )
        .await;
        assert_rejected(txn.commit().await, PARTS);
    }

    let payment = pay(&db, &project, due, 100).await;
    let other = instalment(&db, &project, 200).await;
    assert_rejected(
        commit(
            &db,
            &allocation(&payment.to_string(), other, &project, 50, 0),
        )
        .await,
        PARTS,
    );
    assert_rejected(
        commit(&db, &allocation(&payment.to_string(), due, &project, 1, 0)).await,
        "payment_allocations_payment_instalment",
    );
    assert_eq!(covered(&db, due).await, 100);
    assert_eq!(covered(&db, other).await, 0);
}

#[tokio::test]
#[serial]
async fn money_cannot_cross_projects_or_currencies() {
    let db = database().await;
    let shop = project(&db, 1000).await;
    let app = project(&db, 1000).await;
    let in_shop = instalment(&db, &shop, 400).await;
    let in_app = instalment(&db, &app, 400).await;
    let shop_payment = pay(&db, &shop, in_shop, 100).await.to_string();

    for statement in [
        allocation(&shop_payment, in_app, &shop, 1, 0),
        allocation(&shop_payment, in_app, &app, 1, 0),
    ] {
        assert_rejected(commit(&db, &statement).await, "foreign key");
    }
    rejects(
        &db,
        &new_payment(&shop, 1, 0).replace("'INR'", "'USD'"),
        "foreign key",
    )
    .await;
}

#[tokio::test]
#[serial]
async fn payments_must_be_well_formed() {
    let db = database().await;
    let project = project(&db, 1000).await;
    let due = instalment(&db, &project, 400).await;
    let with = |columns: &str, values: &str| {
        format!(
            "INSERT INTO project_payments \
             (project_id, currency, amount, tax, tax_rate_bp, method, paid_on, {columns}) \
             VALUES ({}, 'INR', 100, 18, 1800, 'cash', CURRENT_DATE, {values})",
            project.id
        )
    };

    for (statement, constraint) in [
        (
            new_payment(&project, 0, 0),
            "project_payments_direction_check",
        ),
        (
            new_payment(&project, -1, 0),
            "project_payments_direction_check",
        ),
        (
            new_payment(&project, 1, -1),
            "project_payments_direction_check",
        ),
        (
            with("charged_currency, charged_amount", "'USD', 5"),
            "project_payments_charged_check",
        ),
        (
            with("fx_rate, fx_source, fx_at", "95, 'x', now()"),
            "project_payments_charged_check",
        ),
        (with("number", "7"), "assigned by the database"),
    ] {
        rejects(&db, &statement, constraint).await;
    }

    let charged = with(
        "charged_currency, charged_amount, fx_rate, fx_source, fx_at, request_key, source_key",
        "'USD', 5, 95, 'staff', now(), '0b0f2a53-35d5-4a53-9a53-1a2b3c4d5e6f', 'razorpay:pay_1'",
    ) + " RETURNING id";
    let txn = db.begin().await.unwrap();
    let payment = number(&txn, &charged).await;
    run(
        &txn,
        &allocation(&payment.to_string(), due, &project, 100, 18),
    )
    .await;
    txn.commit().await.unwrap();

    rejects(
        &db,
        &with("request_key", "'0b0f2a53-35d5-4a53-9a53-1a2b3c4d5e6f'"),
        "project_payments_request_key_key",
    )
    .await;
    rejects(
        &db,
        &with("source_key", "'razorpay:pay_1'"),
        "project_payments_source_key_key",
    )
    .await;
}

#[tokio::test]
#[serial]
async fn a_payment_moves_the_balance_once() {
    let db = database().await;
    let project = project(&db, 1000).await;
    let due = instalment(&db, &project, 400).await;
    let payment = pay(&db, &project, due, 100).await;
    let org = project.organization;
    run(&db, &entry(org, "INR", "deposit", 1000)).await;
    let debit = format!(
        "INSERT INTO balance_entries (organization_id, currency, kind, amount, payment_id) \
         VALUES ({org}, 'INR', 'project', -118, {payment})"
    );

    run(&db, &debit).await;
    rejects(&db, &debit, "balance_entries_payment_kind").await;
    rejects(
        &db,
        &debit.replace(&format!("{payment})"), "999999)"),
        "foreign key",
    )
    .await;
    assert_eq!(balance(&db, org, "INR").await, 882);
}

#[tokio::test]
#[serial]
async fn the_schedule_cannot_pass_the_total() {
    let db = database().await;
    let project = project(&db, 1000).await;
    let due = instalment(&db, &project, 700).await;

    assert_rejected(
        commit(&db, &new_instalment(&project, 301)).await,
        SCHEDULE_TOTAL,
    );
    assert_rejected(
        commit(
            &db,
            &format!("UPDATE instalments SET amount = 1001 WHERE id = {due}"),
        )
        .await,
        SCHEDULE_TOTAL,
    );
    assert_rejected(commit(&db, &change(&project, -301)).await, SCHEDULE_TOTAL);
    assert_rejected(
        commit(&db, &change(&project, -1000)).await,
        "project total must stay above zero",
    );

    run(&db, &change(&project, -300)).await;
    run(
        &db,
        &format!("UPDATE instalments SET removed_at = now() WHERE id = {due}"),
    )
    .await;
    let replacement = instalment(&db, &project, 700).await;
    assert_rejected(
        commit(
            &db,
            &format!("UPDATE instalments SET removed_at = NULL WHERE id = {due}"),
        )
        .await,
        SCHEDULE_TOTAL,
    );

    commit(
        &db,
        &format!(
            "{}; UPDATE instalments SET amount = 800 WHERE id = {replacement}",
            change(&project, 100)
        ),
    )
    .await
    .unwrap();
}

#[tokio::test]
#[serial]
async fn a_reduction_and_an_instalment_cannot_pass_each_other() {
    let db = database().await;
    for reduction_first in [false, true] {
        let project = project(&db, 1000).await;
        let add = new_instalment(&project, 800);
        let reduce = change(&project, -500);
        let (held, waiting) = if reduction_first {
            (reduce, add)
        } else {
            (add, reduce)
        };

        let first = db.begin().await.unwrap();
        run(&first, &held).await;
        run(&first, "SET CONSTRAINTS ALL IMMEDIATE").await;
        let second = blocked_until_commit(first, commit(&db, &waiting)).await;

        assert_rejected(second, SCHEDULE_TOTAL);
    }
}

#[tokio::test]
#[serial]
async fn two_instalments_added_at_once_cannot_pass_the_total() {
    let db = database().await;
    let project = project(&db, 1000).await;
    let add = new_instalment(&project, 600);

    let first = db.begin().await.unwrap();
    run(&first, &add).await;
    run(&first, "SET CONSTRAINTS ALL IMMEDIATE").await;
    let second = blocked_until_commit(first, commit(&db, &add)).await;

    assert_rejected(second, SCHEDULE_TOTAL);
}

#[tokio::test]
#[serial]
async fn a_covered_instalment_is_protected() {
    let db = database().await;
    let project = project(&db, 1000).await;
    let due = instalment(&db, &project, 400).await;
    let update = |set: &str| format!("UPDATE instalments SET {set} WHERE id = {due}");
    pay(&db, &project, due, 100).await;

    rejects(
        &db,
        &update("amount = 99"),
        "instalment amount is below what is covered",
    )
    .await;
    rejects(
        &db,
        &update("removed_at = now()"),
        "a covered instalment cannot be removed",
    )
    .await;
    run(&db, &update("amount = 500")).await;
    run(&db, &update("amount = 100")).await;
    for set in [
        "amount = 101",
        "title = 'Other'",
        "due_on = CURRENT_DATE",
        "removed_at = now()",
    ] {
        rejects(
            &db,
            &update(set),
            "a fully covered instalment cannot be changed",
        )
        .await;
    }
    rejects(
        &db,
        "DELETE FROM instalments",
        "instalments cannot be deleted",
    )
    .await;
}

#[tokio::test]
#[serial]
async fn a_removed_instalment_takes_no_money() {
    let db = database().await;
    let project = project(&db, 1000).await;
    let due = instalment(&db, &project, 400).await;
    let remove = format!("UPDATE instalments SET removed_at = now() WHERE id = {due}");
    run(&db, &remove).await;

    assert_rejected(
        commit(&db, &whole_payment(&project, due, 100)).await,
        "a removed instalment takes no payment",
    );
}

#[tokio::test]
#[serial]
async fn removal_or_reduction_and_payment_wait_for_each_other() {
    let db = database().await;
    let project = project(&db, 1000).await;

    for (set, refused) in [
        (
            "removed_at = now()",
            "a covered instalment cannot be removed",
        ),
        ("amount = 99", "instalment amount is below what is covered"),
    ] {
        let due = instalment(&db, &project, 200).await;
        let first = db.begin().await.unwrap();
        run(&first, &whole_payment(&project, due, 100)).await;
        let update = format!("UPDATE instalments SET {set} WHERE id = {due}");
        let second = blocked_until_commit(first, db.execute_unprepared(&update)).await;
        assert_rejected(second, refused);
    }

    for (set, refused) in [
        (
            "removed_at = now()",
            "a removed instalment takes no payment",
        ),
        ("amount = 99", ALLOCATION_RANGE),
    ] {
        let due = instalment(&db, &project, 200).await;
        let first = db.begin().await.unwrap();
        run(
            &first,
            &format!("UPDATE instalments SET {set} WHERE id = {due}"),
        )
        .await;
        let payment = whole_payment(&project, due, 100);
        let second = blocked_until_commit(first, commit(&db, &payment)).await;
        assert_rejected(second, refused);
    }
}

#[tokio::test]
#[serial]
async fn the_agreed_terms_of_a_project_are_fixed() {
    let db = database().await;
    let project = project(&db, 1000).await;
    let other = organization(&db).await;

    for set in [
        format!("organization_id = {other}"),
        "currency = 'USD'".to_owned(),
        "initial_amount = 2000".to_owned(),
        "tax_rate_bp = 0".to_owned(),
    ] {
        rejects(
            &db,
            &format!("UPDATE projects SET {set} WHERE id = {}", project.id),
            "the agreed terms of a project cannot be changed",
        )
        .await;
    }
    rejects(&db, "DELETE FROM projects", "projects cannot be deleted").await;
    rejects(&db, "DELETE FROM organizations", "foreign key").await;
    run(
        &db,
        "UPDATE projects SET name = 'New', description = 'd', status = 'on_hold'",
    )
    .await;
    rejects(
        &db,
        "UPDATE projects SET status = 'onHold'",
        "projects_status_check",
    )
    .await;
    rejects(
        &db,
        "UPDATE projects SET name = ' x '",
        "projects_name_check",
    )
    .await;
}

#[tokio::test]
#[serial]
async fn schedule_rows_must_be_well_formed() {
    let db = database().await;
    let project = project(&db, 1000).await;

    rejects(
        &db,
        &new_instalment(&project, 0),
        "instalments_amount_check",
    )
    .await;
    rejects(
        &db,
        &new_instalment(&project, 1).replace("'Design'", "''"),
        "instalments_title_check",
    )
    .await;
    rejects(&db, &change(&project, 0), "project_changes_delta_check").await;
    rejects(
        &db,
        &change(&project, 1).replace("'scope'", "'no'"),
        "project_changes_reason_check",
    )
    .await;
}

#[tokio::test]
#[serial]
async fn a_wrong_payment_can_be_reversed_and_recorded_again() {
    let db = database().await;
    let project = project(&db, 1000).await;
    let due = instalment(&db, &project, 400).await;
    let reference = "INSERT INTO bank_references (reference_key, payment_id) VALUES ('UTR1', ";
    let payment = pay(&db, &project, due, 400).await;
    run(&db, &format!("{reference}{payment})")).await;
    let org = project.organization;
    run(&db, &entry(org, "INR", "deposit", 50)).await;

    rejects(&db, &format!("{reference}NULL)"), "bank_references_pkey").await;
    for statement in [
        "DELETE FROM bank_references",
        "UPDATE bank_references SET payment_id = NULL",
        "TRUNCATE bank_references",
    ] {
        rejects(&db, statement, "append only").await;
    }

    let txn = db.begin().await.unwrap();
    let reversal = number(&txn, &reversal_of(payment)).await;
    run(&txn, &mirrored_allocations(reversal, payment)).await;
    run(
        &txn,
        "DELETE FROM bank_references WHERE reference_key = 'UTR1'",
    )
    .await;
    run(
        &txn,
        &format!(
            "INSERT INTO balance_entries \
             (organization_id, currency, kind, amount, reason, payment_id) \
             VALUES ({org}, 'INR', 'reversal', -50, 'wrong project', {reversal})"
        ),
    )
    .await;
    txn.commit().await.unwrap();

    assert_eq!(covered(&db, due).await, 0);
    assert_eq!(balance(&db, org, "INR").await, 0);
    rejects(
        &db,
        &reversal_of(payment),
        "project_payments_reverses_id_key",
    )
    .await;
    rejects(
        &db,
        &reversal_of(reversal),
        "only an unreversed payment can be reversed",
    )
    .await;
    run(
        &db,
        &format!("UPDATE instalments SET title = 'Again' WHERE id = {due}"),
    )
    .await;
    let again = pay(&db, &project, due, 400).await;
    run(&db, &format!("{reference}{again})")).await;
}

#[tokio::test]
#[serial]
async fn a_reversal_mirrors_the_payment_it_reverses() {
    let db = database().await;
    let project = project(&db, 1000).await;
    let first = instalment(&db, &project, 400).await;
    let second = instalment(&db, &project, 400).await;
    let payment = pay(&db, &project, first, 100).await;
    pay(&db, &project, second, 100).await;

    rejects(
        &db,
        &reversal_of(payment).replace("-amount, -tax", "-amount + 1, -tax"),
        "a reversal must take back the whole payment",
    )
    .await;
    rejects(
        &db,
        &reversal_of(payment).replace("'wrong project'", "NULL"),
        "project_payments_direction_check",
    )
    .await;

    let txn = db.begin().await.unwrap();
    let reversal = number(&txn, &reversal_of(payment)).await;
    run(
        &txn,
        &allocation(&reversal.to_string(), second, &project, -100, -18),
    )
    .await;
    assert_rejected(txn.commit().await, PARTS);

    let txn = db.begin().await.unwrap();
    let reversal = number(&txn, &reversal_of(payment)).await;
    assert_rejected(
        txn.execute_unprepared(&allocation(&reversal.to_string(), first, &project, 100, 18))
            .await,
        "allocation direction does not match its payment",
    );
    txn.rollback().await.unwrap();

    let third = instalment(&db, &project, 100).await;
    assert_rejected(
        commit(&db, &whole_payment(&project, third, -1)).await,
        "project_payments_direction_check",
    );
}

#[tokio::test]
#[serial]
async fn the_totals_view_follows_the_records() {
    let db = database().await;
    let project = project(&db, 1000).await;
    let empty = self::project(&db, 500).await;
    let late = instalment(&db, &project, 400).await;
    let later = instalment(&db, &project, 300).await;
    let removed = instalment(&db, &project, 100).await;
    run(
        &db,
        &format!(
            "UPDATE instalments SET due_on = DATE '2020-01-05' WHERE id = {late}; \
             UPDATE instalments SET due_on = DATE '2999-01-05' WHERE id = {later}; \
             UPDATE instalments SET due_on = DATE '2019-01-01', removed_at = now() \
             WHERE id = {removed}"
        ),
    )
    .await;
    run(&db, &change(&project, 250)).await;
    run(&db, &change(&project, -50)).await;
    pay(&db, &project, late, 150).await;

    let totals = project_totals::Entity::find_by_id(project.id)
        .one(&db)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        (totals.total, totals.paid, totals.scheduled, totals.overdue),
        (1200, 150, 700, 250)
    );
    assert_eq!(totals.next_due.unwrap().to_string(), "2020-01-05");

    pay(&db, &project, late, 250).await;
    let totals = project_totals::Entity::find_by_id(project.id)
        .one(&db)
        .await
        .unwrap()
        .unwrap();
    assert_eq!((totals.paid, totals.overdue), (400, 0));
    assert_eq!(totals.next_due.unwrap().to_string(), "2999-01-05");

    let totals = project_totals::Entity::find_by_id(empty.id)
        .one(&db)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        (
            totals.total,
            totals.paid,
            totals.scheduled,
            totals.overdue,
            totals.next_due
        ),
        (500, 0, 0, 0, None)
    );
}

#[tokio::test]
#[serial]
async fn the_entities_leave_numbers_to_the_database() {
    let db = database().await;
    let seeded = project(&db, 1000).await;
    let row = projects::Entity::find_by_id(seeded.id)
        .one(&db)
        .await
        .unwrap()
        .unwrap();
    assert!(!row.pid.is_nil());
    let due = instalments::ActiveModel {
        project_id: Set(seeded.id),
        title: Set("Design".to_owned()),
        amount: Set(100),
        ..Default::default()
    }
    .insert(&db)
    .await
    .unwrap();

    let txn = db.begin().await.unwrap();
    let payment = project_payments::ActiveModel {
        project_id: Set(seeded.id),
        currency: Set("INR".to_owned()),
        amount: Set(100),
        tax: Set(18),
        tax_rate_bp: Set(1800),
        method: Set("cash".to_owned()),
        paid_on: Set(chrono::Utc::now().date_naive()),
        ..Default::default()
    }
    .insert(&txn)
    .await
    .unwrap();
    payment_allocations::ActiveModel {
        payment_id: Set(payment.id),
        instalment_id: Set(due.id),
        project_id: Set(seeded.id),
        amount: Set(100),
        tax: Set(18),
        ..Default::default()
    }
    .insert(&txn)
    .await
    .unwrap();
    txn.commit().await.unwrap();

    assert!(payment.number > 0);
    assert!(!payment.pid.is_nil() && !due.pid.is_nil());
}

#[tokio::test]
#[serial]
async fn the_billing_migrations_can_be_undone_and_redone() {
    let db = database().await;
    // Back to before the first billing migration, however many came after it.
    let names: Vec<String> = Migrator::migrations()
        .iter()
        .map(|migration| migration.name().to_owned())
        .collect();
    let first = names
        .iter()
        .position(|name| name == "m20261213_000002_billing_ledger")
        .unwrap();
    let steps = u32::try_from(names.len() - first).unwrap();
    Migrator::down(&db, Some(steps)).await.unwrap();
    assert_eq!(
        number(
            &db,
            "SELECT count(*) FROM information_schema.tables \
             WHERE table_name IN ('balance_entries', 'projects', 'billing_settings')",
        )
        .await,
        0
    );
    Migrator::up(&db, None).await.unwrap();
    project(&db, 10).await;
}
