//! The shared date range on the money endpoints: the client's payments, their CSV export,
//! balances and the staff billing history.

use arknox_api::{
    app::App,
    range::{Input, Range, Rules},
    staff_access::Role,
};
use chrono::{DateTime, Utc};
use loco_rs::{app::AppContext, testing::prelude::*, TestServer};
use sea_orm::ConnectionTrait;
use serde_json::{json, Value};
use serial_test::serial;

use super::support::{
    admin, change_balance, credit, customer, day, instalment, ok, org, owner, project, record,
    staff,
};
use crate::requests::admin::support::{environment, Browser};

const CLIENT: &str = "client@example.org";

fn row_ids(value: &Value) -> bool {
    match value {
        Value::Object(map) => map.contains_key("id") || map.values().any(row_ids),
        Value::Array(items) => items.iter().any(row_ids),
        _ => false,
    }
}

async fn pay(
    server: &TestServer,
    owner: &mut Browser,
    site: &str,
    (title, amount): (&str, i64),
    date: &str,
) {
    let due = instalment(server, owner, site, title, amount, None).await;
    let body = json!({ "amount": amount, "date": date, "method": "cash", "instalmentPid": due });
    ok(record(server, owner, site, body).await);
}

fn amounts(rows: &Value) -> Vec<i64> {
    let mut found: Vec<i64> = rows
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["amount"].as_i64().unwrap() - row["tax"].as_i64().unwrap())
        .collect();
    found.sort_unstable();
    found
}

async fn zone(ctx: &AppContext, name: &str) {
    ctx.db
        .execute_unprepared(&format!("UPDATE billing_settings SET time_zone = '{name}'"))
        .await
        .unwrap();
}

#[tokio::test]
#[serial]
async fn the_client_payment_report_and_export_read_the_shared_range() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (mut client, organization) = customer(&server, CLIENT).await;
        let site = project(&server, &mut owner, &organization, "Site", "INR", 1_000_000).await;
        for (title, amount, date) in [
            ("Before", 100, "2020-02-29"),
            ("First", 200, "2020-03-01"),
            ("Last", 400, "2020-03-31"),
            ("After", 800, "2020-04-01"),
        ] {
            pay(&server, &mut owner, &site, (title, amount), date).await;
        }

        let (mut stranger, _) = customer(&server, "stranger@example.org").await;
        for endpoint in ["payments", "payments/export"] {
            let path = |query: &str| org(&organization, &format!("{endpoint}?{query}"));
            let all = client.get(&server, &path("")).await;
            assert!(all
                .headers
                .get("x-range-from")
                .is_some_and(axum::http::HeaderValue::is_empty));
            let all = ok(all);
            assert_eq!(amounts(&all), vec![100, 200, 400, 800]);
            assert!(!row_ids(&all));

            let march = client
                .get(&server, &path("from=2020-03-01&to=2020-03-31"))
                .await;
            assert_eq!(march.headers["x-range-from"], "2020-03-01");
            assert_eq!(march.headers["x-range-to"], "2020-03-31");
            assert_eq!(march.headers["x-range-preset"], "");
            assert!(march.headers.get("x-range-zone").is_some());
            assert_eq!(amounts(&ok(march)), vec![200, 400]);

            let one = ok(client
                .get(&server, &path("from=2020-03-31&to=2020-03-31"))
                .await);
            assert_eq!(amounts(&one), vec![400]);
            let last = client.get(&server, &path("range=last_year")).await;
            assert_eq!(last.headers["x-range-preset"], "last_year");
            assert_eq!(ok(last), json!([]));
            let everything = ok(client.get(&server, &path("range=all_time")).await);
            assert_eq!(amounts(&everything), vec![100, 200, 400, 800]);

            // The old one-sided forms keep working.
            let from = ok(client.get(&server, &path("from=2020-03-01")).await);
            assert_eq!(amounts(&from), vec![200, 400, 800]);
            let to = ok(client.get(&server, &path("to=2020-02-29")).await);
            assert_eq!(amounts(&to), vec![100]);

            let later = day(&ctx, 1).await;
            let cases = [
                ("range=last_4_months".to_owned(), "unknown_range_preset"),
                ("from=2020-04-01&to=2020-03-01".to_owned(), "invalid_range"),
                ("from=2020-3-01&to=2020-04-01".to_owned(), "invalid_range"),
                (
                    "range=today&from=2020-03-01&to=2020-03-02".to_owned(),
                    "invalid_range",
                ),
                ("from=2010-01-01&to=2020-01-01".to_owned(), "range_too_long"),
                (format!("from={later}&to={later}"), "range_in_future"),
            ];
            for (query, code) in cases {
                client.get(&server, &path(&query)).await.refused(400, code);
            }

            stranger
                .get(&server, &path("range=all_time"))
                .await
                .refused(404, "not_found");
        }
    })
    .await;
}

