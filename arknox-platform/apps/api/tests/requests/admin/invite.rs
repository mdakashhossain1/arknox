use super::support::Answer;
use arknox_api::{
    app::App,
    models::{audit_logs, staff},
    staff_access::Role,
    tasks::staff_owner,
};
use chrono::{Duration, Utc};
use loco_rs::{
    app::{AppContext, Hooks},
    boot::{run_task, StartMode},
    config::Config,
    environment::Environment,
    task,
    testing::prelude::*,
    TestServer,
};
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};
use serde_json::{json, Value};
use serial_test::serial;
use std::env;
use std::fs;
use totp_rs::Secret;

use super::support::{
    backup_codes_of, code, code_at, environment, forget_used_codes, password_step, reload, seed,
    sessions_of, settle_step, sql, wrong_code, Browser, OWNER, PASSWORD,
};

const INVITES: &str = "/api/v1/admin/staff/invites";
const LOOK_UP: &str = "/api/v1/admin/auth/invite";
const ACCEPT: &str = "/api/v1/admin/auth/invite/accept";
const SIGN_IN: &str = "/api/v1/admin/auth/sign-in";
const SESSION: &str = "/api/v1/admin/auth/session";
const NEW: &str = "newcomer@example.org";
const NEW_PASSWORD: &str = "seven-lanterns-drift-past-midnight";

async fn owner_signed_in(server: &TestServer, ctx: &AppContext) -> Browser {
    seed(ctx, OWNER, Role::Owner).await;
    let mut browser = password_step(server, OWNER).await;
    browser
        .post(
            server,
            "/api/v1/admin/auth/verify",
            json!({ "code": code(0).await }),
        )
        .await
        .ok();
    forget_used_codes(ctx).await;
    browser
}

async fn invite(browser: &mut Browser, server: &TestServer, email: &str) -> Answer {
    let body = json!({ "email": email, "role": "support", "code": code(0).await });
    browser.post(server, INVITES, body).await
}

fn mailed_token(ctx: &AppContext) -> String {
    let message = ctx
        .mailer
        .as_ref()
        .unwrap()
        .deliveries()
        .messages
        .pop()
        .unwrap()
        .replace("=\r\n", "");
    let (_, rest) = message
        .split_once("http://admin.example.org/invite#")
        .expect("the mail links to the admin invite page");
    rest.chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect()
}

async fn find(ctx: &AppContext, email: &str) -> Option<staff::Model> {
    staff::Model::find_by_email(&ctx.db, email).await.unwrap()
}

async fn actions(ctx: &AppContext) -> Vec<String> {
    audit_logs::Entity::find()
        .filter(audit_logs::Column::Action.ne("sign_in"))
        .all(&ctx.db)
        .await
        .unwrap()
        .into_iter()
        .map(|row| row.action)
        .collect()
}

async fn accept(server: &TestServer, token: &str, name: &str, password: &str) -> (Browser, Answer) {
    let mut browser = Browser::default();
    let body = json!({ "token": token, "name": name, "password": password });
    let answer = browser.post(server, ACCEPT, body).await;
    (browser, answer)
}

#[tokio::test]
#[serial]
async fn an_invite_needs_the_permission_a_code_and_a_new_address() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner_signed_in(&server, &ctx).await;

        owner
            .post(
                &server,
                INVITES,
                json!({ "email": NEW, "role": "support", "code": wrong_code() }),
            )
            .await
            .refused(400, "invalid_code");
        owner
            .post(&server, INVITES, json!({ "email": NEW, "role": "support" }))
            .await
            .refused(400, "invalid_request");
        for (email, role) in [
            ("not-an-address", "support"),
            (NEW, "root"),
            ("a:b@example.org", "support"),
        ] {
            owner
                .post(
                    &server,
                    INVITES,
                    json!({ "email": email, "role": role, "code": "000000" }),
                )
                .await
                .refused(400, "invalid_request");
        }
        assert!(find(&ctx, NEW).await.is_none());
        assert_eq!(ctx.mailer.as_ref().unwrap().deliveries().count, 0);

        invite(&mut owner, &server, " Newcomer@Example.org ")
            .await
            .ok();
        forget_used_codes(&ctx).await;
        invite(&mut owner, &server, NEW)
            .await
            .refused(409, "already_invited");

        let person = find(&ctx, NEW).await.unwrap();
        assert_eq!(person.status(), staff::Status::Invited);
        assert_eq!(person.role, "support");
        let token = mailed_token(&ctx);
        assert_eq!(token.len(), 43);
        assert_ne!(person.link_token_hash.as_deref(), Some(token.as_str()));
        let expires = person.link_expires_at.unwrap().to_utc();
        assert!(expires > Utc::now() + Duration::hours(23));
        assert!(expires <= Utc::now() + Duration::hours(24));

        seed(&ctx, "help@example.org", Role::Support).await;
        let mut support = password_step(&server, "help@example.org").await;
        support
            .post(
                &server,
                "/api/v1/admin/auth/verify",
                json!({ "code": code(0).await }),
            )
            .await
            .ok();
        forget_used_codes(&ctx).await;
        invite(&mut support, &server, "other@example.org")
            .await
            .refused(404, "not_found");
        assert!(find(&ctx, "other@example.org").await.is_none());
    })
    .await;
}

