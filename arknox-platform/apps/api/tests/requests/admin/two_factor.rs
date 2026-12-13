use super::support::Answer;
use arknox_api::{
    app::App,
    models::{audit_logs, staff, staff_backup_codes},
    staff_access::Role,
};
use base64::{engine::general_purpose::STANDARD, Engine};
use chrono::DateTime;
use loco_rs::{app::AppContext, testing::prelude::*, TestServer};
use sea_orm::{ColumnTrait, EntityTrait, PaginatorTrait, QueryFilter};
use serde_json::{json, Value};
use serial_test::serial;
use totp_rs::Secret;

use super::support::{
    backup_codes_of, code, code_at, environment, forget_used_codes, password_step, reload, ring,
    seed, sessions_of, settle_step, sql, wrong_code, Browser, OWNER,
};

const VERIFY: &str = "/api/v1/admin/auth/verify";
const SESSION: &str = "/api/v1/admin/auth/session";
const SECRET: &str = "/api/v1/admin/auth/two-factor/secret";
const CONFIRM: &str = "/api/v1/admin/auth/two-factor/confirm";
const FINISH: &str = "/api/v1/admin/auth/two-factor/finish";
const EXTEND: &str = "/api/v1/admin/auth/extend";

async fn count(ctx: &AppContext, action: &str) -> u64 {
    audit_logs::Entity::find()
        .filter(audit_logs::Column::Action.eq(action))
        .count(&ctx.db)
        .await
        .unwrap()
}

async fn verify(browser: &mut Browser, server: &TestServer, code: &str) -> Answer {
    browser.post(server, VERIFY, json!({ "code": code })).await
}

async fn signed_in(server: &TestServer, ctx: &AppContext, email: &str) -> Browser {
    let mut browser = password_step(server, email).await;
    verify(&mut browser, server, &code(0).await).await.ok();
    forget_used_codes(ctx).await;
    browser
}

/// A person who has a password and has not yet set up an authenticator.
async fn unenrolled(ctx: &AppContext) -> staff::Model {
    let person = seed(ctx, OWNER, Role::Owner).await;
    sql(
        ctx,
        "UPDATE staff SET totp_secret = NULL, totp_confirmed_at = NULL, activated_at = NULL",
    )
    .await;
    person
}

async fn new_secret(browser: &mut Browser, server: &TestServer) -> Vec<u8> {
    let body = browser.post(server, SECRET, json!({})).await.ok();
    let base32 = body["secret"].as_str().unwrap();
    assert!(body["uri"]
        .as_str()
        .unwrap()
        .starts_with("otpauth://totp/Arknox:"));
    assert!(body["uri"].as_str().unwrap().contains(base32));
    Secret::try_from_base32(base32).unwrap().as_bytes().to_vec()
}

#[tokio::test]
#[serial]
async fn a_code_completes_the_sign_in_with_a_new_session() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let owner = seed(&ctx, OWNER, Role::Owner).await;
        let mut browser = password_step(&server, OWNER).await;
        let mut pending = browser.clone();

        let body = verify(&mut browser, &server, &code(0).await).await.ok();
        assert_eq!(body["session"]["step"], "ready");
        assert_eq!(body["session"]["staff"]["pid"], owner.pid.to_string());
        assert_eq!(body["session"]["staff"]["twoFactor"], true);
        assert!(body.get("backupCodesLeft").is_none());
        assert_ne!(
            browser.cookie.clone().unwrap().value(),
            pending.cookie.clone().unwrap().value()
        );
        assert_eq!(
            pending.get(&server, SESSION).await.ok()["step"],
            "anonymous"
        );
        verify(&mut pending, &server, &code(1).await)
            .await
            .refused(404, "not_found");

        assert_eq!(browser.get(&server, SESSION).await.ok()["step"], "ready");
        assert!(reload(&ctx, &owner).await.last_sign_in_at.is_some());
        let sign_in = audit_logs::Entity::find()
            .filter(audit_logs::Column::Action.eq("sign_in"))
            .one(&ctx.db)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(sign_in.actor_pid, Some(owner.pid));
        assert!(sign_in.ip.is_some());
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_code_is_accepted_once_and_only_one_step_either_side() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        seed(&ctx, OWNER, Role::Owner).await;
        let mut browser = password_step(&server, OWNER).await;
        settle_step().await;
        for far in [-2, 2] {
            verify(&mut browser, &server, &code(far).await)
                .await
                .refused(400, "invalid_code");
        }
        verify(&mut browser, &server, &code(0).await).await.ok();

        let mut again = password_step(&server, OWNER).await;
        for spent in [0, -1] {
            verify(&mut again, &server, &code(spent).await)
                .await
                .refused(400, "invalid_code");
        }
        verify(&mut again, &server, &code(1).await).await.ok();

        forget_used_codes(&ctx).await;
        let mut late = password_step(&server, OWNER).await;
        verify(&mut late, &server, &code(-1).await).await.ok();
    })
    .await;
}

