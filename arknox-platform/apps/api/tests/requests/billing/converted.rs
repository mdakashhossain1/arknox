//! Test 31 of `billing-backend.md`: auto-pay of US dollar bills from balances in other
//! currencies. Rates are written straight into the table; nothing is fetched.

use arknox_api::app::App;
use loco_rs::{app::AppContext, boot::run_task, task, testing::prelude::*};
use serde_json::json;
use serial_test::serial;
use uuid::Uuid;

use super::support::{
    admin, audits, balance, change_balance, count, covered, customer, day, detail, fresh_code,
    instalment, line, number, ok, org, owner, project, set_auto_pay,
};
use crate::requests::admin::support::{environment, sql};

const UNREACHABLE: &str = "http://127.0.0.1:9/v6/latest/USD";

/// Units of `currency` for one US dollar, in millionths, published `age` ago.
async fn rate(ctx: &AppContext, currency: &str, micros: i64, age: &str) {
    sql(
        ctx,
        &format!(
            "INSERT INTO exchange_rates (currency, per_usd_micros, source, rated_at) \
             VALUES ('{currency}', {micros}, 'exchangerate-api', now() - interval '{age}') \
             ON CONFLICT (currency) DO UPDATE SET per_usd_micros = EXCLUDED.per_usd_micros, \
             rated_at = EXCLUDED.rated_at"
        ),
    )
    .await;
}

const INR_95: i64 = 95_000_000;

