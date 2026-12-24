//! Payments Razorpay took that no balance shows, and how staff end them.

use arknox_api::staff_access::Role;
use loco_rs::{app::AppContext, TestServer};
use sea_orm::ConnectionTrait;
use serde_json::{json, Value};
use serial_test::serial;
use uuid::Uuid;

use super::{
    razorpay::{captured, open, sign, stand_in, webhook, with_razorpay, Mode},
    support::{
        admin, audits, balance, count, covered, customer, day, detail, fresh_code, instalment,
        number, ok, org, owner, project, staff,
    },
};
use crate::requests::admin::support::Browser;

const LIST: &str = "gateway-payments/uncredited";

pub(super) async fn deliver(server: &TestServer, body: &str) {
    assert_eq!(webhook(server, body, &sign(body)).await, 200);
}

pub(super) async fn take(server: &TestServer, payment: &str, order: &str, amount: i64) {
    deliver(
        server,
        &captured("payment.captured", payment, order, amount, "INR"),
    )
    .await;
}

pub(super) fn refund(id: &str, payment: &str, order: &str, amount: i64) -> String {
    json!({ "event": "refund.processed", "payload": {
        "refund": { "entity": { "id": id, "payment_id": payment, "amount": amount,
            "currency": "INR" } },
        "payment": { "entity": { "id": payment, "order_id": order, "captured": true } } } })
    .to_string()
}

/// A client whose order of INR 500.00 was paid by `pay_Fake1` and then by `pay_Fake2`.
pub(super) async fn paid_twice(server: &TestServer) -> (Browser, String) {
    let (mut client, organization) = customer(server, "client@example.org").await;
    ok(open(server, &mut client, &organization, Uuid::new_v4(), 50_000).await);
    take(server, "pay_Fake1", "order_Fake1", 50_000).await;
    take(server, "pay_Fake2", "order_Fake1", 50_000).await;
    (client, organization)
}

async fn listed(server: &TestServer, staff: &mut Browser) -> Vec<Value> {
    ok(staff.get(server, &admin(LIST)).await)
        .as_array()
        .unwrap()
        .clone()
}

fn act(item: &Value, what: &str) -> String {
    admin(&format!(
        "gateway-payments/{}/{what}",
        item["pid"].as_str().unwrap()
    ))
}

async fn attention(server: &TestServer, staff: &mut Browser) -> Value {
    ok(staff.get(server, &admin("overview")).await)["attention"]["uncredited"].clone()
}

async fn source_keys(ctx: &AppContext) -> i64 {
    number(
        ctx,
        "SELECT count(*) FROM balance_entries WHERE source_key = 'razorpay:pay_Fake2'",
    )
    .await
}