#[tokio::test]
#[serial]
async fn balances_show_opening_money_in_and_out_and_closing_for_a_range() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let mut finance = staff(&server, &ctx, "money@example.org", Role::Finance).await;
        let mut help = staff(&server, &ctx, "help@example.org", Role::Support).await;
        let (mut client, organization) = customer(&server, CLIENT).await;
        credit(&server, &ctx, &mut owner, &organization, 1_000).await;
        ok(change_balance(
            &server,
            &ctx,
            &mut owner,
            &organization,
            "refund",
            "INR",
            300,
        )
        .await);

        let summary = json!([{
            "currency": "INR", "opening": 0, "moneyIn": 1_000, "out": 300, "closing": 700,
        }]);
        let staff_path = |query: &str| admin(&format!("balances/{organization}?{query}"));
        let panel_path = |query: &str| org(&organization, &format!("balance?{query}"));

        let all = ok(owner.get(&server, &staff_path("")).await);
        assert_eq!(all["summary"], summary);
        assert_eq!(all["range"]["preset"], json!("all_time"));
        assert_eq!(all["entries"].as_array().unwrap().len(), 2);
        assert_eq!(
            all["balances"],
            json!([{ "currency": "INR", "amount": 700 }])
        );
        assert!(!row_ids(&all));

        let today = ok(finance.get(&server, &staff_path("range=today")).await);
        assert_eq!(today["summary"], summary);
        assert_eq!(today["entries"].as_array().unwrap().len(), 2);

        let (from, to) = (day(&ctx, -10).await, day(&ctx, -1).await);
        let past = ok(owner
            .get(&server, &staff_path(&format!("from={from}&to={to}")))
            .await);
        assert_eq!(past["summary"], json!([]));
        assert_eq!(past["entries"], json!([]));
        assert_eq!(
            past["balances"],
            json!([{ "currency": "INR", "amount": 700 }])
        );

        let after = ok(owner
            .get(
                &server,
                &staff_path(&format!(
                    "from={}&to={}",
                    day(&ctx, 0).await,
                    day(&ctx, 0).await
                )),
            )
            .await);
        assert_eq!(after["summary"], summary);

        let mine = ok(client.get(&server, &panel_path("range=today")).await);
        assert_eq!(mine["summary"], summary);
        assert_eq!(mine["entries"].as_array().unwrap().len(), 2);
        assert_eq!(mine["range"]["dateField"], json!("created_at"));
        let none = ok(client
            .get(&server, &panel_path(&format!("from={from}&to={to}")))
            .await);
        assert_eq!(none["entries"], json!([]));
        assert_eq!(
            none["balances"],
            json!([{ "currency": "INR", "amount": 700 }])
        );
        assert!(!row_ids(&mine));

        let later = day(&ctx, 1).await;
        let cases = [
            ("range=last_4_months".to_owned(), "unknown_range_preset"),
            ("from=2020-01-01".to_owned(), "invalid_range"),
            ("from=2010-01-01&to=2020-01-01".to_owned(), "range_too_long"),
            (format!("from={later}&to={later}"), "range_in_future"),
        ];
        for (query, code) in cases {
            owner
                .get(&server, &staff_path(&query))
                .await
                .refused(400, code);
            client
                .get(&server, &panel_path(&query))
                .await
                .refused(400, code);
        }
        help.get(&server, &staff_path("range=today"))
            .await
            .refused(404, "not_found");
        let (mut stranger, _) = customer(&server, "stranger@example.org").await;
        stranger
            .get(&server, &panel_path("range=today"))
            .await
            .refused(404, "not_found");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn the_billing_history_reads_the_shared_range_by_payment_day() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let mut finance = staff(&server, &ctx, "money@example.org", Role::Finance).await;
        let mut help = staff(&server, &ctx, "help@example.org", Role::Support).await;
        let (_, organization) = customer(&server, CLIENT).await;
        let site = project(&server, &mut owner, &organization, "Site", "INR", 1_000_000).await;
        for (title, amount, date) in [
            ("Before", 100, "2020-02-29"),
            ("First", 200, "2020-03-01"),
            ("Last", 400, "2020-03-31"),
            ("After", 800, "2020-04-01"),
        ] {
            pay(&server, &mut owner, &site, (title, amount), date).await;
        }
        let history = |body: &Value| -> Vec<i64> {
            let mut found: Vec<i64> = body["history"]
                .as_array()
                .unwrap()
                .iter()
                .map(|item| item["payment"]["amount"].as_i64().unwrap())
                .collect();
            found.sort_unstable();
            found
        };
        let path = |query: &str| admin(&format!("billing?{query}"));

        let all = ok(finance.get(&server, &path("")).await);
        assert_eq!(history(&all), vec![100, 200, 400, 800]);
        assert_eq!(all["range"]["preset"], json!("all_time"));
        assert_eq!(all["range"]["dateField"], json!("paid_on"));
        let march = ok(owner
            .get(&server, &path("from=2020-03-01&to=2020-03-31"))
            .await);
        assert_eq!(history(&march), vec![200, 400]);
        let last = ok(owner.get(&server, &path("range=last_year")).await);
        assert_eq!(history(&last), Vec::<i64>::new());
        assert!(last["due"].is_array());
        assert!(!row_ids(&march));

        let later = day(&ctx, 1).await;
        let cases = [
            ("range=last_4_months".to_owned(), "unknown_range_preset"),
            ("from=2020-04-01&to=2020-03-01".to_owned(), "invalid_range"),
            ("from=2010-01-01&to=2020-01-01".to_owned(), "range_too_long"),
            (format!("from={later}&to={later}"), "range_in_future"),
        ];
        for (query, code) in cases {
            owner.get(&server, &path(&query)).await.refused(400, code);
        }
        help.get(&server, &path("range=today"))
            .await
            .refused(404, "not_found");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn day_boundaries_follow_the_billing_zone_including_daylight_saving() {
    environment();
    request::<App, _, _>(|_server, ctx| async move {
        let bounds = |from: &'static str, to: &'static str| {
            let ctx = ctx.clone();
            async move {
                let input = Input {
                    range: None,
                    from: Some(from),
                    to: Some(to),
                };
                let range = Range::resolve(&ctx.db, input, Rules::LIST).await.unwrap();
                let bounds = range.bounds(&ctx.db).await.unwrap();
                (bounds.start.unwrap(), bounds.end)
            }
        };
        let at = |text: &str| text.parse::<DateTime<Utc>>().unwrap();

        zone(&ctx, "Asia/Kolkata").await;
        let (start, end) = bounds("2019-12-31", "2020-01-01").await;
        assert_eq!(start, at("2019-12-30T18:30:00Z"));
        assert_eq!(end, at("2020-01-01T18:30:00Z"));

        zone(&ctx, "Pacific/Kiritimati").await;
        let (start, end) = bounds("2020-01-01", "2020-01-01").await;
        assert_eq!(start, at("2019-12-31T10:00:00Z"));
        assert_eq!((end - start).num_hours(), 24);

        zone(&ctx, "Pacific/Pago_Pago").await;
        let (start, _) = bounds("2020-01-01", "2020-01-01").await;
        assert_eq!(start, at("2020-01-01T11:00:00Z"));

        zone(&ctx, "America/New_York").await;
        let (start, end) = bounds("2020-03-08", "2020-03-08").await;
        assert_eq!((end - start).num_hours(), 23);
        assert_eq!(start, at("2020-03-08T05:00:00Z"));
        let (start, end) = bounds("2020-11-01", "2020-11-01").await;
        assert_eq!((end - start).num_hours(), 25);
        let (start, end) = bounds("2020-03-07", "2020-03-09").await;
        assert_eq!((end - start).num_hours(), 71);

        zone(&ctx, "Europe/London").await;
        let (start, end) = bounds("2020-03-29", "2020-03-29").await;
        assert_eq!((end - start).num_hours(), 23);
        assert_eq!(start, at("2020-03-29T00:00:00Z"));
    })
    .await;
}
