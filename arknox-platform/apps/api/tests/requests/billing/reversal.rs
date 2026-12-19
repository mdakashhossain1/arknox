use arknox_api::{app::App, staff_access::Role};
use loco_rs::{app::AppContext, testing::prelude::*, TestServer};
use serde_json::{json, Value};
use serial_test::serial;
use uuid::Uuid;

use super::support::{
    admin, audits, balance, cash, change_balance, count, covered, credit, customer, detail,
    fresh_code, instalment, line, number, ok, owner, project, record, staff,
};
use crate::requests::admin::support::{environment, wrong_code, Answer, Browser};

async fn reverse(
    server: &TestServer,
    ctx: &AppContext,
    owner: &mut Browser,
    project: &str,
    payment: &str,
) -> Answer {
    let body = json!({ "reason": "Recorded on the wrong project", "code": fresh_code(ctx).await });
    let path = admin(&format!("projects/{project}/payments/{payment}/reversal"));
    owner.post_once(server, &path, Uuid::new_v4(), body).await
}

/// The newest payment of a project made by `method` and not itself a reversal.
fn payment(detail: &Value, method: &str) -> String {
    line(&detail["payments"], "method", method)["pid"]
        .as_str()
        .unwrap()
        .to_owned()
}

#[tokio::test]
#[serial]
async fn an_owner_reverses_a_whole_payment_and_frees_its_reference() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let mut finance = staff(&server, &ctx, "money@example.org", Role::Finance).await;
        let (_, client) = customer(&server, "client@example.org").await;
        let pid = project(&server, &mut owner, &client, "Site", "INR", 5_000).await;
        let due = instalment(&server, &mut owner, &pid, "A", 2_000, None).await;
        let mut body = cash(&ctx, &due, 2_500).await;
        body["method"] = json!("cheque");
        body["reference"] = json!("CHQ 1");
        body["code"] = json!(fresh_code(&ctx).await);
        ok(record(&server, &mut owner, &pid, body.clone()).await);
        let paid = payment(&detail(&server, &mut owner, &pid).await, "cheque");
        let path = admin(&format!("projects/{pid}/payments/{paid}/reversal"));

        reverse(&server, &ctx, &mut finance, &pid, &paid)
            .await
            .refused(404, "not_found");
        owner
            .post_once(&server, &path, Uuid::new_v4(), json!({ "reason": "Wrong", "code": wrong_code() }))
            .await
            .refused(400, "invalid_code");
        let code = fresh_code(&ctx).await;
        owner
            .post_once(&server, &path, Uuid::new_v4(), json!({ "reason": "", "code": code }))
            .await
            .refused(400, "invalid_request");
        let other = project(&server, &mut owner, &client, "Other", "INR", 5_000).await;
        reverse(&server, &ctx, &mut owner, &other, &paid)
            .await
            .refused(404, "not_found");
        assert_eq!(count(&ctx, "project_payments").await, 1);

        let key = Uuid::new_v4();
        let code = fresh_code(&ctx).await;
        let undo = json!({ "reason": "Recorded twice", "code": code });
        ok(owner.post_once(&server, &path, key, undo).await);
        let code = fresh_code(&ctx).await;
        ok(owner
            .post_once(&server, &path, key, json!({ "reason": "Recorded twice", "code": code }))
            .await);
        reverse(&server, &ctx, &mut owner, &pid, &paid)
            .await
            .refused(409, "already_reversed");

        assert_eq!(balance(&ctx, &client, "INR").await, 0);
        assert_eq!(count(&ctx, "bank_references").await, 0);
        assert_eq!(audits(&ctx, "payment_reversed").await, 1);
        assert_eq!(
            number(
                &ctx,
                "SELECT count(*) FROM balance_entries e JOIN project_payments p ON p.id = e.payment_id \
                 WHERE e.kind = 'reversal' AND e.amount = -590 AND p.reverses_id IS NOT NULL",
            )
            .await,
            1
        );
        let after = detail(&server, &mut owner, &pid).await;
        assert_eq!(covered(&after, &due), 0);
        let payments = after["payments"].as_array().unwrap();
        assert_eq!(payments.len(), 2);
        let undone = payments.iter().find(|p| p["reverses"] == paid.as_str()).unwrap();
        assert_eq!(undone["amount"], -2_000);
        assert_eq!(undone["tax"], -360);
        assert_eq!(undone["extra"], json!({ "currency": "INR", "amount": -590 }));
        assert_eq!(undone["reason"], "Recorded twice");
        let original = line(&after["payments"], "pid", &paid);
        assert_eq!(original["reversedBy"], undone["pid"]);
        assert_eq!(after["messages"][0]["kind"], "payment_reversed");
        reverse(&server, &ctx, &mut owner, &pid, undone["pid"].as_str().unwrap())
            .await
            .refused(409, "already_reversed");

        body["code"] = json!(fresh_code(&ctx).await);
        ok(record(&server, &mut owner, &pid, body).await);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn tax_stays_exact_after_reversing_an_earlier_part_payment() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (_, client) = customer(&server, "client@example.org").await;
        let pid = project(&server, &mut owner, &client, "Site", "INR", 100).await;
        let due = instalment(&server, &mut owner, &pid, "A", 10, None).await;
        ok(record(&server, &mut owner, &pid, cash(&ctx, &due, 3).await).await);
        let first = payment(&detail(&server, &mut owner, &pid).await, "cash");
        ok(record(&server, &mut owner, &pid, cash(&ctx, &due, 3).await).await);
        ok(reverse(&server, &ctx, &mut owner, &pid, &first).await);
        ok(record(&server, &mut owner, &pid, cash(&ctx, &due, 7).await).await);

        assert_eq!(covered(&detail(&server, &mut owner, &pid).await, &due), 10);
        assert_eq!(
            number(&ctx, "SELECT sum(tax)::bigint FROM payment_allocations").await,
            2
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn extra_money_already_spent_reopens_the_bills_it_paid() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (_, client) = customer(&server, "client@example.org").await;
        let pid = project(&server, &mut owner, &client, "Site", "INR", 100_000).await;
        let wrong = instalment(&server, &mut owner, &pid, "Wrong", 1_000, None).await;
        let past = super::support::day(&ctx, -3).await;
        let older = instalment(&server, &mut owner, &pid, "Older", 500, Some(&past)).await;
        let past = super::support::day(&ctx, -2).await;
        let newer = instalment(&server, &mut owner, &pid, "Newer", 500, Some(&past)).await;

        let mut body = cash(&ctx, &wrong, 2_000).await;
        body["code"] = json!(fresh_code(&ctx).await);
        ok(record(&server, &mut owner, &pid, body).await);
        let first = payment(&detail(&server, &mut owner, &pid).await, "cash");
        assert_eq!(balance(&ctx, &client, "INR").await, 1_180 - 590 - 590);

        ok(reverse(&server, &ctx, &mut owner, &pid, &first).await);

        assert_eq!(balance(&ctx, &client, "INR").await, 0);
        let after = detail(&server, &mut owner, &pid).await;
        for due in [&wrong, &older, &newer] {
            assert_eq!(covered(&after, due), 0);
        }
        assert_eq!(audits(&ctx, "payment_reversed").await, 3);
        assert_eq!(
            number(
                &ctx,
                "SELECT count(*) FROM balance_entries e JOIN project_payments p ON p.id = e.payment_id \
                 WHERE e.kind = 'reversal' AND p.reverses_id IS NOT NULL",
            )
            .await,
            3
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn only_as_many_bills_are_reopened_as_the_money_needs() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (_, client) = customer(&server, "client@example.org").await;
        credit(&server, &ctx, &mut owner, &client, 590).await;
        let pid = project(&server, &mut owner, &client, "Site", "INR", 100_000).await;
        let wrong = instalment(&server, &mut owner, &pid, "Wrong", 1_000, None).await;
        let past = super::support::day(&ctx, -1).await;
        let older = instalment(&server, &mut owner, &pid, "Older", 500, Some(&past)).await;
        let newer = instalment(&server, &mut owner, &pid, "Newer", 500, Some(&past)).await;
        let mut body = cash(&ctx, &wrong, 1_500).await;
        body["code"] = json!(fresh_code(&ctx).await);
        ok(record(&server, &mut owner, &pid, body).await);
        let first = payment(&detail(&server, &mut owner, &pid).await, "cash");
        assert_eq!(balance(&ctx, &client, "INR").await, 0);

        ok(reverse(&server, &ctx, &mut owner, &pid, &first).await);

        assert_eq!(balance(&ctx, &client, "INR").await, 0);
        let after = detail(&server, &mut owner, &pid).await;
        assert_eq!(covered(&after, &older), 500);
        assert_eq!(covered(&after, &newer), 0);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_reversal_is_refused_when_the_extra_was_refunded() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (_, client) = customer(&server, "client@example.org").await;
        let pid = project(&server, &mut owner, &client, "Site", "INR", 100_000).await;
        let wrong = instalment(&server, &mut owner, &pid, "Wrong", 1_000, None).await;
        let mut body = cash(&ctx, &wrong, 2_000).await;
        body["code"] = json!(fresh_code(&ctx).await);
        ok(record(&server, &mut owner, &pid, body).await);
        let first = payment(&detail(&server, &mut owner, &pid).await, "cash");
        ok(change_balance(&server, &ctx, &mut owner, &client, "refund", "INR", 1_000).await);

        reverse(&server, &ctx, &mut owner, &pid, &first)
            .await
            .refused(409, "insufficient_balance");
        assert_eq!(count(&ctx, "project_payments").await, 1);
        assert_eq!(balance(&ctx, &client, "INR").await, 180);
        assert_eq!(audits(&ctx, "payment_reversed").await, 0);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn reversing_a_deduction_returns_the_money_to_the_balance() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (_, client) = customer(&server, "client@example.org").await;
        credit(&server, &ctx, &mut owner, &client, 1_000).await;
        let pid = project(&server, &mut owner, &client, "Site", "INR", 100_000).await;
        let past = super::support::day(&ctx, -1).await;
        let due = instalment(&server, &mut owner, &pid, "A", 500, Some(&past)).await;
        let deduction = payment(&detail(&server, &mut owner, &pid).await, "balance");

        ok(reverse(&server, &ctx, &mut owner, &pid, &deduction).await);

        assert_eq!(balance(&ctx, &client, "INR").await, 1_000);
        assert_eq!(covered(&detail(&server, &mut owner, &pid).await, &due), 0);
    })
    .await;
}
