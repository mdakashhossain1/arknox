//! The shared date range on the staff endpoints: Owner Home, audit and activity.

use arknox_api::{app::App, staff_access::Role};
use chrono::{Datelike, NaiveDate};
use loco_rs::{app::AppContext, testing::prelude::*, TestServer};
use serde_json::{json, Value};
use serial_test::serial;

use super::support::{environment, sql, wrong_code, Browser};
use crate::requests::billing::support::{
    admin, audits, customer, day, fresh_code, ok, owner, staff,
};

const OVERVIEW: &str = "/api/v1/admin/overview";
const AUDIT: &str = "/api/v1/admin/audit";
const ACTIVITY: &str = "/api/v1/admin/activity";

async fn zone(ctx: &AppContext, name: &str) {
    sql(
        ctx,
        &format!("UPDATE billing_settings SET time_zone = '{name}'"),
    )
    .await;
}

async fn today(ctx: &AppContext) -> NaiveDate {
    day(ctx, 0).await.parse().unwrap()
}

fn dates(series: &Value) -> Vec<(String, i64)> {
    series
        .as_array()
        .unwrap()
        .iter()
        .map(|point| {
            (
                point["date"].as_str().unwrap().to_owned(),
                point["count"].as_i64().unwrap(),
            )
        })
        .collect()
}

async fn refusals(browser: &mut Browser, server: &TestServer, base: &str, today: NaiveDate) {
    let later = today.succ_opt().unwrap();
    let cases = [
        ("range=last_4_months", "unknown_range_preset"),
        ("range=all_time", "range_preset_not_allowed"),
        ("from=2020-01-01", "invalid_range"),
        ("to=2020-01-01", "invalid_range"),
        ("from=2020-02-01&to=2020-01-01", "invalid_range"),
        ("from=2020-1-01&to=2020-02-01", "invalid_range"),
        ("from=yesterday&to=today", "invalid_range"),
        ("range=today&from=2020-01-01&to=2020-01-02", "invalid_range"),
        ("from=2010-01-01&to=2020-01-01", "range_too_long"),
    ];
    for (query, code) in cases {
        let answer = browser.get(server, &format!("{base}?{query}")).await;
        if base == OVERVIEW || query != "range=all_time" {
            answer.refused(400, code);
        }
    }
    browser
        .get(
            server,
            &format!("{base}?from={later}&to={}", later.succ_opt().unwrap()),
        )
        .await
        .refused(400, "range_in_future");
}

#[tokio::test]
#[serial]
async fn the_financial_year_start_is_an_owner_setting_that_needs_a_code() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let mut finance = staff(&server, &ctx, "money@example.org", Role::Finance).await;
        let mut help = staff(&server, &ctx, "help@example.org", Role::Support).await;
        let mut anonymous = Browser::default();
        let path = admin("settings/fiscal-year");

        let first = ok(owner.get(&server, &path).await);
        assert_eq!(first["month"], json!(1));
        assert!(first["timeZone"].is_string());
        for who in [&mut finance, &mut help, &mut anonymous] {
            who.get(&server, &path).await.refused(404, "not_found");
            let body = json!({ "month": 4, "code": fresh_code(&ctx).await });
            who.put(&server, &path, body)
                .await
                .refused(404, "not_found");
        }

        for month in [0, 13, -1] {
            let body = json!({ "month": month, "code": fresh_code(&ctx).await });
            owner
                .put(&server, &path, body)
                .await
                .refused(400, "invalid_month");
        }
        let body = json!({ "month": 4, "code": wrong_code() });
        owner
            .put(&server, &path, body)
            .await
            .refused(400, "invalid_code");
        assert_eq!(ok(owner.get(&server, &path).await)["month"], json!(1));
        assert_eq!(audits(&ctx, "settings_updated").await, 0);

        let body = json!({ "month": 4, "code": fresh_code(&ctx).await });
        ok(owner.put(&server, &path, body).await);
        assert_eq!(ok(owner.get(&server, &path).await)["month"], json!(4));
        assert_eq!(audits(&ctx, "settings_updated").await, 1);

        let settings = ok(owner.get(&server, &admin("settings/platform")).await);
        assert_eq!(settings["billing"]["fiscalYearStartMonth"], json!(4));
        let public = server.get("/api/v1/platform").await.json::<Value>();
        assert_eq!(public["fiscal_year_start_month"], json!(4));
        assert!(public["time_zone"].is_string());

        let now = today(&ctx).await;
        let year = if now.month() >= 4 {
            now.year()
        } else {
            now.year() - 1
        };
        let this = ok(owner
            .get(&server, &format!("{OVERVIEW}?range=this_year"))
            .await);
        assert_eq!(this["range"]["from"], json!(format!("{year}-04-01")));
        let last = ok(owner
            .get(&server, &format!("{OVERVIEW}?range=last_year"))
            .await);
        assert_eq!(last["range"]["from"], json!(format!("{}-04-01", year - 1)));
        assert_eq!(last["range"]["to"], json!(format!("{year}-03-31")));
    })
    .await;
}

