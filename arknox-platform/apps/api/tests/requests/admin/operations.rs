//! Settings › Payments (Razorpay status) and Operations (background jobs), both Owner only.

use arknox_api::{
    app::App,
    jobs::{self, Kind, NewJob, Schedule},
    staff_access::Role,
};
use loco_rs::{
    app::Hooks, boot::StartMode, environment::Environment, testing::prelude::*, TestServer,
};
use serde_json::{json, Value};
use serial_test::serial;

use super::support::{environment, sql};
use crate::requests::billing::support::{admin, ok, owner, staff};

const PAYMENTS: &str = "settings/payments";
const KEY_ID: &str = "rzp_test_FakeKey000001";
const KEY_SECRET: &str = "fake-key-secret-for-tests";
const WEBHOOK_SECRET: &str = "fake-webhook-secret-for-tests";

/// The test app with these Razorpay settings.
async fn with_razorpay<F, Fut>(razorpay: Value, callback: F)
where
    F: FnOnce(TestServer, loco_rs::app::AppContext) -> Fut,
    Fut: std::future::Future<Output = ()>,
{
    environment();
    let mut config = App::load_config(&Environment::Test).await.unwrap();
    if let Some(settings) = config.settings.as_mut() {
        settings["razorpay"] = razorpay;
    }
    let boot = App::boot(StartMode::ServerOnly, &Environment::Test, config)
        .await
        .unwrap();
    let server = TestServer::new(boot.router.unwrap()).unwrap();
    callback(server, boot.app_context).await;
}

fn turned_on(key_id: &str) -> Value {
    json!({
        "enabled": true,
        "key_id": key_id,
        "key_secret": KEY_SECRET,
        "webhook_secret": WEBHOOK_SECRET,
        "allow_live": true,
        "currencies": "INR, usd",
        "max_amount": 50_000_000,
    })
}

#[track_caller]
fn no_secret_in(body: &Value) {
    let text = body.to_string();
    for secret in [KEY_SECRET, WEBHOOK_SECRET, KEY_ID] {
        assert!(!text.contains(secret), "{secret} leaked in {text}");
    }
    for length in [KEY_SECRET.len(), WEBHOOK_SECRET.len()] {
        assert!(
            !text.contains(&format!(":{length},")) && !text.contains(&format!(":{length}}}")),
            "a secret's length may be in {text}"
        );
    }
}

#[tokio::test]
#[serial]
async fn the_owner_reads_the_razorpay_status_without_any_secret() {
    with_razorpay(turned_on(KEY_ID), |server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let before = ok(owner.get(&server, &admin(PAYMENTS)).await)["razorpay"].clone();
        sql(
            &ctx,
            "INSERT INTO audit_logs (pid, action, created_at, updated_at) VALUES \
             (gen_random_uuid(), 'gateway_payment_uncredited', now(), now()), \
             (gen_random_uuid(), 'gateway_payment_uncredited', now() - interval '40 days', now()), \
             (gen_random_uuid(), 'gateway_project_unpaid', now() - interval '2 days', now())",
        )
        .await;
        let body = ok(owner.get(&server, &admin(PAYMENTS)).await);
        no_secret_in(&body);
        let razorpay = &body["razorpay"];
        assert_eq!(razorpay["on"], true);
        assert_eq!(razorpay["mode"], "test");
        assert_eq!(razorpay["liveAllowed"], true);
        assert_eq!(razorpay["keyIdEnd"], "0001");
        assert_eq!(razorpay["webhookSecretSet"], true);
        assert_eq!(razorpay["webhookPath"], "/api/v1/webhooks/razorpay");
        assert_eq!(razorpay["currencies"], json!(["INR", "USD"]));
        assert_eq!(razorpay["maxAmount"], 50_000_000);
        assert_eq!(
            razorpay["events"],
            json!([
                "payment.captured",
                "order.paid",
                "refund.processed",
                "payment.dispute.created",
                "payment.dispute.lost"
            ])
        );
        let grew =
            |field: &str| razorpay[field].as_i64().unwrap() - before[field].as_i64().unwrap();
        assert_eq!(
            grew("uncredited30d"),
            1,
            "a row older than 30 days is not counted"
        );
        assert_eq!(grew("projectUnpaid30d"), 1);

        for role in [Role::Finance, Role::Support] {
            let mut other = staff(
                &server,
                &ctx,
                &format!("{role:?}@example.org").to_lowercase(),
                role,
            )
            .await;
            other
                .get(&server, &admin(PAYMENTS))
                .await
                .refused(404, "not_found");
        }
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_live_key_reads_as_live() {
    with_razorpay(
        turned_on("rzp_live_FakeLive0009"),
        |server, ctx| async move {
            let mut owner = owner(&server, &ctx).await;
            let body = ok(owner.get(&server, &admin(PAYMENTS)).await);
            assert!(!body.to_string().contains("rzp_live_FakeLive0009"));
            assert_eq!(body["razorpay"]["mode"], "live");
            assert_eq!(body["razorpay"]["keyIdEnd"], "0009");
        },
    )
    .await;
}

#[tokio::test]
#[serial]
async fn while_razorpay_is_off_the_status_says_so_and_nothing_more() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let body = ok(owner.get(&server, &admin(PAYMENTS)).await);
        let razorpay = &body["razorpay"];
        assert_eq!(razorpay["on"], false);
        assert_eq!(razorpay["webhookSecretSet"], false);
        assert!(razorpay.get("mode").is_none());
        assert!(razorpay.get("keyIdEnd").is_none());
        assert!(razorpay.get("maxAmount").is_none());
        assert_eq!(razorpay["currencies"], json!([]));
    })
    .await;
}