#[tokio::test]
#[serial]
async fn an_invited_person_sets_a_password_then_must_set_up_2fa() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner_signed_in(&server, &ctx).await;
        invite(&mut owner, &server, NEW).await.ok();
        let token = mailed_token(&ctx);

        let mut visitor = Browser::default();
        let body = visitor
            .post(&server, LOOK_UP, json!({ "token": token }))
            .await
            .ok();
        assert_eq!(body, json!({ "email": NEW }));

        for name in ["", " ", "a", "<b>Nia</b>"] {
            accept(&server, &token, name, NEW_PASSWORD)
                .await
                .1
                .refused(400, "invalid_name");
        }
        let long = "x1-".repeat(43);
        for weak in [
            "short-pw-1",
            "password1234",
            "newcomer@example.org",
            "arknoxarknox",
            &long,
        ] {
            accept(&server, &token, "Nia Newcomer", weak)
                .await
                .1
                .refused(400, "weak_password");
        }

        let (mut browser, answer) = accept(&server, &token, " Nia Newcomer ", NEW_PASSWORD).await;
        assert_eq!(answer.ok(), json!({ "step": "setup" }));
        browser
            .post(&server, "/api/v1/admin/auth/two-factor/finish", json!({}))
            .await
            .refused(404, "not_found");
        browser
            .post(&server, "/api/v1/admin/auth/extend", json!({}))
            .await
            .refused(404, "not_found");
        let person = find(&ctx, NEW).await.unwrap();
        assert_eq!(person.status(), staff::Status::Invited);
        assert_eq!(person.name, "Nia Newcomer");

        accept(&server, &token, "Somebody Else", NEW_PASSWORD)
            .await
            .1
            .refused(400, "invite_expired");
        visitor
            .post(&server, LOOK_UP, json!({ "token": token }))
            .await
            .refused(400, "invite_expired");

        let mut resumed = Browser::default();
        let body = resumed
            .post(
                &server,
                SIGN_IN,
                json!({ "email": NEW, "password": NEW_PASSWORD }),
            )
            .await
            .ok();
        assert_eq!(body, json!({ "step": "setup" }));

        let body = resumed
            .post(&server, "/api/v1/admin/auth/two-factor/secret", json!({}))
            .await
            .ok();
        let secret = Secret::try_from_base32(body["secret"].as_str().unwrap()).unwrap();
        settle_step().await;
        resumed
            .post(
                &server,
                "/api/v1/admin/auth/two-factor/confirm",
                json!({ "code": code_at(secret.as_bytes(), 0) }),
            )
            .await
            .ok();
        let body = resumed
            .post(&server, "/api/v1/admin/auth/two-factor/finish", json!({}))
            .await
            .ok();
        assert_eq!(body["staff"]["status"], "active");
        assert_eq!(
            browser.get(&server, SESSION).await.ok()["step"],
            "anonymous"
        );

        let written = actions(&ctx).await;
        for action in ["staff_invited", "invite_accepted", "two_factor_enrolled"] {
            assert_eq!(
                written.iter().filter(|row| *row == action).count(),
                1,
                "{action}"
            );
        }
    })
    .await;
}

