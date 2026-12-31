//! The website contact form and the staff inbox for its messages.

use arknox_api::{
    app::App,
    models::{audit_logs, contact_messages},
    staff_access::Role,
};
use axum_test::TestResponse;
use loco_rs::{prelude::*, TestServer};
use sea_orm::ConnectionTrait;
use serde_json::{json, Value};
use serial_test::serial;

use super::{
    admin::support::{environment, next_ip},
    billing::support::{ok, staff, ADMIN},
    mailbox::{last_mail_text, sent},
};

const PATH: &str = "/api/v1/public/contact";

fn form(email: &str) -> Value {
    json!({
        "name": "Asha Verma",
        "email": email,
        "phone": "+91 98765 43210",
        "service": "Web Development",
        "message": "I need a small website for my shop.\nPlease call me.",
    })
}

async fn post(server: &TestServer, ip: &str, body: &Value) -> TestResponse {
    server
        .post(PATH)
        .add_header("x-test-client-ip", ip)
        .json(body)
        .await
}

async fn post_refused(server: &TestServer, ip: &str, body: &Value) -> TestResponse {
    server
        .post(PATH)
        .add_header("x-test-client-ip", ip)
        .json(body)
        .expect_failure()
        .await
}

async fn fresh(ctx: &AppContext) {
    ctx.db
        .execute_unprepared(
            "DELETE FROM contact_messages; UPDATE company_profile SET email = 'hello@example.org'",
        )
        .await
        .unwrap();
}

async fn stored(ctx: &AppContext) -> Vec<contact_messages::Model> {
    contact_messages::Entity::find().all(&ctx.db).await.unwrap()
}

#[tokio::test]
#[serial]
async fn a_message_is_stored_and_the_support_address_is_mailed() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        fresh(&ctx).await;
        let before = sent(&ctx);
        let answer = post(&server, &next_ip(), &form("Asha@Example.org")).await;
        answer.assert_status(axum::http::StatusCode::CREATED);
        assert_eq!(answer.json::<Value>(), json!({ "ok": true }));
        let rows = stored(&ctx).await;
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].email, "asha@example.org");
        assert_eq!(rows[0].status, "new");
        assert_eq!(sent(&ctx), before + 1);
        let mail = last_mail_text(&ctx);
        assert!(mail.contains("hello@example.org"));
        assert!(mail.contains("I need a small website"));
        assert!(mail.contains(&rows[0].pid.to_string()));
        let subject = mail
            .lines()
            .find(|line| line.starts_with("Subject:"))
            .unwrap_or_default();
        assert!(!subject.contains("website for my shop"));
    })
    .await;
}

#[tokio::test]
#[serial]
async fn bad_input_is_refused_with_a_code_and_nothing_is_stored() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        fresh(&ctx).await;
        let cases = [
            ("name", json!("A"), "invalid_name"),
            ("name", json!("Asha <b>"), "invalid_name"),
            ("email", json!("not-an-email"), "invalid_email"),
            (
                "email",
                json!("a@example.org\nbcc:x@example.org"),
                "invalid_email",
            ),
            ("email", json!("a?cc=x@example.org"), "invalid_email"),
            ("email", json!("a&bcc=x@example.org"), "invalid_email"),
            ("email", json!("a%0Abcc:x@example.org"), "invalid_email"),
            ("phone", json!("call me maybe"), "invalid_phone"),
            ("phone", json!("12345"), "invalid_phone"),
            ("service", json!("Hacking"), "invalid_service"),
            ("message", json!("   "), "invalid_message"),
            ("message", json!("x".repeat(1001)), "invalid_message"),
            ("message", json!("bell \u{7} inside"), "invalid_message"),
            ("message", json!("hidden \u{202e} text"), "invalid_message"),
        ];
        for (field, value, code) in cases {
            let mut body = form("asha@example.org");
            body[field] = value;
            let answer = post_refused(&server, &next_ip(), &body).await;
            answer.assert_status(axum::http::StatusCode::BAD_REQUEST);
            assert_eq!(answer.json::<Value>()["error"], code, "{field}");
        }
        assert_eq!(stored(&ctx).await.len(), 0);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn digits_of_other_scripts_are_stored_as_ascii() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        fresh(&ctx).await;
        let mut body = form("asha@example.org");
        body["phone"] = json!("+٩١ ٩٨٧٦٥ ४३२१०");
        post(&server, &next_ip(), &body)
            .await
            .assert_status(axum::http::StatusCode::CREATED);
        let rows = stored(&ctx).await;
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].phone, "+91 98765 43210");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn parallel_messages_from_one_address_stay_within_the_hourly_cap() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        fresh(&ctx).await;
        let body = form("asha@example.org");
        let ips: Vec<String> = (0..6).map(|_| next_ip()).collect();
        let answers =
            futures_util::future::join_all(ips.iter().map(|ip| post(&server, ip, &body))).await;
        let created = answers
            .iter()
            .filter(|answer| answer.status_code() == axum::http::StatusCode::CREATED)
            .count();
        assert_eq!(created, 3);
        assert_eq!(stored(&ctx).await.len(), 3);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn the_honeypot_looks_like_success_but_stores_and_mails_nothing() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        fresh(&ctx).await;
        let before = sent(&ctx);
        let mut body = form("bot@example.org");
        body["website"] = json!("https://spam.example");
        let answer = post(&server, &next_ip(), &body).await;
        answer.assert_status(axum::http::StatusCode::CREATED);
        assert_eq!(answer.json::<Value>(), json!({ "ok": true }));
        assert_eq!(stored(&ctx).await.len(), 0);
        assert_eq!(sent(&ctx), before);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn one_address_may_write_three_times_an_hour() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        fresh(&ctx).await;
        for _ in 0..3 {
            post(&server, &next_ip(), &form("asha@example.org"))
                .await
                .assert_status(axum::http::StatusCode::CREATED);
        }
        let refused = post_refused(&server, &next_ip(), &form("ASHA@example.org")).await;
        refused.assert_status(axum::http::StatusCode::TOO_MANY_REQUESTS);
        assert_eq!(refused.json::<Value>()["error"], "too_many_attempts");
        assert!(!refused.header("retry-after").is_empty());
        assert_eq!(stored(&ctx).await.len(), 3);
        post(&server, &next_ip(), &form("other@example.org"))
            .await
            .assert_status(axum::http::StatusCode::CREATED);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn one_client_address_may_write_three_times_an_hour() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        fresh(&ctx).await;
        let ip = next_ip();
        for index in 0..3 {
            post(&server, &ip, &form(&format!("person{index}@example.org")))
                .await
                .assert_status(axum::http::StatusCode::CREATED);
        }
        let refused = post_refused(&server, &ip, &form("person9@example.org")).await;
        refused.assert_status(axum::http::StatusCode::TOO_MANY_REQUESTS);
        assert!(!refused.header("retry-after").is_empty());
        assert_eq!(stored(&ctx).await.len(), 3);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn the_purge_deletes_year_old_messages_and_forgets_old_addresses() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        fresh(&ctx).await;
        for (email, age) in [("fresh@example.org", "1 hour"), ("week@example.org", "10 days"), ("old@example.org", "13 months")] {
            post(&server, &next_ip(), &form(email))
                .await
                .assert_status(axum::http::StatusCode::CREATED);
            ctx.db
                .execute_unprepared(&format!(
                    "UPDATE contact_messages SET created_at = now() - interval '{age}' WHERE email = '{email}'"
                ))
                .await
                .unwrap();
        }
        arknox_api::contact::purge(&ctx).await.unwrap();
        let mut rows = stored(&ctx).await;
        rows.sort_by(|a, b| a.email.cmp(&b.email));
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].email, "fresh@example.org");
        assert!(rows[0].ip.is_some());
        assert_eq!(rows[1].email, "week@example.org");
        assert!(rows[1].ip.is_none());
    })
    .await;
}

