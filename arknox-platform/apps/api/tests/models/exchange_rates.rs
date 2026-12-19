use arknox_api::{
    exchange_rates::{change_bp, jumps, keep, parse, refresh, Kept, Published, SOURCE},
    models::{exchange_rate_holds, exchange_rates::Model},
};
use axum::{http::StatusCode, routing::get, Router};
use chrono::{DateTime, Duration, SubsecRound, Utc};
use serial_test::serial;
use tokio::net::TcpListener;

use super::billing_support::{database, number, rejects, run};

const NOW: i64 = 1_766_102_400;

const fn now() -> DateTime<Utc> {
    DateTime::from_timestamp(NOW, 0).unwrap()
}

fn answer(time: i64, rates: &str) -> String {
    format!(
        r#"{{"result":"success","provider":"https://www.exchangerate-api.com","base_code":"USD",
            "time_last_update_unix":{time},"rates":{rates}}}"#
    )
}

#[test]
fn only_allow_listed_positive_rates_are_read() {
    let body = answer(
        NOW - 3_600,
        r#"{"USD":1,"INR":95.123456789,"JPY":1.5e2,"EUR":0,"GBP":-1,"AED":"3.67","XYZ":7,"SAR":3.75}"#,
    );
    let published = parse(body.as_bytes(), now()).unwrap();
    assert_eq!(published.rated_at, now() - Duration::hours(1));
    assert_eq!(
        published.rates,
        [
            ("INR".to_owned(), 95_123_457),
            ("SAR".to_owned(), 3_750_000),
            ("JPY".to_owned(), 150_000_000),
        ]
    );
}

