use arknox_api::app::App;
use loco_rs::testing::prelude::*;
use serde_json::{json, Value};
use serial_test::serial;

use super::mailbox::link_token;
use super::prepare_data::{sign_in, PASSWORD};

const EMAIL: &str = "person@example.org";
const NEW_PASSWORD: &str = "a-brand-new-password";

/// Whole words only, so that `paid` is not read as an id.
fn is_id_key(key: &str) -> bool {
    matches!(key, "id" | "ids")
        || ["Id", "Ids", "_id", "_ids"]
            .iter()
            .any(|end| key.ends_with(end))
}

fn holds_number(value: &Value) -> bool {
    match value {
        Value::Number(_) => true,
        Value::Array(items) => items.iter().any(holds_number),
        _ => false,
    }
}

pub fn leaks(value: &Value) -> Vec<String> {
    match value {
        Value::Object(map) => map
            .iter()
            .flat_map(|(key, inner)| {
                let mut found = leaks(inner);
                if key == "id" || (is_id_key(key) && holds_number(inner)) {
                    found.push(format!("{key}: {inner}"));
                }
                found
            })
            .collect(),
        Value::Array(items) => items.iter().flat_map(leaks).collect(),
        _ => Vec::new(),
    }
}

macro_rules! checked {
    ($call:expr) => {{
        let response = $call.await;
        let body: Value = response.json();
        assert_eq!(leaks(&body), Vec::<String>::new(), "in {body}");
        (response, body)
    }};
}

macro_rules! ok {
    ($call:expr) => {{
        let (response, body) = checked!($call);
        response.assert_status_ok();
        body
    }};
}

#[test]
fn the_walker_finds_numeric_ids() {
    let sample =
        json!([{ "a": { "id": "x", "user_id": 1, "keyIds": [2], "pid": "ok", "paid": 5 } }]);
    assert_eq!(leaks(&sample).len(), 3);
}

#[tokio::test]
#[serial]
async fn no_response_exposes_a_row_id() {
    request::<App, _, _>(|mut request, ctx| async move {
        request.save_cookies();
        ok!(request
            .post("/api/v1/auth/register")
            .json(&json!({ "name": "Test User", "email": EMAIL, "password": PASSWORD })));
        ok!(request
            .post("/api/v1/auth/login")
            .json(&json!({ "email": EMAIL, "password": PASSWORD })));
        ok!(request.get("/api/v1/auth/current"));
        ok!(request.post("/api/v1/auth/verification"));
        ok!(request
            .post("/api/v1/auth/verify")
            .add_header("x-test-client-ip", "203.0.113.9")
            .json(&json!({ "token": link_token(&ctx, "verify-email") })));
        checked!(request
            .post("/api/v1/auth/verify")
            .add_header("x-test-client-ip", "203.0.113.9")
            .json(&json!({ "token": "unknown" })));
        ok!(request
            .patch("/api/v1/auth/current")
            .json(&json!({ "name": "New Name" })));
        checked!(request
            .patch("/api/v1/auth/current")
            .json(&json!({ "name": "a" })));
        checked!(request
            .post("/api/v1/auth/password")
            .json(&json!({ "current_password": "wrong-password-here", "password": NEW_PASSWORD })));
        ok!(request
            .post("/api/v1/auth/password")
            .json(&json!({ "current_password": PASSWORD, "password": NEW_PASSWORD })));

        ok!(request
            .post("/api/v1/organizations")
            .json(&json!({ "name": "Second" })));
        let listed = ok!(request.get("/api/v1/organizations"));
        let url = format!(
            "/api/v1/organizations/{}",
            listed[0]["pid"].as_str().unwrap()
        );
        ok!(request.patch(&url).json(&json!({ "name": "Renamed" })));
        let keys_url = format!("{url}/api-keys");
        let issued = ok!(request.post(&keys_url).json(&json!({ "name": "server" })));
        ok!(request.get(&keys_url));
        let bearer = format!("Bearer {}", issued["key"].as_str().unwrap());
        ok!(request
            .get("/api/v1/whoami")
            .add_header("authorization", bearer.clone()));
        ok!(request.delete(&format!(
            "{keys_url}/{}",
            issued["details"]["pid"].as_str().unwrap()
        )));
        checked!(request
            .get("/api/v1/whoami")
            .add_header("authorization", bearer));

        ok!(request.post("/api/v1/auth/logout"));
        checked!(request.get("/api/v1/auth/current"));

        ok!(request
            .post("/api/v1/auth/resend-verification-mail")
            .json(&json!({ "email": EMAIL })));
        ok!(request
            .post("/api/v1/auth/forgot")
            .json(&json!({ "email": EMAIL })));
        ok!(request
            .post("/api/v1/auth/reset")
            .json(&json!({ "token": link_token(&ctx, "reset-password"), "password": PASSWORD })));

        sign_in(&mut request, &ctx, "second@example.org").await;
        checked!(request.get(&keys_url));
        ok!(request.post("/api/v1/auth/logout-all"));
    })
    .await;
}
