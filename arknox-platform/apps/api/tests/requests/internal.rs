use std::env;

use arknox_api::{
    app::App,
    jobs::Kind,
    models::jobs::{Column, Entity},
};
use axum::{routing::get, Json, Router};
use loco_rs::testing::prelude::*;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};
use serde_json::{json, Value};
use serial_test::serial;
use tokio::net::TcpListener;
use uuid::Uuid;

use crate::models::{
    billing_support::{number, run},
    job_tokens::{jwk, token_with, ACCOUNT},
};

const BASE: &str = "https://api.example.org/internal";
const FORBIDDEN: &str = "internal_forbidden";

struct Environment(Vec<&'static str>);

impl Environment {
    fn set(vars: &[(&'static str, &str)]) -> Self {
        for (name, value) in vars {
            env::set_var(name, value);
        }
        Self(vars.iter().map(|(name, _)| *name).collect())
    }
}

impl Drop for Environment {
    fn drop(&mut self) {
        for name in &self.0 {
            env::remove_var(name);
        }
    }
}

async fn signing_keys() -> String {
    let key = jwk("k1");
    let keys = json!({ "keys": [{ "kid": key.kid, "kty": key.kty, "n": key.n, "e": key.e }] });
    let app = Router::new().route("/certs", get(move || async move { Json(keys.clone()) }));
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/certs", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    url
}

fn google_token(audience: &str, account: &str, expires_in: i64) -> String {
    let now = chrono::Utc::now().timestamp();
    token_with(
        &json!({ "alg": "RS256", "kid": "k1", "typ": "JWT" }),
        &json!({
            "iss": "https://accounts.google.com",
            "aud": audience,
            "email": account,
            "email_verified": true,
            "iat": now - 10,
            "exp": now + expires_in,
        }),
    )
}

fn bearer(token: &str) -> String {
    format!("Bearer {token}")
}

#[track_caller]
fn assert_forbidden(status: u16, body: &str) {
    assert_eq!(status, 403, "{body}");
    assert!(body.contains(FORBIDDEN), "{body}");
}

#[tokio::test]
#[serial]
async fn internal_routes_are_forbidden_without_a_google_token() {
    request::<App, _, _>(|request, _ctx| async move {
        let job = format!("/internal/jobs/{}", Uuid::new_v4());
        for path in [
            job.as_str(),
            "/internal/schedules/daily",
            "/internal/schedules/sweep",
            "/internal/schedules/nope",
        ] {
            for header in [None, Some("Bearer a.b.c"), Some("Basic abc")] {
                let mut call = request.post(path);
                if let Some(header) = header {
                    call = call.add_header("authorization", header);
                }
                let answer = call.await;
                assert_forbidden(answer.status_code().as_u16(), &answer.text());
            }
        }
        let answer = request.get("/internal/keepalive").await;
        assert_forbidden(answer.status_code().as_u16(), &answer.text());
        let answer = request
            .get("/internal/keepalive")
            .add_header("authorization", "Bearer a.b.c")
            .await;
        assert_forbidden(answer.status_code().as_u16(), &answer.text());
    })
    .await;
}

#[tokio::test]
#[serial]
async fn google_tokens_are_checked_for_audience_account_and_expiry() {
    let certs = signing_keys().await;
    let _env = Environment::set(&[
        ("JOBS_DELIVERY", "cloud_tasks"),
        ("CLOUD_TASKS_PROJECT", "arknox-test"),
        ("CLOUD_TASKS_LOCATION", "asia-south1"),
        ("CLOUD_TASKS_QUEUE", "jobs"),
        (
            "CLOUD_TASKS_SERVICE_ACCOUNT",
            "first@example.org, jobs@arknox-test.iam.gserviceaccount.com",
        ),
        ("CLOUD_TASKS_AUDIENCE", BASE),
        ("API_URL", "https://api.example.org"),
        ("CLOUD_TASKS_CERTS_URL", &certs),
    ]);
    request::<App, _, _>(|request, _ctx| async move {
        let schedules = format!("{BASE}/schedules");
        let jobs = format!("{BASE}/jobs");
        let keepalive = |token: String| {
            request
                .get("/internal/keepalive")
                .add_header("authorization", bearer(&token))
        };

        let wrong_audience = keepalive(google_token(&jobs, ACCOUNT, 600)).await;
        assert_forbidden(
            wrong_audience.status_code().as_u16(),
            &wrong_audience.text(),
        );
        let other_audience =
            keepalive(google_token("https://evil.example.org", ACCOUNT, 600)).await;
        assert_forbidden(
            other_audience.status_code().as_u16(),
            &other_audience.text(),
        );
        let expired = keepalive(google_token(&schedules, ACCOUNT, -300)).await;
        assert_forbidden(expired.status_code().as_u16(), &expired.text());
        let stranger = keepalive(google_token(&schedules, "other@example.org", 600)).await;
        assert_forbidden(stranger.status_code().as_u16(), &stranger.text());

        let schedule_with_job_token = request
            .post("/internal/schedules/sweep")
            .add_header("authorization", bearer(&google_token(&jobs, ACCOUNT, 600)))
            .await;
        assert_forbidden(
            schedule_with_job_token.status_code().as_u16(),
            &schedule_with_job_token.text(),
        );
        let job_with_schedule_token = request
            .post(&format!("/internal/jobs/{}", Uuid::new_v4()))
            .add_header(
                "authorization",
                bearer(&google_token(&schedules, ACCOUNT, 600)),
            )
            .await;
        assert_forbidden(
            job_with_schedule_token.status_code().as_u16(),
            &job_with_schedule_token.text(),
        );

        let good = google_token(&schedules, ACCOUNT, 600);
        for _ in 0..2 {
            let answer = keepalive(good.clone()).await;
            answer.assert_status_ok();
            let body: Value = answer.json();
            assert_eq!(body["ok"], true);
            assert!(
                body["dbSizeMb"].as_i64().is_some_and(|size| size >= 0),
                "{body}"
            );
        }
        for _ in 0..2 {
            request
                .post("/internal/schedules/sweep")
                .add_header("authorization", bearer(&good))
                .await
                .assert_status(axum::http::StatusCode::NO_CONTENT);
        }
        request
            .post("/internal/schedules/nope")
            .add_header("authorization", bearer(&good))
            .await
            .assert_status_not_found();
    })
    .await;
}

#[tokio::test]
#[serial]
async fn the_dev_bypass_runs_each_internal_route_and_a_second_call_adds_nothing() {
    let _env = Environment::set(&[("INTERNAL_DEV_BYPASS", "true")]);
    request::<App, _, _>(|request, ctx| async move {
        run(&ctx.db, "DELETE FROM jobs").await;

        let answer = request.get("/internal/keepalive").await;
        answer.assert_status_ok();
        assert_eq!(answer.json::<Value>()["ok"], true);

        for _ in 0..2 {
            request
                .post("/internal/schedules/daily")
                .await
                .assert_status(axum::http::StatusCode::NO_CONTENT);
        }
        assert_eq!(number(&ctx.db, "SELECT count(*) FROM jobs").await, 6);

        for _ in 0..2 {
            request
                .post("/internal/schedules/monthly")
                .await
                .assert_status(axum::http::StatusCode::NO_CONTENT);
            request
                .post("/internal/schedules/sweep")
                .await
                .assert_status(axum::http::StatusCode::NO_CONTENT);
        }
        assert_eq!(number(&ctx.db, "SELECT count(*) FROM jobs").await, 7);

        let pid = Entity::find()
            .filter(Column::Kind.eq(Kind::BillingAutopay.name()))
            .one(&ctx.db)
            .await
            .unwrap()
            .unwrap()
            .pid;
        for _ in 0..2 {
            request
                .post(&format!("/internal/jobs/{pid}"))
                .await
                .assert_status(axum::http::StatusCode::NO_CONTENT);
        }
        request
            .post("/internal/schedules/nope")
            .await
            .assert_status_not_found();
        request
            .post("/internal/jobs/not-a-pid")
            .await
            .assert_status_not_found();
    })
    .await;
}
