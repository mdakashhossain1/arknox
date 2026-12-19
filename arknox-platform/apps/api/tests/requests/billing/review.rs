use arknox_api::{app::App, billing, staff_access::Role};
use loco_rs::{boot::run_task, task, testing::prelude::*};
use sea_orm::{ConnectionTrait, Statement, TransactionTrait};
use serde_json::{json, Value};
use serial_test::serial;
use uuid::Uuid;

use super::support::{
    admin, audits, balance, cash, change_balance, count, covered, credit, customer, day, detail,
    fresh_code, instalment, line, number, ok, org, owner, project, record, set_auto_pay, staff,
};
use crate::requests::admin::support::{environment, sql, Browser};

async fn text(ctx: &loco_rs::app::AppContext, query: &str) -> Vec<String> {
    ctx.db
        .query_all_raw(Statement::from_string(ctx.db.get_database_backend(), query))
        .await
        .unwrap()
        .iter()
        .map(|row| row.try_get_by_index(0).unwrap())
        .collect()
}

async fn targets(ctx: &loco_rs::app::AppContext, action: &str) -> Vec<String> {
    text(
        ctx,
        &format!("SELECT target FROM audit_logs WHERE action = '{action}' ORDER BY id"),
    )
    .await
}

async fn reverse(
    server: &loco_rs::TestServer,
    ctx: &loco_rs::app::AppContext,
    owner: &mut Browser,
    project: &str,
    payment: &Value,
) -> crate::requests::admin::support::Answer {
    let path = admin(&format!(
        "projects/{project}/payments/{}/reversal",
        payment.as_str().unwrap()
    ));
    let body = json!({ "reason": "Wrong project", "code": fresh_code(ctx).await });
    owner.post_once(server, &path, Uuid::new_v4(), body).await
}