#[tokio::test]
#[serial]
async fn a_fresh_rate_pays_a_us_dollar_bill_from_another_balance() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (mut browser, client) = customer(&server, "client@example.org").await;
        let pid = project(&server, &mut owner, &client, "Site", "USD", 100_000).await;
        let due = instalment(&server, &mut owner, &pid, "Design", 10_000, Some(&day(&ctx, 0).await)).await;
        rate(&ctx, "INR", INR_95, "2 hours").await;

        ok(change_balance(&server, &ctx, &mut owner, &client, "adjustment", "INR", 2_000_000).await);

        assert_eq!(covered(&detail(&server, &mut owner, &pid).await, &due), 10_000);
        assert_eq!(balance(&ctx, &client, "INR").await, 2_000_000 - 1_121_000);
        assert_eq!(balance(&ctx, &client, "USD").await, 0);
        assert_eq!(
            number(
                &ctx,
                "SELECT count(*) FROM project_payments WHERE method = 'balance' AND currency = 'USD' \
                 AND amount = 10000 AND tax = 1800 AND charged_currency = 'INR' \
                 AND charged_amount = 1121000 AND fx_rate = 95 AND fx_source = 'exchangerate-api' \
                 AND fx_at IS NOT NULL",
            )
            .await,
            1
        );
        assert_eq!(
            number(
                &ctx,
                "SELECT count(*) FROM audit_logs WHERE action = 'balance_deducted' AND amount = 11800 \
                 AND currency = 'USD' AND balance_before IS NULL \
                 AND target = 'Site; charged INR 11210.00; balance INR 20000.00>8790.00'",
            )
            .await,
            1
        );

        let projects = ok(browser.get(&server, &org(&client, "projects")).await);
        let paid = &line(&projects[0]["instalments"], "pid", &due)["paid"];
        assert_eq!(paid["charged"], json!({ "amount": 1_121_000, "currency": "INR" }));
        assert_eq!(paid["exchangeRate"], 95.0);
        assert_eq!(paid["method"], "balance");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_short_balance_in_another_currency_is_used_completely() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (_, client) = customer(&server, "client@example.org").await;
        let pid = project(&server, &mut owner, &client, "Site", "USD", 100_000).await;
        let due = instalment(
            &server,
            &mut owner,
            &pid,
            "Design",
            10_000,
            Some(&day(&ctx, -1).await),
        )
        .await;
        rate(&ctx, "INR", INR_95, "1 hour").await;

        ok(change_balance(
            &server,
            &ctx,
            &mut owner,
            &client,
            "adjustment",
            "INR",
            500_000,
        )
        .await);

        assert_eq!(
            covered(&detail(&server, &mut owner, &pid).await, &due),
            4_460
        );
        assert_eq!(balance(&ctx, &client, "INR").await, 0);
        assert_eq!(
            number(
                &ctx,
                "SELECT count(*) FROM project_payments WHERE amount = 4460 AND tax = 803 \
                 AND charged_amount = 500000 AND charged_currency = 'INR'",
            )
            .await,
            1
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_stale_future_or_missing_rate_pays_nothing() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (mut browser, client) = customer(&server, "client@example.org").await;
        let pid = project(&server, &mut owner, &client, "Site", "USD", 100_000).await;
        let due = instalment(
            &server,
            &mut owner,
            &pid,
            "Design",
            10_000,
            Some(&day(&ctx, 0).await),
        )
        .await;

        ok(change_balance(
            &server,
            &ctx,
            &mut owner,
            &client,
            "adjustment",
            "INR",
            2_000_000,
        )
        .await);
        assert_eq!(count(&ctx, "project_payments").await, 0);

        for age in ["37 hours", "-1 day"] {
            rate(&ctx, "INR", INR_95, age).await;
            set_auto_pay(&server, &mut browser, &client, false).await;
            set_auto_pay(&server, &mut browser, &client, true).await;
            assert_eq!(count(&ctx, "project_payments").await, 0, "rate {age} old");
        }
        assert_eq!(balance(&ctx, &client, "INR").await, 2_000_000);

        rate(&ctx, "INR", INR_95, "35 hours").await;
        set_auto_pay(&server, &mut browser, &client, false).await;
        set_auto_pay(&server, &mut browser, &client, true).await;
        assert_eq!(
            covered(&detail(&server, &mut owner, &pid).await, &due),
            10_000
        );
        assert_eq!(audits(&ctx, "balance_deducted").await, 1);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_bill_in_another_currency_is_never_converted() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (_, client) = customer(&server, "client@example.org").await;
        let pid = project(&server, &mut owner, &client, "Site", "EUR", 100_000).await;
        instalment(
            &server,
            &mut owner,
            &pid,
            "Design",
            10_000,
            Some(&day(&ctx, 0).await),
        )
        .await;
        rate(&ctx, "INR", INR_95, "1 hour").await;
        rate(&ctx, "EUR", 900_000, "1 hour").await;

        ok(change_balance(
            &server,
            &ctx,
            &mut owner,
            &client,
            "adjustment",
            "INR",
            2_000_000,
        )
        .await);
        ok(change_balance(
            &server,
            &ctx,
            &mut owner,
            &client,
            "adjustment",
            "USD",
            20_000,
        )
        .await);

        assert_eq!(count(&ctx, "project_payments").await, 0);
        assert_eq!(balance(&ctx, &client, "INR").await, 2_000_000);
        assert_eq!(balance(&ctx, &client, "USD").await, 20_000);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn the_balance_in_the_bill_s_currency_is_used_first() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (mut browser, client) = customer(&server, "client@example.org").await;
        let pid = project(&server, &mut owner, &client, "Site", "USD", 100_000).await;
        let due = instalment(&server, &mut owner, &pid, "Design", 10_000, Some(&day(&ctx, 0).await)).await;
        rate(&ctx, "INR", INR_95, "1 hour").await;
        set_auto_pay(&server, &mut browser, &client, false).await;
        ok(change_balance(&server, &ctx, &mut owner, &client, "adjustment", "INR", 2_000_000).await);
        ok(change_balance(&server, &ctx, &mut owner, &client, "adjustment", "USD", 5_000).await);

        set_auto_pay(&server, &mut browser, &client, true).await;

        assert_eq!(covered(&detail(&server, &mut owner, &pid).await, &due), 10_000);
        assert_eq!(balance(&ctx, &client, "USD").await, 0);
        // USD 50.00 covered 42.37 with 7.63 tax; the rest cost 57.63 + 10.37 = 68.00.
        assert_eq!(balance(&ctx, &client, "INR").await, 2_000_000 - 646_000);
        assert_eq!(
            number(
                &ctx,
                "SELECT count(*) FROM project_payments WHERE (amount, tax) IN ((4237, 763), (5763, 1037)) \
                 AND (charged_currency IS NULL) = (amount = 4237)",
            )
            .await,
            2
        );
        assert_eq!(
            number(&ctx, "SELECT sum(tax)::bigint FROM project_payments").await,
            1_800
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn reversing_a_converted_deduction_returns_the_money_it_took() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (_, client) = customer(&server, "client@example.org").await;
        let pid = project(&server, &mut owner, &client, "Site", "USD", 100_000).await;
        let due = instalment(&server, &mut owner, &pid, "Design", 10_000, Some(&day(&ctx, 0).await)).await;
        rate(&ctx, "INR", INR_95, "1 hour").await;
        ok(change_balance(&server, &ctx, &mut owner, &client, "adjustment", "INR", 2_000_000).await);
        let project = detail(&server, &mut owner, &pid).await;
        let paid = line(&project["payments"], "method", "balance")["pid"]
            .as_str()
            .unwrap()
            .to_owned();

        let body = json!({ "reason": "Deducted by mistake", "code": fresh_code(&ctx).await });
        let path = admin(&format!("projects/{pid}/payments/{paid}/reversal"));
        ok(owner.post_once(&server, &path, Uuid::new_v4(), body).await);

        assert_eq!(balance(&ctx, &client, "INR").await, 2_000_000);
        assert_eq!(covered(&detail(&server, &mut owner, &pid).await, &due), 0);
        assert_eq!(
            number(
                &ctx,
                "SELECT count(*) FROM audit_logs WHERE action = 'payment_reversed' AND amount = 11800 \
                 AND currency = 'USD' AND target LIKE '%charged INR 11210.00; balance INR 8790.00>20000.00'",
            )
            .await,
            1
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_short_balance_falls_through_to_the_next_currency_in_list_order() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (mut browser, client) = customer(&server, "client@example.org").await;
        let pid = project(&server, &mut owner, &client, "Site", "USD", 100_000).await;
        let due = instalment(&server, &mut owner, &pid, "Design", 10_000, Some(&day(&ctx, 0).await)).await;
        rate(&ctx, "INR", INR_95, "1 hour").await;
        rate(&ctx, "EUR", 900_000, "1 hour").await;
        set_auto_pay(&server, &mut browser, &client, false).await;
        ok(change_balance(&server, &ctx, &mut owner, &client, "adjustment", "EUR", 10_000).await);
        ok(change_balance(&server, &ctx, &mut owner, &client, "adjustment", "INR", 500_000).await);

        set_auto_pay(&server, &mut browser, &client, true).await;

        assert_eq!(covered(&detail(&server, &mut owner, &pid).await, &due), 10_000);
        // INR comes first in the allow-list: it buys 52.63, the rest is 65.37 = EUR 58.83.
        assert_eq!(balance(&ctx, &client, "INR").await, 0);
        assert_eq!(balance(&ctx, &client, "EUR").await, 10_000 - 5_883);
        assert_eq!(
            number(
                &ctx,
                "SELECT count(*) FROM project_payments WHERE (amount, tax, charged_currency, charged_amount) \
                 IN ((4460, 803, 'INR', 500000), (5540, 997, 'EUR', 5883))",
            )
            .await,
            2
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn the_daily_task_pays_same_currency_bills_when_rates_cannot_be_fetched() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (_, client) = customer(&server, "client@example.org").await;
        let inr = project(&server, &mut owner, &client, "Site", "INR", 100_000).await;
        let usd = project(&server, &mut owner, &client, "App", "USD", 100_000).await;
        let tomorrow = day(&ctx, 1).await;
        let local = instalment(&server, &mut owner, &inr, "Design", 1_000, Some(&tomorrow)).await;
        instalment(&server, &mut owner, &usd, "Build", 1_000, Some(&tomorrow)).await;
        ok(change_balance(
            &server,
            &ctx,
            &mut owner,
            &client,
            "adjustment",
            "INR",
            2_000_000,
        )
        .await);
        sql(&ctx, "UPDATE instalments SET due_on = due_on - 1").await;

        let mut offline = ctx.clone();
        if let Some(settings) = offline.config.settings.as_mut() {
            settings["exchange_rate_url"] = json!(UNREACHABLE);
        }
        let name = "billing_autopay".to_owned();
        run_task::<App>(&offline, Some(&name), &task::Vars::default())
            .await
            .unwrap();

        assert_eq!(
            covered(&detail(&server, &mut owner, &inr).await, &local),
            1_000
        );
        assert_eq!(count(&ctx, "project_payments").await, 1);
        assert_eq!(count(&ctx, "exchange_rates").await, 0);
    })
    .await;
}