#[tokio::test]
#[serial]
async fn the_owner_sees_jobs_and_timed_runs_without_arguments() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        sql(&ctx, "DELETE FROM jobs").await;
        sql(&ctx, "DELETE FROM schedule_runs").await;
        let mut owner = owner(&server, &ctx).await;

        let empty = ok(owner.get(&server, &admin("jobs/summary")).await);
        assert_eq!(empty["counts"], json!({ "failed": 0, "queued": 0, "running": 0, "done": 0 }));
        assert_eq!(empty["runs"], json!([]));
        assert_eq!(empty["noDailyRun26h"], true);
        assert!(empty["kinds"].as_array().unwrap().contains(&json!("mail.quotation")));

        jobs::run_schedule(&ctx, Schedule::Daily).await.unwrap();
        jobs::run_schedule(&ctx, Schedule::Sweep).await.unwrap();
        let failed = jobs::enqueue(
            &ctx.db,
            NewJob::new(Kind::MailStaffLink).unique("secret-unique-key"),
        )
        .await
        .unwrap();
        let long = "x".repeat(400);
        sql(
            &ctx,
            &format!(
                "UPDATE jobs SET status = 'failed', attempts = 5, args = '{{\"staff\":\"hidden-arg\"}}', \
                 last_error = '{long}', finished_at = now() WHERE pid = '{failed}'"
            ),
        )
        .await;

        let summary = ok(owner.get(&server, &admin("jobs/summary")).await);
        assert_eq!(summary["counts"]["failed"], 1);
        // Every task the daily run starts finishes here; the count grows as daily tasks are added.
        let done = summary["counts"]["done"].as_i64().unwrap();
        assert!(done >= 2);
        assert_eq!(summary["noDailyRun26h"], false);
        let runs = summary["runs"].as_array().unwrap();
        assert_eq!(runs.len(), 2);
        assert_eq!((runs[0]["name"].as_str(), runs[0]["outcome"].as_str()), (Some("daily"), Some("ok")));
        assert_eq!(runs[0]["jobsStarted"], done);
        assert_eq!(runs[1]["name"], "sweep");

        let page = ok(owner.get(&server, &admin("jobs?status=failed")).await);
        assert_eq!(page["total"], 1);
        assert_eq!(page["page"], 1);
        let item = &page["items"][0];
        assert_eq!(item["pid"], failed.to_string());
        assert_eq!(item["kind"], "mail.staff_link");
        assert_eq!(item["attempts"], 5);
        assert_eq!(item["lastError"].as_str().unwrap().chars().count(), 301);
        let text = page.to_string();
        assert!(!text.contains("hidden-arg") && !text.contains("secret-unique-key"));
        assert!(item.get("args").is_none() && item.get("uniqueKey").is_none());

        let by_kind = ok(owner.get(&server, &admin("jobs?kind=billing.autopay")).await);
        assert_eq!(by_kind["total"], 1);
        let all = ok(owner.get(&server, &admin("jobs")).await);
        assert_eq!(all["total"], done + 1);
        assert_eq!(all["items"][0]["pid"], failed.to_string(), "newest first");

        for query in ["status=lost", "kind=nope", "page=0", "page=abc"] {
            owner
                .get(&server, &admin(&format!("jobs?{query}")))
                .await
                .refused(400, "invalid_request");
        }
        for role in [Role::Finance, Role::Support] {
            let mut other = staff(&server, &ctx, &format!("{role:?}@example.org").to_lowercase(), role).await;
            for path in ["jobs", "jobs/summary"] {
                other.get(&server, &admin(path)).await.refused(404, "not_found");
            }
        }
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_failed_timed_run_is_written_as_failed() {
    environment();
    request::<App, _, _>(|_server, ctx| async move {
        sql(&ctx, "DELETE FROM schedule_runs").await;
        sql(&ctx, "ALTER TABLE jobs RENAME TO jobs_away").await;
        let run = jobs::run_schedule(&ctx, Schedule::Daily).await;
        sql(&ctx, "ALTER TABLE jobs_away RENAME TO jobs").await;
        assert!(run.is_err());
        let rows = arknox_api::models::schedule_runs::latest(&ctx.db)
            .await
            .unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].outcome.as_deref(), Some("failed"));
        assert_eq!(rows[0].jobs_started, 0);
        assert!(rows[0].finished_at.is_some());
    })
    .await;
}