#[tokio::test]
#[serial]
async fn five_wrong_codes_lock_the_code_step() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let owner = seed(&ctx, OWNER, Role::Owner).await;
        let mut browser = password_step(&server, OWNER).await;
        for wrong in [
            wrong_code(),
            "AAAA-AAAA".to_owned(),
            "1".to_owned(),
            wrong_code(),
            wrong_code(),
        ] {
            verify(&mut browser, &server, &wrong)
                .await
                .refused(400, "invalid_code");
        }
        verify(&mut browser, &server, &code(0).await)
            .await
            .refused(429, "too_many_attempts");
        assert_eq!(count(&ctx, "code_failed").await, 5);
        assert_eq!(count(&ctx, "account_locked").await, 1);

        sql(
            &ctx,
            "UPDATE staff SET code_locked_until = now() - interval '1 second'",
        )
        .await;
        verify(&mut browser, &server, &code(0).await).await.ok();
        assert_eq!(reload(&ctx, &owner).await.failed_code_count, 0);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_backup_code_works_once_however_it_is_typed() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let owner = seed(&ctx, OWNER, Role::Owner).await;
        for stored in ["01ABCDEF", "GHJKMNPQ"] {
            let (key_id, hash) = ring().hash(stored.as_bytes());
            sql(
                &ctx,
                &format!(
                    "INSERT INTO staff_backup_codes (staff_id, code_hash, key_id) \
                     VALUES ({}, decode('{}', 'base64'), '{key_id}')",
                    owner.id,
                    STANDARD.encode(&hash)
                ),
            )
            .await;
        }

        let mut browser = password_step(&server, OWNER).await;
        let body = verify(&mut browser, &server, " oi ab-cdef ").await.ok();
        assert_eq!(body["session"]["step"], "ready");
        assert_eq!(body["backupCodesLeft"], 1);
        assert_eq!(count(&ctx, "backup_code_used").await, 1);

        let mut again = password_step(&server, OWNER).await;
        verify(&mut again, &server, "01AB-CDEF")
            .await
            .refused(400, "invalid_code");
        let body = verify(&mut again, &server, "ghjkmnpq").await.ok();
        assert_eq!(body["backupCodesLeft"], 0);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn setting_up_an_authenticator_is_needed_before_the_app_opens() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let owner = unenrolled(&ctx).await;
        let mut browser = password_step(&server, OWNER).await;
        let mut second = password_step(&server, OWNER).await;

        browser
            .post(&server, FINISH, json!({}))
            .await
            .refused(404, "not_found");
        browser
            .post(&server, EXTEND, json!({}))
            .await
            .refused(404, "not_found");
        let secret = new_secret(&mut browser, &server).await;
        assert_eq!(secret.len(), 20);
        let stored = reload(&ctx, &owner).await.totp_pending_secret.unwrap();
        assert!(!stored
            .windows(secret.len())
            .any(|part| part == secret.as_slice()));

        settle_step().await;
        browser
            .post(&server, CONFIRM, json!({ "code": wrong_code() }))
            .await
            .refused(400, "invalid_code");
        let body = browser
            .post(&server, CONFIRM, json!({ "code": code_at(&secret, 0) }))
            .await
            .ok();
        let codes: Vec<&str> = body["backupCodes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|code| code.as_str().unwrap())
            .collect();
        assert_eq!(codes.len(), 10);
        for code in &codes {
            assert_eq!(code.len(), 9);
            assert!(code.chars().enumerate().all(|(index, c)| match index {
                4 => c == '-',
                _ => "0123456789ABCDEFGHJKMNPQRSTVWXYZ".contains(c),
            }));
        }
        assert_eq!(backup_codes_of(&ctx, &owner).await.len(), 10);

        second
            .post(&server, SECRET, json!({}))
            .await
            .refused(404, "not_found");
        browser
            .post(&server, SECRET, json!({}))
            .await
            .refused(404, "not_found");

        let person = reload(&ctx, &owner).await;
        assert!(person.activated_at.is_some());
        assert!(person.totp_pending_secret.is_none());
        let session = browser.post(&server, FINISH, json!({})).await.ok();
        assert_eq!(session["step"], "ready");
        assert_eq!(session["staff"]["status"], "active");
        browser.post(&server, EXTEND, json!({})).await.ok();
        assert_eq!(count(&ctx, "two_factor_enrolled").await, 1);
        assert_eq!(count(&ctx, "sign_in").await, 1);

        let mut next = password_step(&server, OWNER).await;
        assert_eq!(next.get(&server, SESSION).await.ok()["step"], "code");
        verify(&mut next, &server, codes[0]).await.ok();
    })
    .await;
}

