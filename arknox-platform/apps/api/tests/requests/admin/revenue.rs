use arknox_api::{app::App, staff_access::Role};
use loco_rs::{app::AppContext, boot::run_task, task, testing::prelude::*, TestServer};
use sea_orm::{ConnectionTrait, Statement};
use serde_json::{json, Value};
use serial_test::serial;
use uuid::Uuid;

use super::support::{environment, sql, Browser};
use crate::requests::billing::support::{
    admin, credit, customer, day, detail, fresh_code, instalment, number, ok, owner, project,
    record, staff,
};

const REVENUE: &str = "/api/v1/admin/overview/revenue";

/// The first day of the month `back` months ago in the billing time zone, or today when `back`
/// is 0.
async fn billing_day(ctx: &AppContext, back: u32) -> String {
    let sql = if back == 0 {
        "SELECT to_char((now() AT TIME ZONE time_zone)::date, 'YYYY-MM-DD') \
         FROM billing_settings"
            .to_owned()
    } else {
        format!(
            "SELECT to_char((date_trunc('month', now() AT TIME ZONE time_zone) \
             - interval '{back} month')::date, 'YYYY-MM-DD') FROM billing_settings"
        )
    };
    ctx.db
        .query_one_raw(Statement::from_string(ctx.db.get_database_backend(), sql))
        .await
        .unwrap()
        .unwrap()
        .try_get_by_index(0)
        .unwrap()
}

/// Schedules an undated instalment of `amount` and pays it by `method` on `date`.
async fn paid(
    server: &TestServer,
    owner: &mut Browser,
    project: &str,
    (title, amount, method): (&str, i64, &str),
    date: &str,
) {
    let due = instalment(server, owner, project, title, amount, None).await;
    let body = json!({ "amount": amount, "date": date, "method": method, "instalmentPid": due });
    ok(record(server, owner, project, body).await);
}

fn nets(currency: &Value) -> Vec<i64> {
    currency["months"]
        .as_array()
        .unwrap()
        .iter()
        .map(|month| month["net"].as_i64().unwrap())
        .collect()
}