#[tokio::test]
#[serial]
async fn past_the_daily_cap_a_message_is_stored_without_a_mail() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        fresh(&ctx).await;
        ctx.db
            .execute_unprepared(
                "INSERT INTO contact_messages (name, email, phone, service, message)
                 SELECT 'Filler', 'filler' || n || '@example.org', '1234567', 'Other', 'x'
                 FROM generate_series(1, 200) AS n",
            )
            .await
            .unwrap();
        let before = sent(&ctx);
        post(&server, &next_ip(), &form("asha@example.org"))
            .await
            .assert_status(axum::http::StatusCode::CREATED);
        assert_eq!(stored(&ctx).await.len(), 201);
        assert_eq!(sent(&ctx), before);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn one_client_is_limited_by_its_address() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        fresh(&ctx).await;
        let ip = next_ip();
        for _ in 0..10 {
            post_refused(&server, &ip, &json!({})).await;
        }
        let refused = post_refused(&server, &ip, &form("asha@example.org")).await;
        refused.assert_status(axum::http::StatusCode::TOO_MANY_REQUESTS);
        assert_eq!(refused.json::<Value>()["error"], "too_many_attempts");
        assert!(!refused.header("retry-after").is_empty());
        assert_eq!(stored(&ctx).await.len(), 0);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn staff_read_the_inbox_and_mark_a_message_handled_once() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        fresh(&ctx).await;
        post(&server, &next_ip(), &form("asha@example.org")).await;
        let mut support = staff(&server, &ctx, "support@example.org", Role::Support).await;
        let list = ok(support
            .get(&server, &format!("{ADMIN}/contact-messages"))
            .await);
        assert_eq!(list["total"], 1);
        let pid = list["items"][0]["pid"].as_str().unwrap().to_owned();
        assert!(list["items"][0].get("message").is_none());
        assert!(list["items"][0].get("id").is_none());
        let new_only = ok(support
            .get(&server, &format!("{ADMIN}/contact-messages?status=handled"))
            .await);
        assert_eq!(new_only["total"], 0);
        support
            .get(&server, &format!("{ADMIN}/contact-messages?status=bogus"))
            .await
            .refused(400, "invalid_request");

        let item = ok(support
            .get(&server, &format!("{ADMIN}/contact-messages/{pid}"))
            .await);
        assert_eq!(item["status"], "new");
        assert!(item["message"].as_str().unwrap().contains("small website"));
        assert!(item.get("id").is_none() && item.get("ip").is_none());

        let path = format!("{ADMIN}/contact-messages/{pid}/handle");
        for _ in 0..2 {
            let done = ok(support.post(&server, &path, json!({})).await);
            assert_eq!(done["status"], "handled");
        }
        let logged = audit_logs::Entity::find()
            .filter(audit_logs::Column::Action.eq("contact_message_handled"))
            .all(&ctx.db)
            .await
            .unwrap();
        assert_eq!(logged.len(), 1);
        support
            .get(
                &server,
                &format!("{ADMIN}/contact-messages/00000000-0000-4000-8000-000000000000"),
            )
            .await
            .refused(404, "not_found");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn finance_staff_do_not_see_the_inbox() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        fresh(&ctx).await;
        let mut money = staff(&server, &ctx, "money@example.org", Role::Finance).await;
        let answer = money
            .get(&server, &format!("{ADMIN}/contact-messages"))
            .await;
        assert!(matches!(answer.status, 403 | 404), "{}", answer.body);
    })
    .await;
}
