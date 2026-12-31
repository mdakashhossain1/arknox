use arknox_api::app::App;
use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use uuid::Uuid;

use super::support::{
    admin, audits, balance, change_balance, count, customer, day, fresh_code, line, number, ok,
    org, owner,
};
use crate::requests::admin::support::{environment, wrong_code};

#[tokio::test]
#[serial]
async fn an_owner_adjusts_and_refunds_a_balance_with_a_code() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (_, client) = customer(&server, "client@example.org").await;

        ok(change_balance(&server, &ctx, &mut owner, &client, "adjustment", "INR", 1_000).await);
        ok(change_balance(&server, &ctx, &mut owner, &client, "refund", "INR", 400).await);
        assert_eq!(balance(&ctx, &client, "INR").await, 600);

        change_balance(&server, &ctx, &mut owner, &client, "refund", "INR", 601)
            .await
            .refused(409, "insufficient_balance");
        change_balance(&server, &ctx, &mut owner, &client, "adjustment", "INR", -601)
            .await
            .refused(409, "insufficient_balance");
        change_balance(&server, &ctx, &mut owner, &client, "refund", "USD", 1)
            .await
            .refused(409, "insufficient_balance");
        for (kind, amount) in [
            ("adjustment", 0),
            ("refund", -5),
            ("adjustment", 10_000_000_000_001),
            ("adjustment", i64::MIN),
        ] {
            change_balance(&server, &ctx, &mut owner, &client, kind, "INR", amount)
                .await
                .refused(400, "invalid_amount");
        }
        change_balance(&server, &ctx, &mut owner, &client, "adjustment", "BTC", 5)
            .await
            .refused(400, "invalid_currency");
        change_balance(&server, &ctx, &mut owner, &client, "deposit", "INR", 5)
            .await
            .refused(400, "invalid_request");

        assert_eq!(count(&ctx, "balance_entries").await, 2);
        assert_eq!(audits(&ctx, "balance_adjusted").await, 1);
        assert_eq!(audits(&ctx, "balance_refunded").await, 1);
        assert_eq!(
            number(
                &ctx,
                "SELECT count(*) FROM audit_logs a JOIN organizations o ON o.id = a.organization_id \
                 WHERE a.action = 'balance_refunded' AND a.amount = -400 AND a.currency = 'INR' \
                 AND a.balance_before = 1000 AND a.balance_after = 600 AND a.reason IS NOT NULL \
                 AND a.staff_id IS NOT NULL",
            )
            .await,
            1
        );

        let summaries = ok(owner.get(&server, &admin("balances")).await);
        assert_eq!(summaries[0]["client"]["pid"], client.as_str());
        assert_eq!(summaries[0]["client"]["email"], "client@example.org");
        assert_eq!(summaries[0]["client"]["customer"], true);
        assert_eq!(summaries[0]["balances"], json!([{ "currency": "INR", "amount": 600 }]));

        let one = ok(owner.get(&server, &admin(&format!("balances/{client}"))).await);
        assert_eq!(one["autoPay"], json!({ "hosting": true, "projects": true }));
        assert_eq!(one["entries"][0]["kind"], "refund");
        assert_eq!(one["entries"][0]["amount"], -400);
        assert_eq!(one["entries"][0]["after"], 600);
        assert_eq!(one["entries"][0]["by"], "Test Person");
        assert_eq!(one["entries"][0]["reason"], "Money received in advance");
        assert_eq!(one["entries"][1]["after"], 1_000);

        let clients = ok(owner.get(&server, &admin("clients")).await);
        assert_eq!(line(&clients, "pid", &client)["name"], "Asha Studio");

        for path in [
            format!("balances/{}", Uuid::new_v4()),
            "balances/not-a-pid".to_owned(),
        ] {
            owner.get(&server, &admin(&path)).await.refused(404, "not_found");
        }
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_wrong_or_used_code_changes_nothing() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (_, client) = customer(&server, "client@example.org").await;
        let path = admin(&format!("balances/{client}/changes"));
        let body = |code: String| {
            json!({ "kind": "adjustment", "currency": "INR", "amount": 5, "reason": "Opening", "code": code })
        };

        owner
            .post_once(&server, &path, Uuid::new_v4(), body(wrong_code()))
            .await
            .refused(400, "invalid_code");
        assert_eq!(count(&ctx, "balance_entries").await, 0);

        let code = fresh_code(&ctx).await;
        ok(owner
            .post_once(&server, &path, Uuid::new_v4(), body(code.clone()))
            .await);
        owner
            .post_once(&server, &path, Uuid::new_v4(), body(code))
            .await
            .refused(400, "invalid_code");
        assert_eq!(count(&ctx, "balance_entries").await, 1);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_repeated_balance_change_is_applied_once() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (_, client) = customer(&server, "client@example.org").await;
        let path = admin(&format!("balances/{client}/changes"));
        let key = Uuid::new_v4();
        let body = |amount: i64, currency: &str, code: String| {
            json!({ "kind": "adjustment", "currency": currency, "amount": amount, "reason": "Opening", "code": code })
        };

        let code = fresh_code(&ctx).await;
        ok(owner.post_once(&server, &path, key, body(500, "INR", code)).await);
        let code = fresh_code(&ctx).await;
        ok(owner.post_once(&server, &path, key, body(500, "INR", code)).await);
        assert_eq!(balance(&ctx, &client, "INR").await, 500);

        for (amount, currency) in [(501, "INR"), (500, "USD")] {
            let code = fresh_code(&ctx).await;
            owner
                .post_once(&server, &path, key, body(amount, currency, code))
                .await
                .refused(409, "idempotency_mismatch");
        }
        owner
            .post(&server, &path, body(500, "INR", fresh_code(&ctx).await))
            .await
            .refused(400, "invalid_request");
        assert_eq!(count(&ctx, "balance_entries").await, 1);
        assert_eq!(audits(&ctx, "balance_adjusted").await, 1);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_customer_sees_the_wallet_and_switches_auto_pay() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (mut browser, client) = customer(&server, "client@example.org").await;

        let today = day(&ctx, 0).await;
        let mut empty = ok(browser.get(&server, &org(&client, "balance")).await);
        let range = empty.as_object_mut().unwrap().remove("range").unwrap();
        assert_eq!(range["preset"], json!("all_time"));
        assert_eq!(range["to"], json!(today));
        assert_eq!(
            empty,
            json!({
                "balances": [], "summary": [], "autoPay": { "hosting": true, "projects": true },
                "gateways": [], "gatewayCurrencies": [], "gatewayOffers": [], "international": false, "deposits": [], "entries": [],
                "billingDay": today,
            })
        );
        assert_eq!(count(&ctx, "billing_profiles").await, 0);

        ok(change_balance(&server, &ctx, &mut owner, &client, "adjustment", "INR", 700).await);
        ok(change_balance(&server, &ctx, &mut owner, &client, "adjustment", "USD", 300).await);
        let wallet = ok(browser.get(&server, &org(&client, "balance")).await);
        assert_eq!(
            wallet["balances"],
            json!([{ "currency": "INR", "amount": 700 }, { "currency": "USD", "amount": 300 }])
        );
        let entry = wallet["entries"][0].as_object().unwrap();
        let mut keys: Vec<&str> = entry.keys().map(String::as_str).collect();
        keys.sort_unstable();
        assert_eq!(keys, ["after", "amount", "at", "currency", "kind", "pid"]);
        let text = wallet.to_string();
        assert!(!text.contains("Test Person") && !text.contains("Money received"));

        let off = json!({ "hosting": false, "projects": false });
        let wallet = ok(browser
            .put(&server, &org(&client, "balance/auto-pay"), off.clone())
            .await);
        assert_eq!(wallet["autoPay"], off);
        ok(browser
            .put(&server, &org(&client, "balance/auto-pay"), off)
            .await);
        assert_eq!(audits(&ctx, "billing.auto_pay_changed").await, 2);
        assert_eq!(
            number(
                &ctx,
                "SELECT count(*) FROM audit_logs WHERE action = 'billing.auto_pay_changed' \
                 AND target IN ('hosting:off', 'projects:off') AND organization_id IS NOT NULL \
                 AND user_id IS NOT NULL",
            )
            .await,
            2
        );

        let listed = ok(owner
            .get(&server, &admin("audit?action=auto_pay_changed"))
            .await);
        assert_eq!(listed["items"].as_array().unwrap().len(), 2);
        browser
            .put(
                &server,
                &org(&client, "balance/auto-pay"),
                json!({ "hosting": true }),
            )
            .await
            .refused(400, "invalid_request");
    })
    .await;
}
