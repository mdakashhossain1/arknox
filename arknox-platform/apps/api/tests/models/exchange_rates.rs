use arknox_api::{
    exchange_rates::{parse, refresh, SOURCE},
    models::exchange_rates::Model,
};
use axum::{http::StatusCode, routing::get, Router};
use chrono::{DateTime, Duration, Utc};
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
    run(&db, "TRUNCATE exchange_rates").await;
    let today = Utc::now().timestamp();

    let url = serve(
        StatusCode::OK,
        answer(today - 600, r#"{"INR":95.5,"EUR":0.9}"#),
    )
    .await;
    assert_eq!(refresh(&db, &url).await.unwrap(), 2);
    let older = serve(StatusCode::OK, answer(today - 90_000, r#"{"INR":80}"#)).await;
    assert_eq!(refresh(&db, &older).await.unwrap(), 0);
    for url in [
        serve(StatusCode::TOO_MANY_REQUESTS, String::new()).await,
        serve(StatusCode::OK, "{}".to_owned()).await,
        serve(StatusCode::FOUND, answer(today, r#"{"INR":1}"#)).await,
        serve(StatusCode::OK, " ".repeat(300 * 1024)).await,
        "http://127.0.0.1:9/v6/latest/USD".to_owned(),
    ] {
        assert!(refresh(&db, &url).await.is_err(), "{url}");
    }

    let fresh = Model::fresh(&db).await.unwrap();
    assert_eq!(fresh.len(), 2);
    assert_eq!(fresh["INR"].rate.micros(), 95_500_000);
    assert_eq!(fresh["EUR"].source, SOURCE);
    assert_eq!(fresh["EUR"].rated_at.timestamp(), today - 600);

    run(&db, "UPDATE exchange_rates SET rated_at = now() - interval '36 hours 1 minute' WHERE currency = 'EUR'").await;
    run(
        &db,
        "UPDATE exchange_rates SET rated_at = now() + interval '1 hour' WHERE currency = 'INR'",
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