#[tokio::test]
#[serial]
async fn refunded_extra_is_not_taken_from_later_bills() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (_, client) = customer(&server, "client@example.org").await;
        let pid = project(&server, &mut owner, &client, "Site", "INR", 100_000).await;
        let wrong = instalment(&server, &mut owner, &pid, "Wrong", 1_000, None).await;
        let mut body = cash(&ctx, &wrong, 2_000).await;
        body["code"] = json!(fresh_code(&ctx).await);
        ok(record(&server, &mut owner, &pid, body).await);
        let first = detail(&server, &mut owner, &pid).await["payments"][0]["pid"].clone();
        ok(change_balance(&server, &ctx, &mut owner, &client, "refund", "INR", 1_180).await);
        credit(&server, &ctx, &mut owner, &client, 1_180).await;
        let past = day(&ctx, -1).await;
        let unrelated =
            instalment(&server, &mut owner, &pid, "Unrelated", 1_000, Some(&past)).await;

        reverse(&server, &ctx, &mut owner, &pid, &first)
            .await
            .refused(409, "insufficient_balance");

        let after = detail(&server, &mut owner, &pid).await;
        assert_eq!(covered(&after, &unrelated), 1_000);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_doubled_crediting_payment_answers_both_as_recorded() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (_, client) = customer(&server, "client@example.org").await;
        let pid = project(&server, &mut owner, &client, "Site", "INR", 1_000_000).await;
        let path = admin(&format!("projects/{pid}/payments"));
        for round in 0..8 {
            let due = instalment(&server, &mut owner, &pid, &format!("{round}"), 100, None).await;
            let mut body = cash(&ctx, &due, 200).await;
            body["code"] = json!(fresh_code(&ctx).await);
            let mut twin = owner.clone();
            let key = Uuid::new_v4();

            let (first, second) = tokio::join!(
                owner.post_once(&server, &path, key, body.clone()),
                twin.post_once(&server, &path, key, body.clone()),
            );

            println!(
                "round {round}: {} {} / {} {}",
                first.status, first.body, second.status, second.body
            );
            ok(first);
            ok(second);
            sql(&ctx, "UPDATE staff SET failed_code_count = 0").await;
        }
        assert_eq!(count(&ctx, "project_payments").await, 8);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn the_newest_balance_row_is_the_last_one_written() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (mut browser, client) = customer(&server, "client@example.org").await;
        credit(&server, &ctx, &mut owner, &client, 100).await;
        let organization = number(
            &ctx,
            &format!("SELECT id FROM organizations WHERE pid = '{client}'"),
        )
        .await;
        let earlier = ctx.db.begin().await.unwrap();
        earlier.execute_unprepared("SELECT now()").await.unwrap();
        credit(&server, &ctx, &mut owner, &client, 1_000).await;
        let refund = billing::BalanceChange {
            refund: true,
            currency: "INR",
            amount: 1_050,
            reason: "Returned",
        };
        billing::change_balance(
            &earlier,
            billing::Actor::default(),
            organization,
            refund,
            Uuid::new_v4(),
        )
        .await
        .unwrap();
        earlier.commit().await.unwrap();

        let wallet = ok(browser.get(&server, &org(&client, "balance")).await);
        assert_eq!(wallet["entries"][0]["after"], 50);
        let one = ok(owner
            .get(&server, &admin(&format!("balances/{client}")))
            .await);
        assert_eq!(one["entries"][0]["after"], 50);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn charged_money_is_audited_and_reversed_in_full() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (mut browser, client) = customer(&server, "client@example.org").await;
        let pid = project(&server, &mut owner, &client, "Site", "INR", 5_000_000).await;
        let due = instalment(&server, &mut owner, &pid, "Design", 2_000_000, None).await;
        let mut body = cash(&ctx, &due, 2_500_000).await;
        body["charged"] = json!({ "amount": 30_001, "currency": "USD" });
        body["code"] = json!(fresh_code(&ctx).await);
        ok(record(&server, &mut owner, &pid, body).await);
        let paid = detail(&server, &mut owner, &pid).await["payments"][0]["pid"].clone();
        ok(reverse(&server, &ctx, &mut owner, &pid, &paid).await);

        for action in ["payment_recorded", "payment_reversed"] {
            assert_eq!(
                number(
                    &ctx,
                    &format!(
                        "SELECT count(*) FROM audit_logs WHERE action = '{action}' \
                         AND amount = 2950000 AND currency = 'INR' AND balance_before IS NULL"
                    ),
                )
                .await,
                1,
                "{action}"
            );
        }
        assert_eq!(
            targets(&ctx, "payment_recorded").await,
            ["Site; charged USD 300.01; balance USD 0.00>60.00"]
        );
        assert_eq!(
            targets(&ctx, "payment_reversed").await,
            ["Site; charged USD 300.01; balance USD 60.00>0.00"]
        );
        let notices = ok(browser.get(&server, &org(&client, "notifications")).await);
        assert_eq!(
            line(&notices, "kind", "paymentReceived")["amount"],
            2_950_000
        );
        assert_eq!(
            line(&notices, "kind", "paymentReversed")["amount"],
            2_950_000
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_new_project_with_an_advance_pays_the_oldest_bill_first() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (_, client) = customer(&server, "client@example.org").await;
        credit(&server, &ctx, &mut owner, &client, 1_180).await;
        let pid = project(&server, &mut owner, &client, "Old", "INR", 9_000).await;
        let tomorrow = day(&ctx, 1).await;
        let newer = instalment(&server, &mut owner, &pid, "Newer", 1_000, Some(&tomorrow)).await;
        sql(&ctx, "UPDATE instalments SET due_on = due_on - 2").await;

        let body = json!({
            "client": { "pid": client }, "name": "New", "currency": "INR", "amount": 9_000,
            "advance": { "amount": 500, "method": "cash", "title": "Advance" },
            "instalments": [{ "title": "Older", "amount": 1_000, "due": day(&ctx, -5).await }],
        });
        let created = ok(owner
            .post_once(&server, &admin("projects"), Uuid::new_v4(), body)
            .await);

        let old = detail(&server, &mut owner, &pid).await;
        assert_eq!(covered(&old, &newer), 0);
        let new = detail(&server, &mut owner, created["pid"].as_str().unwrap()).await;
        let older = line(&new["instalments"], "title", "Older")["pid"]
            .as_str()
            .unwrap();
        assert_eq!(covered(&new, older), 1_000);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn audit_rows_say_what_changed() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (_, client) = customer(&server, "client@example.org").await;
        let pid = project(&server, &mut owner, &client, "Site", "INR", 100_000).await;
        ok(owner
            .post(
                &server,
                &admin(&format!("projects/{pid}/status")),
                json!({ "status": "on_hold" }),
            )
            .await);
        let due = instalment(
            &server,
            &mut owner,
            &pid,
            "Design",
            2_000,
            Some("2030-01-05"),
        )
        .await;
        let at = admin(&format!("projects/{pid}/instalments/{due}"));
        ok(owner
            .put(&server, &at, json!({ "title": "Build", "amount": 3_000 }))
            .await);
        ok(owner
            .post_once(
                &server,
                &format!("{at}/split"),
                Uuid::new_v4(),
                json!({ "title": "Launch", "amount": 1_000, "due": "2030-02-01" }),
            )
            .await);
        ok(owner.delete(&server, &at).await);
        ok(owner
            .put(&server, &admin("settings/tax"), json!({ "rate": 500 }))
            .await);

        assert_eq!(targets(&ctx, "project_created").await, ["Site; tax 1800"]);
        assert_eq!(
            targets(&ctx, "project_status_changed").await,
            ["Site; ongoing>on_hold"]
        );
        assert_eq!(
            targets(&ctx, "instalments_changed").await,
            [
                "Site; added Design INR 20.00 2030-01-05",
                "Site; Design INR 20.00 2030-01-05>Build INR 30.00 -",
                "Site; split Build INR 30.00 - into INR 20.00 and Launch INR 10.00 2030-02-01",
                "Site; removed Build INR 20.00 -",
            ]
        );
        assert_eq!(targets(&ctx, "settings_updated").await, ["tax 1800>500"]);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn panel_billing_writes_are_rate_limited() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let (browser, client) = customer(&server, "client@example.org").await;
        let cookie = browser.cookie.unwrap();
        let mut statuses = Vec::new();
        for turn in 0..14 {
            let response = server
                .put(&org(&client, "balance/auto-pay"))
                .add_cookie(cookie.clone())
                .add_header("x-test-client-ip", "192.0.2.7")
                .json(&json!({ "hosting": turn % 2 == 0, "projects": true }))
                .await;
            statuses.push(response.status_code().as_u16());
        }
        assert_eq!(statuses[..10], [200; 10]);
        assert_eq!(statuses[10..], [429; 4]);
        assert!(audits(&ctx, "billing.auto_pay_changed").await <= 10);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn payment_numbers_do_not_follow_row_ids() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let mut finance = staff(&server, &ctx, "money@example.org", Role::Finance).await;
        let (_, client) = customer(&server, "client@example.org").await;
        let pid = project(&server, &mut owner, &client, "Site", "INR", 100_000).await;
        let due = instalment(&server, &mut owner, &pid, "Design", 2_000, None).await;
        let mut body = cash(&ctx, &due, 100).await;
        body["method"] = json!("upi");
        body["reference"] = json!("UTR1");
        ok(record(&server, &mut owner, &pid, body.clone()).await);
        record(&server, &mut finance, &pid, body.clone())
            .await
            .refused(409, "reference_used");
        ok(record(&server, &mut owner, &pid, cash(&ctx, &due, 100).await).await);

        let payments = detail(&server, &mut owner, &pid).await["payments"].clone();
        assert_eq!(payments[0]["number"], "PAY-1");
        assert_eq!(payments[1]["number"], "PAY-2");
        assert_eq!(
            number(
                &ctx,
                "SELECT count(*) FROM project_payments WHERE id <= 1000000"
            )
            .await,
            0
        );
        assert_eq!(balance(&ctx, &client, "INR").await, 0);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn reversing_an_unscheduled_payment_removes_the_bill_it_created() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (_, client) = customer(&server, "client@example.org").await;
        let pid = project(&server, &mut owner, &client, "Site", "INR", 100_000).await;
        let body = json!({
            "amount": 1_000, "date": day(&ctx, 0).await, "method": "cash", "title": "Mistake",
        });
        ok(record(&server, &mut owner, &pid, body).await);
        let paid = detail(&server, &mut owner, &pid).await["payments"][0]["pid"].clone();
        ok(reverse(&server, &ctx, &mut owner, &pid, &paid).await);

        let after = detail(&server, &mut owner, &pid).await;
        assert_eq!(after["instalments"], json!([]));
        credit(&server, &ctx, &mut owner, &client, 5_000).await;
        assert_eq!(count(&ctx, "project_payments").await, 2);
        assert_eq!(
            targets(&ctx, "payment_reversed").await,
            ["Site; removed Mistake"]
        );
    })
    .await;
}

