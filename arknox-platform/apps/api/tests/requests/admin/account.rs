use arknox_api::{app::App, models::audit_logs, staff_access::Role};
use loco_rs::{app::AppContext, testing::prelude::*};
use sea_orm::{ColumnTrait, EntityTrait, PaginatorTrait, QueryFilter};
use serde_json::{json, Value};
use serial_test::serial;

use super::{
    audit::signed_in,
    support::{
        code, environment, forget_used_codes, password_step, reload, seed, sql, Browser, OWNER,
        PASSWORD,
    },
};

const ACCOUNT: &str = "/api/v1/admin/account";
const PASSWORD_ROUTE: &str = "/api/v1/admin/account/password";
const SESSION: &str = "/api/v1/admin/auth/session";
const HELP: &str = "help@example.org";
const NEXT: &str = "seven-lanterns-drift-past-midnight";

async fn count(ctx: &AppContext, action: &str) -> u64 {
    audit_logs::Entity::find()
        .filter(audit_logs::Column::Action.eq(action))
        .count(&ctx.db)
        .await
        .unwrap()
}

/// Numbers are only ever times or counts, and no field is a row id or a secret.
fn leaks(value: &Value) -> Vec<String> {
    const ALLOWED_NUMBERS: &[&str] = &["expiresAt", "backupCodesLeft", "amount"];
    match value {
        Value::Object(map) => map
            .iter()
            .flat_map(|(key, inner)| {
                let lower = key.to_lowercase();
                let bad = key == "id"
                    || key.ends_with("Id")
                    || key.ends_with("_id")
                    || lower.contains("hash")
                    || lower.contains("secret")
                    || (inner.is_number() && !ALLOWED_NUMBERS.contains(&key.as_str()));
                let mut found = leaks(inner);
                found.extend(bad.then(|| format!("{key}: {inner}")));
                found
            })
            .collect(),
        Value::Array(items) => items.iter().flat_map(leaks).collect(),
        _ => Vec::new(),
    }
}

#[tokio::test]
#[serial]
async fn a_person_reads_and_renames_their_own_account() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let person = seed(&ctx, HELP, Role::Support).await;
        let mut browser = signed_in(&server, &ctx, HELP).await;

        let account = browser.get(&server, ACCOUNT).await.ok();
        assert_eq!(account["backupCodesLeft"], 0);
        assert!(account["passwordChangedAt"].as_str().is_some());
        assert!(account["authenticatorSince"].as_str().is_some());

        for name in ["", "x", "<script>"] {
            browser
                .patch(&server, ACCOUNT, json!({ "name": name }))
                .await
                .refused(400, "invalid_name");
        }
        let session = browser
            .patch(&server, ACCOUNT, json!({ "name": " Mira " }))
            .await
            .ok();
        assert_eq!(session["staff"]["name"], "Mira");
        assert_eq!(reload(&ctx, &person).await.name, "Mira");
        assert_eq!(count(&ctx, "profile_updated").await, 1);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn changing_the_password_needs_the_current_one_and_ends_other_sessions() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        seed(&ctx, OWNER, Role::Owner).await;
        let mut browser = signed_in(&server, &ctx, OWNER).await;
        let mut elsewhere = signed_in(&server, &ctx, OWNER).await;
        let change = |current: &str, next: &str| json!({ "current": current, "next": next });

        for (body, status, error) in [
            (
                change("not-the-password-at-all", NEXT),
                400,
                "wrong_password",
            ),
            (change(PASSWORD, PASSWORD), 400, "same_password"),
            (change(PASSWORD, "password1234"), 400, "weak_password"),
        ] {
            browser
                .post(&server, PASSWORD_ROUTE, body)
                .await
                .refused(status, error);
        }
        let old_cookie = browser.cookie.clone().unwrap();
        browser
            .post(&server, PASSWORD_ROUTE, change(PASSWORD, NEXT))
            .await
            .ok();
        assert_ne!(browser.cookie.clone().unwrap().value(), old_cookie.value());
        assert_eq!(browser.get(&server, SESSION).await.ok()["step"], "ready");
        assert_eq!(
            elsewhere.get(&server, SESSION).await.ok()["step"],
            "anonymous"
        );
        assert_eq!(count(&ctx, "password_changed").await, 1);
        Browser::default()
            .post(
                &server,
                "/api/v1/admin/auth/sign-in",
                json!({ "email": OWNER, "password": PASSWORD }),
            )
            .await
            .refused(401, "invalid_credentials");

        sql(&ctx, "UPDATE staff SET failed_password_count = 0").await;
        for _ in 0..5 {
            browser
                .post(&server, PASSWORD_ROUTE, change(PASSWORD, NEXT))
                .await
                .refused(400, "wrong_password");
        }
        browser
            .post(
                &server,
                PASSWORD_ROUTE,
                change(NEXT, "another-long-unusual-phrase-42"),
            )
            .await
            .refused(429, "too_many_attempts");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_checked_code_allows_moving_the_authenticator_and_new_backup_codes_replace_old_ones() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        seed(&ctx, OWNER, Role::Owner).await;
        let mut browser = signed_in(&server, &ctx, OWNER).await;
        let secret = "/api/v1/admin/auth/two-factor/secret";
        browser
            .post(&server, secret, json!({}))
            .await
            .refused(404, "not_found");
        browser
            .post(
                &server,
                "/api/v1/admin/account/check-code",
                json!({ "code": code(0).await }),
            )
            .await
            .ok();
        browser.post(&server, secret, json!({})).await.ok();
        sql(
            &ctx,
            "UPDATE staff_sessions SET reauth_until = reauth_until - interval '10 minutes'",
        )
        .await;
        browser
            .post(&server, secret, json!({}))
            .await
            .refused(404, "not_found");

        let replace = "/api/v1/admin/account/backup-codes";
        forget_used_codes(&ctx).await;
        let old = browser
            .post(&server, replace, json!({ "code": code(0).await }))
            .await
            .ok();
        forget_used_codes(&ctx).await;
        let new = browser
            .post(&server, replace, json!({ "code": code(0).await }))
            .await
            .ok();
        assert_eq!(count(&ctx, "backup_codes_replaced").await, 2);
        assert_eq!(
            browser.get(&server, ACCOUNT).await.ok()["backupCodesLeft"],
            10
        );

        let mut next = password_step(&server, OWNER).await;
        let verify = "/api/v1/admin/auth/verify";
        next.post(&server, verify, json!({ "code": old["backupCodes"][0] }))
            .await
            .refused(400, "invalid_code");
        next.post(&server, verify, json!({ "code": new["backupCodes"][0] }))
            .await
            .ok();
    })
    .await;
}

#[tokio::test]
#[serial]
async fn no_admin_response_exposes_a_row_id_or_a_stored_secret() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        seed(&ctx, OWNER, Role::Owner).await;
        let mut browser = signed_in(&server, &ctx, OWNER).await;
        browser
            .patch(&server, ACCOUNT, json!({ "name": "Mira" }))
            .await
            .ok();
        for path in [
            SESSION,
            ACCOUNT,
            "/api/v1/admin/staff",
            "/api/v1/admin/audit",
        ] {
            let body = browser.get(&server, path).await.ok();
            assert_eq!(leaks(&body), Vec::<String>::new(), "{path}: {body}");
        }
        let body = browser
            .post(&server, "/api/v1/admin/auth/extend", json!({}))
            .await
            .ok();
        assert_eq!(leaks(&body), Vec::<String>::new(), "{body}");
    })
    .await;
}