#[tokio::test]
#[serial]
async fn expired_disabled_and_replaced_links_do_nothing() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let person = seed(&ctx, NEW, Role::Support).await;
        let first = person.issue_link(&ctx.db).await.unwrap();
        let second = person.issue_link(&ctx.db).await.unwrap();
        accept(&server, &first, "Nia", NEW_PASSWORD)
            .await
            .1
            .refused(400, "invite_expired");

        sql(
            &ctx,
            "UPDATE staff SET link_expires_at = now() - interval '1 second'",
        )
        .await;
        accept(&server, &second, "Nia", NEW_PASSWORD)
            .await
            .1
            .refused(400, "invite_expired");

        let third = person.issue_link(&ctx.db).await.unwrap();
        sql(&ctx, "UPDATE staff SET disabled_at = now()").await;
        let mut visitor = Browser::default();
        visitor
            .post(&server, LOOK_UP, json!({ "token": third }))
            .await
            .refused(400, "invite_expired");
        accept(&server, &third, "Nia", NEW_PASSWORD)
            .await
            .1
            .refused(400, "invite_expired");
        visitor
            .post(&server, LOOK_UP, json!({ "token": "" }))
            .await
            .refused(400, "invite_expired");
        assert_eq!(reload(&ctx, &person).await.name, "Test Person");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn the_server_task_creates_the_first_owner_and_resets_only_owners() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let token_of = |link: String| {
            let (address, token) = link.split_once('#').unwrap();
            assert_eq!(address, "http://admin.example.org/invite");
            token.to_owned()
        };
        let link = staff_owner::prepare(&ctx, " Boss@Example.org ", false).await.unwrap();
        let boss = find(&ctx, "boss@example.org").await.unwrap();
        assert_eq!((boss.role.as_str(), boss.status()), ("owner", staff::Status::Invited));
        let (_, answer) = accept(&server, &token_of(link), "Boss", NEW_PASSWORD).await;
        answer.ok();
        let row = &audit_logs::Entity::find().all(&ctx.db).await.unwrap()[0];
        assert_eq!((row.actor_name.as_deref(), row.reason.as_deref()), (Some(""), None));

        let owner = seed(&ctx, OWNER, Role::Owner).await;
        let support = seed(&ctx, "help@example.org", Role::Support).await;
        let mut signed_in = password_step(&server, OWNER).await;
        signed_in.post(&server, "/api/v1/admin/auth/verify", json!({ "code": code(0).await })).await.ok();
        sql(
            &ctx,
            &format!(
                "INSERT INTO staff_backup_codes (staff_id, code_hash, key_id) VALUES ({}, ''::bytea, 'test')",
                owner.id
            ),
        )
        .await;

        assert!(staff_owner::prepare(&ctx, OWNER, false).await.is_err());
        assert!(staff_owner::prepare(&ctx, &support.email, true).await.is_err());
        assert!(staff_owner::prepare(&ctx, "stranger@example.org", true).await.is_err());
        assert!(find(&ctx, "stranger@example.org").await.is_none());
        assert_eq!(reload(&ctx, &support).await.role, "support");
        assert!(reload(&ctx, &owner).await.two_factor());

        let link = staff_owner::prepare(&ctx, OWNER, true).await.unwrap();
        let owner = reload(&ctx, &owner).await;
        assert!(owner.password_hash.is_none());
        assert!(owner.totp_secret.is_none() && !owner.two_factor());
        assert_eq!(backup_codes_of(&ctx, &owner).await.len(), 0);
        assert!(sessions_of(&ctx, &owner).await.iter().all(|row| row.revoked_at.is_some()));
        assert_eq!(signed_in.get(&server, SESSION).await.ok()["step"], "anonymous");
        Browser::default()
            .post(&server, SIGN_IN, json!({ "email": OWNER, "password": PASSWORD }))
            .await
            .refused(401, "invalid_credentials");
        let (_, answer) = accept(&server, &token_of(link), "Owner", NEW_PASSWORD).await;
        assert_eq!(answer.ok()["step"], "setup");

        let vars = task::Vars::from_cli_args(vec![
            ("email".to_owned(), OWNER.to_owned()),
            ("force".to_owned(), "true".to_owned()),
        ]);
        run_task::<App>(&ctx, Some(&"staff_owner".to_owned()), &vars).await.unwrap();
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_mail_that_cannot_be_queued_is_reported_and_the_invite_kept() {
    environment();
    let test = fs::read_to_string("config/test.yaml").unwrap();
    let broken = test
        .replace("stub: true", "stub: false")
        .replace("port: 1025", "port: 1");
    let folder = env::temp_dir().join("arknox-broken-mail");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("test.yaml"), broken).unwrap();
    let config = Config::from_folder(&Environment::Test, &folder).unwrap();
    let boot = App::boot(StartMode::ServerOnly, &Environment::Test, config)
        .await
        .unwrap();
    let ctx = boot.app_context.clone();
    let server = TestServer::new(boot.router.unwrap()).unwrap();

    let mut owner = owner_signed_in(&server, &ctx).await;
    let answer = invite(&mut owner, &server, NEW).await;
    answer.refused(502, "email_failed");
    assert!(find(&ctx, NEW).await.is_some());
    let body: Value = answer.body;
    assert!(body.get("token").is_none());
}
