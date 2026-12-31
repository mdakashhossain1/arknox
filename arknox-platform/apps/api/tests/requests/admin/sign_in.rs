use super::support::PROXY_HEADER;
use super::support::PROXY_SECRET;
use arknox_api::{app::App, models::audit_logs, models::staff, staff_access::Role};
use axum::http::StatusCode;
use futures_util::future::join_all;
use loco_rs::testing::prelude::*;
use sea_orm::{ColumnTrait, EntityTrait, PaginatorTrait, QueryFilter};
use serde_json::{json, Value};
use serial_test::serial;

use super::support::{
    environment, password_step, reload, seed, sessions_of, sql, Browser, OWNER, PASSWORD,
};
use crate::requests::prepare_data;

const SIGN_IN: &str = "/api/v1/admin/auth/sign-in";
const SESSION: &str = "/api/v1/admin/auth/session";
const SIGN_OUT: &str = "/api/v1/admin/auth/sign-out";

fn credentials(email: &str, password: &str) -> Value {
    json!({ "email": email, "password": password })
}

#[tokio::test]
#[serial]
async fn the_password_step_opens_a_pending_session() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        seed(&ctx, OWNER, Role::Owner).await;
        let fresh = seed(&ctx, "new@example.org", Role::Support).await;
        sql(
            &ctx,
            &format!(
                "UPDATE staff SET totp_secret = NULL, totp_confirmed_at = NULL, \
                 activated_at = NULL WHERE id = {}",
                fresh.id
            ),
        )
        .await;

        let mut browser = Browser::default();
        let anonymous = browser.get(&server, SESSION).await;
        assert_eq!(anonymous.headers["cache-control"], "private, no-store");
        assert_eq!(anonymous.ok(), json!({ "step": "anonymous" }));

        let body = browser
            .post(
                &server,
                SIGN_IN,
                credentials(" OWNER@example.org ", PASSWORD),
            )
            .await
            .ok();
        assert_eq!(body, json!({ "step": "code" }));
        let cookie = browser.cookie.clone().unwrap();
        assert_eq!(cookie.http_only(), Some(true));
        assert_eq!(browser.get(&server, SESSION).await.ok()["step"], "code");

        let body = browser
            .post(&server, SIGN_IN, credentials("new@example.org", PASSWORD))
            .await
            .ok();
        assert_eq!(body, json!({ "step": "setup" }));
        assert_ne!(browser.cookie.clone().unwrap().value(), cookie.value());

        let mut stale = Browser {
            cookie: Some(cookie),
        };
        assert_eq!(stale.get(&server, SESSION).await.ok()["step"], "anonymous");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn every_refused_password_step_looks_the_same() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        seed(&ctx, OWNER, Role::Owner).await;
        let disabled = seed(&ctx, "off@example.org", Role::Support).await;
        let locked = seed(&ctx, "locked@example.org", Role::Support).await;
        let invited = seed(&ctx, "invited@example.org", Role::Support).await;
        sql(&ctx, &format!("UPDATE staff SET disabled_at = now() WHERE id = {}", disabled.id)).await;
        sql(
            &ctx,
            &format!(
                "UPDATE staff SET password_locked_until = now() + interval '1 minute' WHERE id = {}",
                locked.id
            ),
        )
        .await;
        sql(
            &ctx,
            &format!("UPDATE staff SET password_hash = NULL, activated_at = NULL WHERE id = {}", invited.id),
        )
        .await;

        let mut answers = Vec::new();
        for (email, password) in [
            (OWNER, "not-the-password-at-all"),
            ("nobody@example.org", PASSWORD),
            ("off@example.org", PASSWORD),
            ("locked@example.org", PASSWORD),
            ("invited@example.org", PASSWORD),
        ] {
            let mut browser = Browser::default();
            let answer = browser.post(&server, SIGN_IN, credentials(email, password)).await;
            answer.refused(401, "invalid_credentials");
            assert!(browser.cookie.is_none());
            answers.push(answer.body);
        }
        answers.dedup();
        assert_eq!(answers.len(), 1);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn five_wrong_passwords_lock_the_account_for_a_while() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let owner = seed(&ctx, OWNER, Role::Owner).await;
        let mut browser = Browser::default();
        for _ in 0..5 {
            browser
                .post(
                    &server,
                    SIGN_IN,
                    credentials(OWNER, "not-the-password-at-all"),
                )
                .await
                .refused(401, "invalid_credentials");
        }
        browser
            .post(&server, SIGN_IN, credentials(OWNER, PASSWORD))
            .await
            .refused(401, "invalid_credentials");

        let locks = audit_logs::Entity::find()
            .filter(audit_logs::Column::Action.eq("account_locked"))
            .all(&ctx.db)
            .await
            .unwrap();
        assert_eq!(locks.len(), 1);
        assert!(locks[0].ip.is_some());

        sql(
            &ctx,
            "UPDATE staff SET password_locked_until = now() - interval '1 second'",
        )
        .await;
        browser
            .post(&server, SIGN_IN, credentials(OWNER, PASSWORD))
            .await
            .ok();
        let owner = reload(&ctx, &owner).await;
        assert_eq!(owner.failed_password_count, 0);
        assert!(owner.password_locked_until.is_none());
    })
    .await;
}