#[tokio::test]
#[serial]
async fn moving_the_authenticator_needs_a_recent_code_and_keeps_the_old_one_until_confirmed() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let owner = seed(&ctx, OWNER, Role::Owner).await;
        let mut browser = signed_in(&server, &ctx, OWNER).await;
        let mut elsewhere = signed_in(&server, &ctx, OWNER).await;
        browser
            .post(&server, SECRET, json!({}))
            .await
            .refused(404, "not_found");

        sql(
            &ctx,
            "UPDATE staff_sessions SET reauth_until = now() + interval '10 minutes'",
        )
        .await;
        let secret = new_secret(&mut browser, &server).await;
        signed_in(&server, &ctx, OWNER).await;

        settle_step().await;
        let body = browser
            .post(&server, CONFIRM, json!({ "code": code_at(&secret, 0) }))
            .await
            .ok();
        assert_eq!(body["backupCodes"].as_array().unwrap().len(), 10);
        assert_eq!(count(&ctx, "authenticator_changed").await, 1);
        browser
            .post(&server, SECRET, json!({}))
            .await
            .refused(404, "not_found");
        assert_eq!(browser.get(&server, SESSION).await.ok()["step"], "ready");
        assert_eq!(
            elsewhere.get(&server, SESSION).await.ok()["step"],
            "anonymous"
        );

        forget_used_codes(&ctx).await;
        let mut next = password_step(&server, OWNER).await;
        verify(&mut next, &server, &code(0).await)
            .await
            .refused(400, "invalid_code");
        verify(&mut next, &server, &code_at(&secret, 0)).await.ok();
        assert!(reload(&ctx, &owner).await.two_factor());

        sql(
            &ctx,
            "UPDATE staff_sessions SET reauth_until = now() - interval '1 second'",
        )
        .await;
        browser
            .post(&server, SECRET, json!({}))
            .await
            .refused(404, "not_found");
    })
    .await;
}

fn expires_at(body: &Value) -> i64 {
    body["expiresAt"].as_i64().unwrap()
}

#[tokio::test]
#[serial]
async fn a_signed_in_session_slides_and_still_ends() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let owner = seed(&ctx, OWNER, Role::Owner).await;
        let mut browser = signed_in(&server, &ctx, OWNER).await;

        sql(
            &ctx,
            "UPDATE staff_sessions SET last_seen_at = now() - interval '29 minutes'",
        )
        .await;
        let looked = browser.get(&server, SESSION).await.ok();
        let extended = browser.post(&server, EXTEND, json!({})).await.ok();
        assert!(expires_at(&extended) - expires_at(&looked) > 28 * 60 * 1000);

        sql(
            &ctx,
            "UPDATE staff_sessions SET created_at = now() - interval '479 minutes'",
        )
        .await;
        let last = browser.post(&server, EXTEND, json!({})).await.ok();
        let started = sessions_of(&ctx, &owner)
            .await
            .into_iter()
            .find(|session| session.revoked_at.is_none())
            .unwrap()
            .created_at;
        let limit = DateTime::from_timestamp_millis(expires_at(&last)).unwrap();
        let life = (limit - started.to_utc()).num_milliseconds();
        assert!(
            (8 * 3_600_000 - 1..=8 * 3_600_000).contains(&life),
            "{life}"
        );

        sql(
            &ctx,
            "UPDATE staff_sessions SET created_at = now() - interval '481 minutes'",
        )
        .await;
        browser
            .post(&server, EXTEND, json!({}))
            .await
            .refused(404, "not_found");

        let mut browser = signed_in(&server, &ctx, OWNER).await;
        sql(
            &ctx,
            "UPDATE staff_sessions SET last_seen_at = now() - interval '31 minutes'",
        )
        .await;
        assert_eq!(
            browser.get(&server, SESSION).await.ok()["step"],
            "anonymous"
        );
        browser
            .post(&server, EXTEND, json!({}))
            .await
            .refused(404, "not_found");
        let codes = staff_backup_codes::Entity::find()
            .all(&ctx.db)
            .await
            .unwrap()
            .len();
        assert_eq!(codes, 0);
    })
    .await;
}