#[tokio::test]
#[serial]
async fn revenue_is_net_before_tax_per_currency_and_month() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let mut finance = staff(&server, &ctx, "money@example.org", Role::Finance).await;
        let mut help = staff(&server, &ctx, "help@example.org", Role::Support).await;
        let (_, client) = customer(&server, "client@example.org").await;
        let site = project(&server, &mut owner, &client, "Site", "INR", 100_000).await;
        let app = project(&server, &mut owner, &client, "App", "USD", 50_000).await;

        // Money put on the balance is not revenue while nothing is due.
        credit(&server, &ctx, &mut owner, &client, 1_180).await;
        let empty = ok(owner.get(&server, REVENUE).await);
        assert_eq!(
            (empty["currencies"].clone(), empty["due"].clone()),
            (json!([]), json!([]))
        );

        // Once an instalment falls due, the balance pays it: 1,000 before tax is revenue.
        instalment(
            &server,
            &mut owner,
            &site,
            "Due",
            1_000,
            Some(&day(&ctx, 1).await),
        )
        .await;
        sql(&ctx, "UPDATE instalments SET due_on = due_on - 1").await;
        let vars = task::Vars::default();
        run_task::<App>(&ctx, Some(&"billing_autopay".to_owned()), &vars)
            .await
            .unwrap();
        let from_balance = "SELECT count(*) FROM project_payments WHERE method = 'balance' \
             AND amount = 1000 AND tax = 180";
        assert_eq!(number(&ctx, from_balance).await, 1);

        let today = day(&ctx, 0).await;
        let last = billing_day(&ctx, 1).await;
        paid(&server, &mut owner, &site, ("Now", 2_000, "cash"), &today).await;
        paid(&server, &mut owner, &site, ("Undone", 800, "cash"), &today).await;
        // A gateway payment counts like any other method.
        paid(
            &server,
            &mut owner,
            &site,
            ("Last", 3_500, "razorpay"),
            &last,
        )
        .await;
        let older = billing_day(&ctx, 7).await;
        paid(&server, &mut owner, &site, ("Older", 600, "card"), &older).await;
        let too_old = billing_day(&ctx, 13).await;
        paid(
            &server,
            &mut owner,
            &site,
            ("Too old", 999, "cash"),
            &too_old,
        )
        .await;
        paid(&server, &mut owner, &app, ("Design", 1_500, "cash"), &last).await;

        let payments = detail(&server, &mut owner, &site).await["payments"].clone();
        let undone = payments
            .as_array()
            .unwrap()
            .iter()
            .find(|payment| payment["amount"] == 800)
            .unwrap()["pid"]
            .as_str()
            .unwrap()
            .to_owned();
        let body = json!({ "reason": "Recorded twice", "code": fresh_code(&ctx).await });
        let path = admin(&format!("projects/{site}/payments/{undone}/reversal"));
        ok(owner.post_once(&server, &path, Uuid::new_v4(), body).await);

        instalment(
            &server,
            &mut owner,
            &site,
            "Late",
            1_000,
            Some(&day(&ctx, -5).await),
        )
        .await;
        instalment(
            &server,
            &mut owner,
            &site,
            "Next",
            500,
            Some(&day(&ctx, 5).await),
        )
        .await;
        instalment(&server, &mut owner, &site, "Undated", 700, None).await;

        let six = ok(finance.get(&server, &format!("{REVENUE}?months=6")).await);
        let currencies = six["currencies"].as_array().unwrap();
        assert_eq!(currencies.len(), 2, "{six}");
        let (inr, usd) = (&currencies[0], &currencies[1]);
        assert_eq!(inr["currency"], "INR");
        // Tax (18%) is left out, the reversed 800 nets to nothing and the balance 1,000 counts.
        assert_eq!(nets(inr), vec![0, 0, 0, 0, 3_500, 3_000]);
        assert_eq!(inr["thisMonth"], 3_000);
        assert_eq!(inr["lastMonth"], 3_500);
        assert_eq!(usd["currency"], "USD");
        assert_eq!(nets(usd), vec![0, 0, 0, 0, 1_500, 0]);
        assert_eq!(
            (usd["thisMonth"].clone(), usd["lastMonth"].clone()),
            (json!(0), json!(1_500))
        );
        let months: Vec<&str> = inr["months"]
            .as_array()
            .unwrap()
            .iter()
            .map(|month| month["month"].as_str().unwrap())
            .collect();
        assert_eq!(months[5], &billing_day(&ctx, 0).await[..7]);
        assert_eq!(months[0], &billing_day(&ctx, 5).await[..7]);
        // Dated instalments of running projects: Late is overdue, Next is due, Undated is not.
        assert_eq!(
            six["due"],
            json!([{ "currency": "INR", "due": 1_500, "overdue": 1_000 }])
        );

        let twelve = ok(owner.get(&server, &format!("{REVENUE}?months=12")).await);
        let inr = &twelve["currencies"][0];
        assert_eq!(
            nets(inr),
            vec![0, 0, 0, 0, 600, 0, 0, 0, 0, 0, 3_500, 3_000]
        );
        assert_eq!(nets(&twelve["currencies"][1]).len(), 12);

        for wrong in ["months=7", "months=0", "months=abc"] {
            owner
                .get(&server, &format!("{REVENUE}?{wrong}"))
                .await
                .refused(400, "invalid_request");
        }
        // Support never sees money.
        help.get(&server, REVENUE).await.refused(404, "not_found");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn revenue_reads_the_shared_range_by_payment_day() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let mut finance = staff(&server, &ctx, "money@example.org", Role::Finance).await;
        let mut help = staff(&server, &ctx, "help@example.org", Role::Support).await;
        let (_, client) = customer(&server, "client@example.org").await;
        let site = project(&server, &mut owner, &client, "Site", "INR", 100_000).await;
        for (title, amount, date) in [
            ("Before", 100, "2020-02-29"),
            ("First", 200, "2020-03-01"),
            ("Last", 400, "2020-03-31"),
            ("After", 800, "2020-04-01"),
        ] {
            paid(&server, &mut owner, &site, (title, amount, "cash"), date).await;
        }

        let march = ok(finance
            .get(&server, &format!("{REVENUE}?from=2020-03-01&to=2020-03-31"))
            .await);
        assert_eq!(march["range"]["dateField"], json!("paid_on"));
        assert_eq!(march["range"]["bucket"], json!("day"));
        let inr = &march["currencies"][0];
        assert_eq!(inr["total"], json!(600));
        let buckets = inr["buckets"].as_array().unwrap();
        assert_eq!(buckets.len(), 31);
        assert_eq!(buckets[0], json!({ "start": "2020-03-01", "net": 200 }));
        assert_eq!(buckets[30], json!({ "start": "2020-03-31", "net": 400 }));
        assert_eq!(nets(inr), vec![600]);
        assert_eq!(inr["thisMonth"], json!(600));
        assert_eq!(inr["lastMonth"], json!(100));

        let one_day = ok(owner
            .get(&server, &format!("{REVENUE}?from=2020-03-31&to=2020-03-31"))
            .await);
        assert_eq!(one_day["currencies"][0]["total"], json!(400));
        let weekly = ok(owner
            .get(
                &server,
                &format!("{REVENUE}?from=2020-03-01&to=2020-04-30&bucket=week"),
            )
            .await);
        assert_eq!(weekly["currencies"][0]["total"], json!(1_400));
        assert_eq!(
            weekly["currencies"][0]["buckets"][0]["start"],
            json!("2020-02-24")
        );

        let now = ok(owner.get(&server, REVENUE).await);
        assert_eq!(now["range"]["preset"], json!("this_year"));
        assert_eq!(now["currencies"], json!([]));
        let last = ok(owner
            .get(&server, &format!("{REVENUE}?range=last_year"))
            .await);
        assert_eq!(last["range"]["preset"], json!("last_year"));
        assert_eq!(last["currencies"], json!([]));

        let cases = [
            ("range=last_4_months", "unknown_range_preset"),
            ("range=all_time", "range_preset_not_allowed"),
            ("from=2020-03-01", "invalid_range"),
            ("range=today&months=6", "invalid_range"),
            ("from=2010-01-01&to=2020-01-01", "range_too_long"),
        ];
        for (query, code) in cases {
            owner
                .get(&server, &format!("{REVENUE}?{query}"))
                .await
                .refused(400, code);
        }
        let later = day(&ctx, 1).await;
        owner
            .get(&server, &format!("{REVENUE}?from={later}&to={later}"))
            .await
            .refused(400, "range_in_future");
        help.get(&server, &format!("{REVENUE}?range=today"))
            .await
            .refused(404, "not_found");
    })
    .await;
}