#[tokio::test]
#[serial]
async fn parallel_guesses_cannot_pass_the_limit() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let owner = seed(&ctx, OWNER, Role::Owner).await;
        let claims = join_all((0..20).map(|_| owner.claim_password_attempt(&ctx.db))).await;
        let allowed = claims
            .into_iter()
            .filter(|claim| claim.as_ref().unwrap().is_some())
            .count();
        assert_eq!(allowed, 5);

        sql(
            &ctx,
            "UPDATE staff SET failed_password_count = 0, password_locked_until = NULL",
        )
        .await;
        let guesses = (0..20).map(|_| async {
            Browser::default()
                .post(
                    &server,
                    SIGN_IN,
                    credentials(OWNER, "not-the-password-at-all"),
                )
                .await
                .refused(401, "invalid_credentials");
        });
        join_all(guesses).await;
        let owner: staff::Model = reload(&ctx, &owner).await;
        assert_eq!(owner.failed_password_count, 5);
        let locks = audit_logs::Entity::find()
            .filter(audit_logs::Column::Action.eq("account_locked"))
            .count(&ctx.db)
            .await
            .unwrap();
        assert_eq!(locks, 1);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_pending_step_ends_after_ten_minutes_without_sliding() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        seed(&ctx, OWNER, Role::Owner).await;
        let mut browser = password_step(&server, OWNER).await;
        sql(
            &ctx,
            "UPDATE staff_sessions SET created_at = now() - interval '9 minutes'",
        )
        .await;
        assert_eq!(browser.get(&server, SESSION).await.ok()["step"], "code");
        sql(
            &ctx,
            "UPDATE staff_sessions SET created_at = now() - interval '11 minutes'",
        )
        .await;
        assert_eq!(
            browser.get(&server, SESSION).await.ok()["step"],
            "anonymous"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn sign_out_and_disabling_end_the_session_at_once() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let owner = seed(&ctx, OWNER, Role::Owner).await;
        let mut browser = password_step(&server, OWNER).await;
        let mut copy = browser.clone();
        browser.post(&server, SIGN_OUT, json!({})).await.ok();
        assert_eq!(copy.get(&server, SESSION).await.ok()["step"], "anonymous");
        assert!(sessions_of(&ctx, &owner)
            .await
            .iter()
            .all(|session| session.revoked_at.is_some()));

        let mut browser = password_step(&server, OWNER).await;
        sql(&ctx, "UPDATE staff SET disabled_at = now()").await;
        assert_eq!(
            browser.get(&server, SESSION).await.ok()["step"],
            "anonymous"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn staff_and_customer_sessions_do_not_cross() {
    environment();
    request::<App, _, _>(|mut server, ctx| async move {
        seed(&ctx, OWNER, Role::Owner).await;
        let mut staff = password_step(&server, OWNER).await;
        assert_eq!(
            staff.get(&server, "/api/v1/auth/current").await.status,
            401
        );

        prepare_data::sign_in(&mut server, &ctx, "person@example.org").await;
        let current = server.get("/api/v1/auth/current").await;
        current.assert_status_ok();
        let mut customer = Browser {
            cookie: Some(
                server
                    .post("/api/v1/auth/login")
                    .json(&json!({ "email": "person@example.org", "password": prepare_data::PASSWORD }))
                    .await
                    .cookie("arknox_session"),
            ),
        };
        server.clear_cookies();
        assert_eq!(customer.get(&server, SESSION).await.ok()["step"], "anonymous");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_cross_site_write_is_refused() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        seed(&ctx, OWNER, Role::Owner).await;
        for site in ["cross-site", "same-site"] {
            let response = server
                .post(SIGN_IN)
                .add_header(PROXY_HEADER, PROXY_SECRET)
                .add_header("sec-fetch-site", site)
                .json(&credentials(OWNER, PASSWORD))
                .await;
            response.assert_status_forbidden();
        }
    })
    .await;
}

#[tokio::test]
#[serial]
async fn too_many_requests_from_one_address_answer_with_a_code() {
    environment();
    request::<App, _, _>(|server, _ctx| async move {
        let mut last = None;
        for _ in 0..11 {
            last = Some(
                server
                    .post(SIGN_IN)
                    .add_header(PROXY_HEADER, PROXY_SECRET)
                    .add_header("x-test-client-ip", "198.51.100.9")
                    .json(&credentials("nobody@example.org", PASSWORD))
                    .await,
            );
        }
        let last = last.unwrap();
        last.assert_status(StatusCode::TOO_MANY_REQUESTS);
        assert_eq!(last.json::<Value>()["error"], "too_many_attempts");
        assert!(last.headers().contains_key("retry-after"));
    })
    .await;
}
