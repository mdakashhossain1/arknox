use arknox_api::app::App;
use loco_rs::{boot::run_task, task, testing::prelude::*};
use serde_json::json;
use serial_test::serial;
use uuid::Uuid;

use super::support::{
    admin, audits, balance, change_balance, count, covered, credit, customer, day, detail,
    instalment, number, ok, owner, project, set_auto_pay,
};
use crate::requests::admin::support::environment;

#[tokio::test]
#[serial]
async fn a_credit_pays_due_instalments_oldest_first() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (_, client) = customer(&server, "client@example.org").await;
        let pid = project(&server, &mut owner, &client, "Site", "INR", 9_000_000).await;
        let newer = instalment(&server, &mut owner, &pid, "Newer", 2_000_000, Some(&day(&ctx, 0).await)).await;
        let older = instalment(&server, &mut owner, &pid, "Older", 2_000_000, Some(&day(&ctx, -5).await)).await;

        credit(&server, &ctx, &mut owner, &client, 3_000_000).await;

        assert_eq!(balance(&ctx, &client, "INR").await, 0);
        let project = detail(&server, &mut owner, &pid).await;
        assert_eq!(covered(&project, &older), 2_000_000);
        assert_eq!(covered(&project, &newer), 542_373);
        assert_eq!(number(&ctx, "SELECT tax FROM project_payments WHERE amount = 542373").await, 97_627);
        assert_eq!(audits(&ctx, "balance_deducted").await, 2);
        assert_eq!(
            number(
                &ctx,
                "SELECT count(*) FROM audit_logs WHERE action = 'balance_deducted' AND amount = 2360000 \
                 AND balance_before = 3000000 AND balance_after = 640000 AND staff_id IS NULL \
                 AND actor_name = '' AND organization_id IS NOT NULL",
            )
            .await,
            1
        );
        for payment in project["payments"].as_array().unwrap() {
            assert_eq!(payment["method"], "balance");
            assert_eq!(payment["by"], "");
        }
        assert_eq!(
            count(&ctx, "project_notices WHERE kind = 'payment_received'").await,
            2
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn the_daily_task_pays_once() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (_, client) = customer(&server, "client@example.org").await;
        credit(&server, &ctx, &mut owner, &client, 10_000).await;
        let pid = project(&server, &mut owner, &client, "Site", "INR", 9_000).await;
        instalment(
            &server,
            &mut owner,
            &pid,
            "Tomorrow",
            1_000,
            Some(&day(&ctx, 1).await),
        )
        .await;
        assert_eq!(count(&ctx, "project_payments").await, 0);
        crate::requests::admin::support::sql(&ctx, "UPDATE instalments SET due_on = due_on - 1")
            .await;

        let vars = task::Vars::default();
        let name = "billing_autopay".to_owned();
        let (first, second) = tokio::join!(
            run_task::<App>(&ctx, Some(&name), &vars),
            run_task::<App>(&ctx, Some(&name), &vars),
        );
        first.unwrap();
        second.unwrap();
        run_task::<App>(&ctx, Some(&name), &vars).await.unwrap();

        assert_eq!(count(&ctx, "project_payments").await, 1);
        assert_eq!(balance(&ctx, &client, "INR").await, 10_000 - 1_180);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn only_due_instalments_of_running_projects_are_paid_while_the_switch_is_on() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (mut browser, client) = customer(&server, "client@example.org").await;
        let pid = project(&server, &mut owner, &client, "Site", "INR", 9_000).await;
        let status = admin(&format!("projects/{pid}/status"));
        ok(owner
            .post(&server, &status, json!({ "status": "on_hold" }))
            .await);
        let past = day(&ctx, -1).await;
        let due = instalment(&server, &mut owner, &pid, "Due", 1_000, Some(&past)).await;
        instalment(&server, &mut owner, &pid, "Undated", 1_000, None).await;
        instalment(
            &server,
            &mut owner,
            &pid,
            "Tomorrow",
            1_000,
            Some(&day(&ctx, 1).await),
        )
        .await;
        credit(&server, &ctx, &mut owner, &client, 10_000).await;
        assert_eq!(count(&ctx, "project_payments").await, 0);

        set_auto_pay(&server, &mut browser, &client, false).await;
        ok(owner
            .post(&server, &status, json!({ "status": "completed" }))
            .await);
        assert_eq!(count(&ctx, "project_payments").await, 0);

        set_auto_pay(&server, &mut browser, &client, true).await;
        assert_eq!(count(&ctx, "project_payments").await, 1);
        assert_eq!(
            covered(&detail(&server, &mut owner, &pid).await, &due),
            1_000
        );
        assert_eq!(balance(&ctx, &client, "INR").await, 10_000 - 1_180);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn leaving_hold_and_creating_a_project_pay_what_is_due() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (_, client) = customer(&server, "client@example.org").await;
        credit(&server, &ctx, &mut owner, &client, 10_000).await;
        let pid = project(&server, &mut owner, &client, "Site", "INR", 9_000).await;
        let status = admin(&format!("projects/{pid}/status"));
        ok(owner
            .post(&server, &status, json!({ "status": "on_hold" }))
            .await);
        let past = day(&ctx, -1).await;
        instalment(&server, &mut owner, &pid, "Due", 1_000, Some(&past)).await;
        assert_eq!(count(&ctx, "project_payments").await, 0);
        ok(owner
            .post(&server, &status, json!({ "status": "ongoing" }))
            .await);
        assert_eq!(count(&ctx, "project_payments").await, 1);

        let body = json!({
            "client": { "pid": client }, "name": "Next", "currency": "INR", "amount": 2_000,
            "instalments": [{ "title": "Now", "amount": 2_000, "due": day(&ctx, 0).await }],
        });
        ok(owner
            .post_once(&server, &admin("projects"), Uuid::new_v4(), body)
            .await);
        assert_eq!(balance(&ctx, &client, "INR").await, 10_000 - 1_180 - 2_360);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_balance_pays_only_bills_in_its_own_currency() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (_, client) = customer(&server, "client@example.org").await;
        let past = day(&ctx, -1).await;
        for currency in ["USD", "EUR"] {
            let pid = project(&server, &mut owner, &client, currency, currency, 9_000).await;
            instalment(&server, &mut owner, &pid, "Due", 1_000, Some(&past)).await;
        }

        credit(&server, &ctx, &mut owner, &client, 1_000_000).await;
        assert_eq!(count(&ctx, "project_payments").await, 0);

        ok(change_balance(
            &server,
            &ctx,
            &mut owner,
            &client,
            "adjustment",
            "USD",
            2_000,
        )
        .await);
        assert_eq!(count(&ctx, "project_payments").await, 1);
        assert_eq!(balance(&ctx, &client, "USD").await, 2_000 - 1_180);
        assert_eq!(balance(&ctx, &client, "INR").await, 1_000_000);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn refunds_racing_auto_pay_never_overdraw_the_balance() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (_, client) = customer(&server, "client@example.org").await;
        credit(&server, &ctx, &mut owner, &client, 1_180).await;
        let pid = project(&server, &mut owner, &client, "Site", "INR", 9_000).await;
        instalment(
            &server,
            &mut owner,
            &pid,
            "Due",
            1_000,
            Some(&day(&ctx, 1).await),
        )
        .await;
        crate::requests::admin::support::sql(&ctx, "UPDATE instalments SET due_on = due_on - 1")
            .await;

        let vars = task::Vars::default();
        let name = "billing_autopay".to_owned();
        let (refund, run) = tokio::join!(
            change_balance(&server, &ctx, &mut owner, &client, "refund", "INR", 1_180),
            run_task::<App>(&ctx, Some(&name), &vars),
        );
        run.unwrap();

        let paid = count(&ctx, "project_payments").await;
        if refund.status == 200 {
            assert_eq!(paid, 0, "{}", refund.body);
        } else {
            refund.refused(409, "insufficient_balance");
            assert_eq!(paid, 1);
        }
        assert_eq!(balance(&ctx, &client, "INR").await, 0);
    })
    .await;
}