#[tokio::test]
#[serial]
async fn owner_home_counts_a_range_by_billing_zone_days() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        zone(&ctx, "Asia/Kolkata").await;
        let mut owner = owner(&server, &ctx).await;
        let mut help = staff(&server, &ctx, "help@example.org", Role::Support).await;
        let mut anonymous = Browser::default();
        for (email, at) in [
            ("a@example.org", "2019-12-31 18:29:59+00"),
            ("b@example.org", "2019-12-31 18:30:00+00"),
            ("c@example.org", "2020-01-31 18:29:59+00"),
            ("d@example.org", "2020-01-31 18:30:00+00"),
        ] {
            customer(&server, email).await;
            sql(
                &ctx,
                &format!("UPDATE users SET created_at = '{at}' WHERE email = '{email}'"),
            )
            .await;
        }

        let january = ok(owner
            .get(
                &server,
                &format!("{OVERVIEW}?from=2020-01-01&to=2020-01-31"),
            )
            .await);
        assert_eq!(
            january["range"],
            json!({ "from": "2020-01-01", "to": "2020-01-31", "zone": "Asia/Kolkata",
                    "preset": null, "dateField": "created_at", "bucket": "day" })
        );
        assert_eq!(january["rangeTotals"]["signUps"], json!(2));
        let series = dates(&january["signUps"]);
        assert_eq!(series.len(), 31);
        assert_eq!(series[0], ("2020-01-01".to_owned(), 1));
        assert_eq!(series[30], ("2020-01-31".to_owned(), 1));
        assert_eq!(series.iter().map(|(_, count)| count).sum::<i64>(), 2);
        assert_eq!(january["totals"]["users"], json!(4));

        let year = ok(owner
            .get(
                &server,
                &format!("{OVERVIEW}?from=2020-01-01&to=2020-12-31"),
            )
            .await);
        assert_eq!(year["range"]["bucket"], json!("month"));
        let months = dates(&year["signUps"]);
        assert_eq!(months.len(), 12);
        assert_eq!(months[0], ("2020-01-01".to_owned(), 2));
        assert_eq!(months[1], ("2020-02-01".to_owned(), 1));

        let weeks = ok(owner
            .get(
                &server,
                &format!("{OVERVIEW}?from=2020-01-01&to=2020-01-07&bucket=week"),
            )
            .await);
        assert_eq!(
            dates(&weeks["signUps"]),
            vec![("2019-12-30".to_owned(), 1), ("2020-01-06".to_owned(), 0)]
        );
        owner
            .get(&server, &format!("{OVERVIEW}?bucket=hour"))
            .await
            .refused(400, "invalid_request");

        let now = today(&ctx).await;
        let default = ok(owner.get(&server, OVERVIEW).await);
        assert_eq!(default["range"]["preset"], json!("this_year"));
        assert_eq!(
            default["range"]["from"],
            json!(format!("{}-01-01", now.year()))
        );
        assert_eq!(default["range"]["to"], json!(now.to_string()));
        let last = ok(owner
            .get(&server, &format!("{OVERVIEW}?range=last_year"))
            .await);
        assert_eq!(
            last["range"]["from"],
            json!(format!("{}-01-01", now.year() - 1))
        );
        assert_eq!(
            last["range"]["to"],
            json!(format!("{}-12-31", now.year() - 1))
        );
        let clamped = ok(owner
            .get(
                &server,
                &format!(
                    "{OVERVIEW}?from={}&to={}",
                    day(&ctx, -5).await,
                    day(&ctx, 10).await
                ),
            )
            .await);
        assert_eq!(clamped["range"]["to"], json!(now.to_string()));

        refusals(&mut owner, &server, OVERVIEW, now).await;
        ok(help
            .get(&server, &format!("{OVERVIEW}?range=last_30_days"))
            .await);
        anonymous
            .get(&server, OVERVIEW)
            .await
            .refused(404, "not_found");
    })
    .await;
}