#[test]
fn an_answer_that_is_not_a_us_dollar_rate_list_is_refused() {
    let rates = r#"{"INR":95}"#;
    for body in [
        answer(NOW, rates).replace("success", "error"),
        answer(NOW, rates).replace(r#""USD""#, r#""EUR""#),
        answer(NOW + 3_600, rates),
        answer(NOW, r#"{"INR":0,"XYZ":4}"#),
        answer(NOW, r#"{"INR":1e26,"EUR":100000000000000000000000000000}"#),
        "<html>rate limited</html>".to_owned(),
    ] {
        assert!(parse(body.as_bytes(), now()).is_err(), "{body}");
    }
}

async fn serve(status: StatusCode, body: String) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let app = Router::new().route("/v6/latest/USD", get(move || async move { (status, body) }));
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    format!("http://{address}/v6/latest/USD")
}

#[tokio::test]
#[serial]
async fn a_refresh_keeps_the_newest_rate_and_a_failure_keeps_the_old_one() {
    let db = database().await;
    // A first rate is held when clients hold the currency; other tests use INR and EUR.
    run(&db, "TRUNCATE exchange_rates, exchange_rate_holds").await;
    let today = Utc::now().timestamp();

    let url = serve(
        StatusCode::OK,
        answer(today - 600, r#"{"GBP":95.5,"CAD":0.9}"#),
    )
    .await;
    assert_eq!(
        refresh(&db, &url).await.unwrap(),
        Kept { stored: 2, held: 0 }
    );
    let older = serve(StatusCode::OK, answer(today - 90_000, r#"{"GBP":80}"#)).await;
    assert_eq!(refresh(&db, &older).await.unwrap(), Kept::default());
    for url in [
        serve(StatusCode::TOO_MANY_REQUESTS, String::new()).await,
        serve(StatusCode::OK, "{}".to_owned()).await,
        serve(StatusCode::FOUND, answer(today, r#"{"GBP":1}"#)).await,
        serve(StatusCode::OK, " ".repeat(300 * 1024)).await,
        "http://127.0.0.1:9/v6/latest/USD".to_owned(),
    ] {
        assert!(refresh(&db, &url).await.is_err(), "{url}");
    }

    let fresh = Model::fresh(&db).await.unwrap();
    assert_eq!(fresh.len(), 2);
    assert_eq!(fresh["GBP"].rate.micros(), 95_500_000);
    assert_eq!(fresh["CAD"].source, SOURCE);
    assert_eq!(fresh["CAD"].rated_at.timestamp(), today - 600);

    run(&db, "UPDATE exchange_rates SET rated_at = now() - interval '36 hours 1 minute' WHERE currency = 'CAD'").await;
    run(
        &db,
        "UPDATE exchange_rates SET rated_at = now() + interval '1 hour' WHERE currency = 'GBP'",
    )
    .await;
    assert!(Model::fresh(&db).await.unwrap().is_empty());
    run(&db, "TRUNCATE exchange_rates").await;
}

#[tokio::test]
#[serial]
async fn the_table_refuses_nonsense() {
    let db = database().await;
    run(&db, "TRUNCATE exchange_rates").await;
    for (values, expected) in [
        ("'USD', 1000000", "exchange_rates_currency_check"),
        ("'inr', 1000000", "exchange_rates_currency_check"),
        ("'INR', 0", "exchange_rates_per_usd_micros_check"),
        (
            "'INR', 1000000000000001",
            "exchange_rates_per_usd_micros_check",
        ),
    ] {
        rejects(
            &db,
            &format!(
                "INSERT INTO exchange_rates (currency, per_usd_micros, source, rated_at) \
                 VALUES ({values}, 'test', now())"
            ),
            expected,
        )
        .await;
    }
    assert_eq!(number(&db, "SELECT count(*) FROM exchange_rates").await, 0);
}

#[test]
fn a_move_of_more_than_about_twenty_percent_either_way_jumps() {
    assert!(!jumps(100_000_000, 120_000_000));
    assert!(jumps(100_000_000, 120_000_001));
    assert!(!jumps(120_000_000, 100_000_000));
    assert!(jumps(120_000_001, 100_000_000));
    assert!(!jumps(95_000_000, 95_000_000));
    assert!(jumps(1, 1_000_000_000_000_000));
    assert_eq!(change_bp(95_000_000, 120_000_000), 2_632);
    assert_eq!(change_bp(120_000_000, 95_000_000), -2_083);
    assert_eq!(change_bp(100, 100), 0);
}

fn published(hours_ago: i64, rates: &[(&str, i64)]) -> Published {
    Published {
        // Whole seconds, as the provider publishes them.
        rated_at: (Utc::now() - Duration::hours(hours_ago)).trunc_subsecs(0),
        rates: rates
            .iter()
            .map(|(code, micros)| ((*code).to_owned(), *micros))
            .collect(),
    }
}

async fn holds<C: sea_orm::ConnectionTrait>(db: &C, status: &str) -> i64 {
    number(
        db,
        &format!("SELECT count(*) FROM exchange_rate_holds WHERE status = '{status}'"),
    )
    .await
}

async fn stored(db: &sea_orm::DatabaseConnection, currency: &str) -> i64 {
    number(
        db,
        &format!("SELECT per_usd_micros FROM exchange_rates WHERE currency = '{currency}'"),
    )
    .await
}

#[tokio::test]
#[serial]
async fn a_jump_is_held_for_staff_and_the_currency_stops_converting() {
    let db = database().await;
    run(&db, "TRUNCATE exchange_rates, exchange_rate_holds").await;
    let audits = "SELECT count(*) FROM audit_logs WHERE action = 'exchange_rate_held'";
    let before = number(&db, audits).await;

    // A currency's first rate has nothing to compare with.
    let first = published(30, &[("GBP", 95_000_000), ("CAD", 900_000)]);
    assert_eq!(
        keep(&db, &first).await.unwrap(),
        Kept { stored: 2, held: 0 }
    );

    let jump = published(20, &[("GBP", 120_000_000), ("CAD", 950_000)]);
    assert_eq!(keep(&db, &jump).await.unwrap(), Kept { stored: 1, held: 1 });
    assert_eq!(stored(&db, "GBP").await, 95_000_000);
    assert_eq!(stored(&db, "CAD").await, 950_000);
    let fresh = Model::fresh(&db).await.unwrap();
    assert!(!fresh.contains_key("GBP"));
    assert!(fresh.contains_key("CAD"));
    let hold = exchange_rate_holds::Model::pending(&db, "GBP")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        (
            hold.per_usd_micros,
            hold.previous_micros,
            hold.source.as_str()
        ),
        (120_000_000, Some(95_000_000), SOURCE)
    );
    assert_eq!(number(&db, audits).await, before + 1);
    assert_eq!(
        number(
            &db,
            "SELECT count(*) FROM audit_logs WHERE action = 'exchange_rate_held' \
             AND target = 'GBP 95.000000>120.000000 (+26.32%)' AND staff_id IS NULL \
             AND actor_pid = '00000000-0000-0000-0000-000000000000'",
        )
        .await,
        1
    );

    // The same answer fetched again adds nothing.
    assert_eq!(keep(&db, &jump).await.unwrap(), Kept::default());
    assert_eq!(holds(&db, "pending").await, 1);

    // Nothing is stored while the hold waits, so a rejection returns to 95 exactly,
    // even after small steps that would add up to the held rate.
    for (hours, micros) in [(15, 114_000_000), (10, 96_000_000)] {
        let calm = published(hours, &[("GBP", micros)]);
        assert_eq!(keep(&db, &calm).await.unwrap(), Kept::default());
        assert_eq!(stored(&db, "GBP").await, 95_000_000);
    }
    assert!(!Model::fresh(&db).await.unwrap().contains_key("GBP"));
    assert_eq!(holds(&db, "pending").await, 1);

    // A newer jump takes the pending hold's place.
    let again = published(1, &[("GBP", 130_000_000)]);
    assert_eq!(
        keep(&db, &again).await.unwrap(),
        Kept { stored: 0, held: 1 }
    );
    assert_eq!(holds(&db, "pending").await, 1);
    assert_eq!(holds(&db, "superseded").await, 1);
    assert_eq!(
        number(
            &db,
            "SELECT count(*) FROM audit_logs WHERE action = 'exchange_rate_held' \
             AND target = 'GBP 95.000000>130.000000 (+36.84%); replaces 120.000000'",
        )
        .await,
        1
    );
    assert_eq!(
        number(
            &db,
            "SELECT count(*) FROM exchange_rate_holds WHERE status = 'superseded' \
             AND decided_at IS NOT NULL AND decided_by IS NULL AND per_usd_micros = 120000000",
        )
        .await,
        1
    );
    run(&db, "TRUNCATE exchange_rates, exchange_rate_holds").await;
}

#[tokio::test]
#[serial]
async fn the_hold_table_refuses_nonsense() {
    let db = database().await;
    run(&db, "TRUNCATE exchange_rate_holds").await;
    let columns = "INSERT INTO exchange_rate_holds \
        (pid, currency, per_usd_micros, previous_micros, source, rated_at, status, decided_at, reason)";
    run(
        &db,
        &format!(
            "{columns} VALUES (gen_random_uuid(), 'INR', 2, 1, 's', now(), 'pending', NULL, NULL)"
        ),
    )
    .await;
    for (values, expected) in [
        (
            "'INR', 3, 1, 's', now(), 'pending', NULL, NULL",
            "exchange_rate_holds_one_pending",
        ),
        (
            "'USD', 3, 1, 's', now(), 'confirmed', now(), NULL",
            "exchange_rate_holds_currency_check",
        ),
        (
            "'EUR', 0, 1, 's', now(), 'confirmed', now(), NULL",
            "exchange_rate_holds_per_usd_micros_check",
        ),
        (
            "'EUR', 3, 1, 's', now(), 'confirmed', NULL, NULL",
            "exchange_rate_holds_check",
        ),
        (
            "'EUR', 3, 1, 's', now(), 'pending', now(), NULL",
            "exchange_rate_holds_check",
        ),
        (
            "'EUR', 3, 1, 's', now(), 'confirmed', now(), 'why'",
            "exchange_rate_holds_check2",
        ),
        (
            "'EUR', 3, 1, 's', now(), 'maybe', now(), NULL",
            "exchange_rate_holds_status_check",
        ),
    ] {
        rejects(
            &db,
            &format!("{columns} VALUES (gen_random_uuid(), {values})"),
            expected,
        )
        .await;
    }
    run(&db, "TRUNCATE exchange_rate_holds").await;
}

#[tokio::test]
#[serial]
async fn a_jump_is_also_measured_from_a_rate_about_a_day_old() {
    let db = database().await;
    run(&db, "TRUNCATE exchange_rates, exchange_rate_holds").await;
    keep(&db, &published(50, &[("GBP", 100_000_000)]))
        .await
        .unwrap();
    // 26 hours later: within the limit, stored, and 100 becomes the day rate.
    let next = published(26, &[("GBP", 118_000_000)]);
    assert_eq!(keep(&db, &next).await.unwrap(), Kept { stored: 1, held: 0 });
    assert_eq!(
        number(
            &db,
            "SELECT day_micros FROM exchange_rates WHERE currency = 'GBP'"
        )
        .await,
        100_000_000
    );
    // An hour after that: within the limit of 118, but 1.35 times the day rate.
    let quick = published(25, &[("GBP", 135_000_000)]);
    assert_eq!(
        keep(&db, &quick).await.unwrap(),
        Kept { stored: 0, held: 1 }
    );
    let hold = exchange_rate_holds::Model::pending(&db, "GBP")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(hold.previous_micros, Some(100_000_000));
    assert_eq!(stored(&db, "GBP").await, 118_000_000);
    run(&db, "TRUNCATE exchange_rates, exchange_rate_holds").await;
}