fn held<'a>(project: &'a Value, pid: &str) -> &'a Value {
    &line(&project["instalments"], "pid", pid)["held"]
}

#[tokio::test]
#[serial]
async fn bills_left_owed_by_a_reversal_are_held_from_auto_pay() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (mut browser, client) = customer(&server, "client@example.org").await;
        let pid = project(&server, &mut owner, &client, "Site", "INR", 100_000).await;
        let past = day(&ctx, -1).await;
        let design = instalment(&server, &mut owner, &pid, "Design", 1_000, Some(&past)).await;
        let mut body = cash(&ctx, &design, 2_000).await;
        body["code"] = json!(fresh_code(&ctx).await);
        ok(record(&server, &mut owner, &pid, body).await);
        let wrong = detail(&server, &mut owner, &pid).await["payments"][0]["pid"].clone();
        let hosting = instalment(&server, &mut owner, &pid, "Hosting", 1_000, Some(&past)).await;
        assert_eq!(
            covered(&detail(&server, &mut owner, &pid).await, &hosting),
            1_000
        );
        ok(reverse(&server, &ctx, &mut owner, &pid, &wrong).await);

        let untouched = |after: &Value| {
            for bill in [&design, &hosting] {
                assert_eq!(covered(after, bill), 0);
                assert_eq!(held(after, bill), true);
            }
        };
        credit(&server, &ctx, &mut owner, &client, 10_000).await;
        untouched(&detail(&server, &mut owner, &pid).await);
        set_auto_pay(&server, &mut browser, &client, false).await;
        set_auto_pay(&server, &mut browser, &client, true).await;
        run_task::<App>(
            &ctx,
            Some(&"billing_autopay".to_owned()),
            &task::Vars::default(),
        )
        .await
        .unwrap();
        untouched(&detail(&server, &mut owner, &pid).await);
        let panel = ok(browser.get(&server, &org(&client, "projects")).await);
        assert_eq!(held(&panel[0], &design), true);
        assert_eq!(balance(&ctx, &client, "INR").await, 10_000);

        let at = admin(&format!("projects/{pid}/instalments"));
        let release = format!("{at}/{hosting}/release");
        ok(owner.post(&server, &release, json!({})).await);
        let after = detail(&server, &mut owner, &pid).await;
        assert_eq!(covered(&after, &hosting), 1_000);
        assert_eq!(held(&after, &hosting), false);
        assert_eq!(held(&after, &design), true);
        assert_eq!(
            targets(&ctx, "instalments_changed").await.last().unwrap(),
            "Site; released Hosting"
        );

        ok(owner
            .post_once(
                &server,
                &format!("{at}/{design}/split"),
                Uuid::new_v4(),
                json!({ "title": "Rest", "amount": 400, "due": past }),
            )
            .await);
        let split = detail(&server, &mut owner, &pid).await;
        let rest = line(&split["instalments"], "title", "Rest")["pid"]
            .as_str()
            .unwrap();
        assert_eq!(held(&split, rest), true);
        assert_eq!(covered(&split, rest), 0);

        ok(record(&server, &mut owner, &pid, cash(&ctx, &design, 600).await).await);
        let paid = detail(&server, &mut owner, &pid).await;
        assert_eq!(held(&paid, &design), false);
        assert_eq!(held(&paid, rest), true);
    })
    .await;
}