fn failed_sign_ins() -> String {
    "INSERT INTO audit_logs (pid, action, user_id, created_at, updated_at) \
     SELECT gen_random_uuid(), 'auth.login_failed', id, at::timestamptz, now() \
     FROM users, unnest(ARRAY['2019-12-31 18:29:59+00', '2019-12-31 18:30:00+00', \
                              '2020-01-31 18:29:59+00', '2020-01-31 18:30:00+00']) AS at \
     WHERE email = 'a@example.org'"
        .to_owned()
}

#[tokio::test]
#[serial]
async fn the_audit_log_reads_the_shared_range_and_still_takes_instants() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        zone(&ctx, "Asia/Kolkata").await;
        let mut owner = owner(&server, &ctx).await;
        let mut finance = staff(&server, &ctx, "money@example.org", Role::Finance).await;
        customer(&server, "a@example.org").await;
        sql(&ctx, &failed_sign_ins()).await;
        let filter = "action=sign_in_failed";
        let count = |body: &Value| body["items"].as_array().unwrap().len();

        let all = ok(owner.get(&server, &format!("{AUDIT}?{filter}")).await);
        assert_eq!(count(&all), 4);
        assert_eq!(all["range"]["preset"], json!("all_time"));
        assert_eq!(all["range"]["from"], Value::Null);
        assert_eq!(all["range"]["dateField"], json!("created_at"));

        let january = ok(owner
            .get(
                &server,
                &format!("{AUDIT}?{filter}&from=2020-01-01&to=2020-01-31"),
            )
            .await);
        assert_eq!(count(&january), 2);
        assert_eq!(january["range"]["zone"], json!("Asia/Kolkata"));
        let first = ok(owner
            .get(
                &server,
                &format!("{AUDIT}?{filter}&from=2020-01-01&to=2020-01-01"),
            )
            .await);
        assert_eq!(count(&first), 1);
        let none = ok(owner
            .get(&server, &format!("{AUDIT}?{filter}&range=last_year"))
            .await);
        assert_eq!(count(&none), 0);
        let preset = ok(owner
            .get(&server, &format!("{AUDIT}?{filter}&range=all_time"))
            .await);
        assert_eq!(count(&preset), 4);

        let instants = ok(owner
            .get(
                &server,
                &format!("{AUDIT}?{filter}&from=2020-01-01T00:00:00Z&to=2020-01-31T23:59:59Z"),
            )
            .await);
        assert_eq!(count(&instants), 2);
        assert!(instants.get("range").is_none());

        refusals(&mut owner, &server, AUDIT, today(&ctx).await).await;
        // Finance still reads only their own rows, whatever the range.
        let own = ok(finance
            .get(&server, &format!("{AUDIT}?{filter}&range=all_time"))
            .await);
        assert_eq!(count(&own), 0);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn the_activity_log_reads_the_shared_range_and_still_takes_instants() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        zone(&ctx, "Asia/Kolkata").await;
        let mut owner = owner(&server, &ctx).await;
        let mut finance = staff(&server, &ctx, "money@example.org", Role::Finance).await;
        sql(
            &ctx,
            "INSERT INTO activity_events (created_at, last_at, event, actor_kind, actor_pid, \
             subject_pid) \
             SELECT at::timestamptz, at::timestamptz, 'client_data_viewed', 'staff', \
             gen_random_uuid(), gen_random_uuid() \
             FROM unnest(ARRAY['2019-12-31 18:29:59+00', '2019-12-31 18:30:00+00', \
                               '2020-01-31 18:29:59+00', '2020-01-31 18:30:00+00']) AS at",
        )
        .await;
        let filter = "event=client_data_viewed";
        let count = |body: &Value| body["items"].as_array().unwrap().len();

        let all = ok(owner.get(&server, &format!("{ACTIVITY}?{filter}")).await);
        assert_eq!(count(&all), 4);
        assert_eq!(all["range"]["preset"], json!("all_time"));
        let january = ok(owner
            .get(
                &server,
                &format!("{ACTIVITY}?{filter}&from=2020-01-01&to=2020-01-31"),
            )
            .await);
        assert_eq!(count(&january), 2);
        let none = ok(owner
            .get(&server, &format!("{ACTIVITY}?{filter}&range=last_year"))
            .await);
        assert_eq!(count(&none), 0);
        let instants = ok(owner
            .get(
                &server,
                &format!("{ACTIVITY}?{filter}&from=2020-01-01T00:00:00Z&to=2020-01-31T23:59:59Z"),
            )
            .await);
        assert_eq!(count(&instants), 2);
        assert!(instants.get("range").is_none());

        refusals(&mut owner, &server, ACTIVITY, today(&ctx).await).await;
        finance
            .get(&server, &format!("{ACTIVITY}?range=all_time"))
            .await
            .refused(404, "not_found");
    })
    .await;
}