#[tokio::test]
#[serial]
async fn finance_adds_a_second_payment_to_the_balance_once() {
    let (url, _) = stand_in(Mode::Answers).await;
    with_razorpay(&url, |server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let mut finance = staff(&server, &ctx, "finance@example.org", Role::Finance).await;
        let mut support = staff(&server, &ctx, "support@example.org", Role::Support).await;
        assert_eq!(
            listed(&server, &mut finance).await,
            Vec::<Value>::new()
        );
        let (mut client, organization) = paid_twice(&server).await;

        let items = listed(&server, &mut finance).await;
        assert_eq!(items.len(), 1);
        let item = &items[0];
        assert_eq!(item["client"]["pid"], organization.as_str());
        assert_eq!(item["payment"], "pay_Fake2");
        assert_eq!(item["paidBy"], "pay_Fake1");
        assert_eq!(item["why"], "order_paid");
        assert_eq!(
            (&item["amount"], &item["asked"], &item["balance"], &item["refunded"]),
            (&json!(50_000), &json!(50_000), &json!(50_000), &json!(0))
        );
        assert_eq!((&item["status"], &item["disputed"]), (&json!("waiting"), &json!(false)));
        assert!(item.get("id").is_none() && item.get("decidedBy").is_none());

        // Counted for those who may see billing, and in the payment settings.
        assert_eq!(attention(&server, &mut finance).await, 1);
        assert_eq!(attention(&server, &mut support).await, Value::Null);
        let settings = ok(owner.get(&server, &admin("settings/payments")).await);
        assert_eq!(settings["razorpay"]["uncredited"], 1);

        let path = act(item, "credit");
        support.get(&server, &admin(LIST)).await.refused(404, "not_found");
        let code = fresh_code(&ctx).await;
        support
            .post(&server, &path, json!({ "code": code }))
            .await
            .refused(404, "not_found");
        finance
            .post(&server, &path, json!({ "code": "000000" }))
            .await
            .refused(400, "invalid_code");
        let long = "x".repeat(501);
        finance
            .post(&server, &path, json!({ "code": code, "note": long }))
            .await
            .refused(400, "invalid_request");
        assert_eq!(balance(&ctx, &organization, "INR").await, 50_000);

        ok(finance
            .post(&server, &path, json!({ "code": code, "note": " Asked by phone " }))
            .await);
        assert_eq!(balance(&ctx, &organization, "INR").await, 100_000);
        assert_eq!(source_keys(&ctx).await, 1);
        assert_eq!(audits(&ctx, "gateway_payment_credited").await, 1);

        // Once: again, as refunded, or by the webhook sent again, nothing more happens.
        for what in ["credit", "refunded"] {
            let code = fresh_code(&ctx).await;
            owner
                .post(
                    &server,
                    &act(item, what),
                    json!({ "code": code, "refund": "rfnd_Fake1" }),
                )
                .await
                .refused(409, "already_decided");
        }
        take(&server, "pay_Fake2", "order_Fake1", 50_000).await;
        assert_eq!(balance(&ctx, &organization, "INR").await, 100_000);
        assert_eq!(audits(&ctx, "gateway_payment_uncredited").await, 1);

        let items = listed(&server, &mut finance).await;
        assert_eq!(items[0]["status"], "credited");
        assert_eq!(items[0]["credited"], 50_000);
        assert_eq!(items[0]["note"], "Asked by phone");
        assert!(items[0]["decidedBy"].is_string() && items[0].get("balance").is_none());
        assert_eq!(attention(&server, &mut finance).await, 0);

        // The client sees a deposit by Razorpay, without the note or who added it.
        let wallet = client.get(&server, &org(&organization, "balance")).await;
        let wallet = ok(wallet);
        assert_eq!(wallet["entries"][0]["kind"], "deposit");
        assert_eq!(wallet["entries"][0]["method"], "razorpay");
        assert!(!wallet.to_string().contains("Asked by phone"));

        // A refund of it now is a refund of a credited payment: marked, nothing deducted.
        deliver(&server, &refund("rfnd_Late1", "pay_Fake2", "order_Fake1", 50_000)).await;
        assert_eq!(balance(&ctx, &organization, "INR").await, 100_000);
        assert_eq!(
            number(&ctx, "SELECT count(*) FROM audit_logs WHERE action = 'gateway_payment_reversed' \
                AND target = 'razorpay refund.processed rfnd_Late1 of pay_Fake2 for order order_Fake1'").await,
            1
        );

        // A decided row is final in the database too.
        for sql in [
            "UPDATE gateway_uncredited SET note = 'x'",
            "DELETE FROM gateway_uncredited",
        ] {
            assert!(ctx.db.execute_unprepared(sql).await.is_err(), "{sql}");
        }
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_payment_refunded_in_razorpay_changes_no_balance() {
    let (url, _) = stand_in(Mode::Answers).await;
    with_razorpay(&url, |server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (_, organization) = paid_twice(&server).await;
        take(&server, "pay_Fake3", "order_Fake1", 50_000).await;
        let items = listed(&server, &mut owner).await;
        assert_eq!(items.len(), 2, "oldest first");
        assert_eq!(items[0]["payment"], "pay_Fake2");

        for wrong in ["", "pay_Fake2", "rfnd_", "rfnd_a b"] {
            owner
                .post(
                    &server,
                    &act(&items[0], "refunded"),
                    json!({ "refund": wrong, "code": fresh_code(&ctx).await }),
                )
                .await
                .refused(400, "invalid_refund");
        }
        let body = |code: String| json!({ "refund": " rfnd_Fake1 ", "code": code });
        ok(owner
            .post(
                &server,
                &act(&items[0], "refunded"),
                body(fresh_code(&ctx).await),
            )
            .await);
        // One refund ends one payment.
        owner
            .post(
                &server,
                &act(&items[1], "refunded"),
                body(fresh_code(&ctx).await),
            )
            .await
            .refused(409, "reference_used");
        assert_eq!(balance(&ctx, &organization, "INR").await, 50_000);
        assert_eq!(count(&ctx, "balance_entries").await, 1);
        assert_eq!(audits(&ctx, "gateway_payment_refunded").await, 1);

        let items = listed(&server, &mut owner).await;
        assert_eq!(items[0]["payment"], "pay_Fake3", "waiting ones first");
        assert_eq!(
            (&items[1]["status"], &items[1]["refund"]),
            (&json!("refunded"), &json!("rfnd_Fake1"))
        );
        for unknown in [Uuid::new_v4().to_string(), "nonsense".to_owned()] {
            owner
                .post(
                    &server,
                    &admin(&format!("gateway-payments/{unknown}/credit")),
                    json!({ "code": fresh_code(&ctx).await }),
                )
                .await
                .refused(404, "not_found");
        }
    })
    .await;
}

#[tokio::test]
#[serial]
async fn only_what_was_not_refunded_can_be_added() {
    let (url, _) = stand_in(Mode::Answers).await;
    with_razorpay(&url, |server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (mut client, organization) = customer(&server, "client@example.org").await;
        ok(open(&server, &mut client, &organization, Uuid::new_v4(), 50_000).await);
        // Two payments of another amount than the order asked. The refund of the first even
        // arrives before the payment itself.
        deliver(
            &server,
            &refund("rfnd_Part1", "pay_Less1", "order_Fake1", 10_000),
        )
        .await;
        take(&server, "pay_Less1", "order_Fake1", 40_000).await;
        take(&server, "pay_Less2", "order_Fake1", 30_000).await;
        let part = refund("rfnd_Part2", "pay_Less1", "order_Fake1", 5_000);
        deliver(&server, &part).await;
        deliver(&server, &part).await;
        // This event leaves the payment out; its own row names the order.
        let mut bare: Value =
            serde_json::from_str(&refund("rfnd_Full1", "pay_Less2", "order_Fake1", 30_000))
                .unwrap();
        bare["payload"].as_object_mut().unwrap().remove("payment");
        deliver(&server, &bare.to_string()).await;
        deliver(
            &server,
            &json!({ "event": "payment.dispute.created", "payload": {
                "dispute": { "entity": { "id": "disp_Fake1", "payment_id": "pay_Less1",
                    "amount": 25_000, "currency": "INR" } },
                "payment": { "entity": { "id": "pay_Less1", "order_id": "order_Fake1",
                    "captured": true } } } })
            .to_string(),
        )
        .await;

        let items = listed(&server, &mut owner).await;
        assert_eq!(items[0]["why"], "amount_differs");
        assert!(items[0].get("paidBy").is_none());
        assert_eq!(
            (
                &items[0]["amount"],
                &items[0]["asked"],
                &items[0]["refunded"]
            ),
            (&json!(40_000), &json!(50_000), &json!(15_000))
        );
        assert_eq!(items[0]["refund"], "rfnd_Part2", "the newest");
        assert_eq!(
            (&items[0]["disputed"], &items[1]["disputed"]),
            (&json!(true), &json!(false))
        );
        assert!(items[0]["refundedAt"].is_string());
        // A part of it came back: that does not end the whole payment.
        owner
            .post(
                &server,
                &act(&items[0], "refunded"),
                json!({ "refund": "rfnd_Part2", "code": fresh_code(&ctx).await }),
            )
            .await
            .refused(409, "partly_refunded");

        owner
            .post(
                &server,
                &act(&items[0], "credit"),
                json!({ "code": fresh_code(&ctx).await }),
            )
            .await
            .refused(409, "payment_disputed");
        assert_eq!(balance(&ctx, &organization, "INR").await, 0);
        assert_eq!(listed(&server, &mut owner).await.len(), 2, "still waiting");
        owner
            .post(
                &server,
                &act(&items[1], "credit"),
                json!({ "code": fresh_code(&ctx).await }),
            )
            .await
            .refused(409, "payment_refunded");

        // The order itself is still open: its right payment is credited as ever.
        take(&server, "pay_Right1", "order_Fake1", 50_000).await;
        assert_eq!(balance(&ctx, &organization, "INR").await, 50_000);
        // The first payment sent again, now that the order is paid, is not a new one.
        take(&server, "pay_Less1", "order_Fake1", 40_000).await;
        assert_eq!(audits(&ctx, "gateway_payment_uncredited").await, 2);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn two_staff_at_once_add_it_once_and_auto_pay_follows() {
    let (url, _) = stand_in(Mode::Answers).await;
    with_razorpay(&url, |server, ctx| async move {
        let mut first = owner(&server, &ctx).await;
        let mut second = staff(&server, &ctx, "finance@example.org", Role::Finance).await;
        let (_, organization) = paid_twice(&server).await;
        let pid = project(&server, &mut first, &organization, "Site", "INR", 900_000).await;
        let today = day(&ctx, 0).await;
        let tax = number(&ctx, "SELECT tax_rate_bp::bigint FROM projects").await;
        // Costs more than the balance alone, and less than with the second payment.
        let due = instalment(&server, &mut first, &pid, "Design", 70_000, Some(&today)).await;
        let cost = 70_000 + (70_000 * tax + 5_000) / 10_000;
        assert!((50_001..=100_000).contains(&cost));

        let items = listed(&server, &mut first).await;
        let path = act(&items[0], "credit");
        let code = fresh_code(&ctx).await;
        let (one, two) = tokio::join!(
            first.post(&server, &path, json!({ "code": code })),
            second.post(&server, &path, json!({ "code": code }))
        );
        let mut answers = [one.status, two.status];
        answers.sort_unstable();
        assert_eq!(answers, [200, 409], "{} {}", one.body, two.body);
        assert_eq!(source_keys(&ctx).await, 1);
        assert_eq!(
            covered(&detail(&server, &mut first, &pid).await, &due),
            70_000
        );
        assert_eq!(balance(&ctx, &organization, "INR").await, 100_000 - cost);
    })
    .await;
}
