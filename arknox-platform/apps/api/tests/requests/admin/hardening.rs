use super::support::backup_codes_of;
use super::support::ring;
use serde_json::from_str;
use std::env;
use std::fs;
use std::{
    convert::Infallible,
    future::Future,
    time::{Duration, Instant},
};
use tokio::spawn;
use tokio::time::sleep;
use totp_rs::Secret;

use arknox_api::{
    app::App,
    models::{audit_logs, jobs, staff},
    staff_access::Role,
};
use axum::{
    body::{Body, Bytes},
    http::{header, Request},
    Router,
};
use futures_util::stream;
use loco_rs::{
    app::{AppContext, Hooks},
    boot::StartMode,
    config::Config,
    environment::Environment,
    testing::prelude::*,
    TestServer,
};
use sea_orm::{
    ColumnTrait, ConnectionTrait, DbBackend, EntityTrait, QueryFilter, Statement, TransactionTrait,
};
use serde_json::{json, Value};
use serial_test::serial;
use tokio::sync::oneshot;
use tower::ServiceExt;

use super::{
    audit::signed_in,
    support::{
        code, code_at, environment, next_ip, password_step, reload, seed, sessions_of, settle_step,
        sql, Browser, OWNER, PASSWORD, PROXY_HEADER, PROXY_SECRET,
    },
};

const HELP: &str = "help@example.org";
const INVITES: &str = "/api/v1/admin/staff/invites";
const STAFF: &str = "/api/v1/admin/staff";
const ACCOUNT: &str = "/api/v1/admin/account";
const SECRET: &str = "/api/v1/admin/auth/two-factor/secret";
const CONFIRM: &str = "/api/v1/admin/auth/two-factor/confirm";
const FINISH: &str = "/api/v1/admin/auth/two-factor/finish";
const SIGN_IN: &str = "/api/v1/admin/auth/sign-in";
const NEW: &str = "new@example.org";
const QUEUED: &[(&str, &str)] = &[("mode: ForegroundBlocking", "mode: BackgroundQueue")];

/// Sends the headers at once and holds the body back until `meanwhile` has run.
async fn parked<F: Future<Output = ()>>(
    router: Router,
    browser: &Browser,
    method: &str,
    path: &str,
    body: Value,
    meanwhile: F,
) -> u16 {
    let (release, released) = oneshot::channel::<()>();
    let bytes = Bytes::from(body.to_string());
    let body = Body::from_stream(stream::once(async move {
        released.await.ok();
        Ok::<_, Infallible>(bytes)
    }));
    let cookie = browser.cookie.as_ref().unwrap();
    let request = Request::builder()
        .method(method)
        .uri(path)
        .header(header::CONTENT_TYPE, "application/json")
        .header(
            header::COOKIE,
            format!("{}={}", cookie.name(), cookie.value()),
        )
        .header(PROXY_HEADER, PROXY_SECRET)
        .header("x-test-client-ip", next_ip())
        .body(body)
        .unwrap();
    let pending = spawn(router.oneshot(request));
    sleep(Duration::from_millis(300)).await;
    meanwhile.await;
    release.send(()).unwrap();
    pending.await.unwrap().unwrap().status().as_u16()
}

#[tokio::test]
#[serial]
async fn access_is_decided_after_the_body_has_arrived() {
    environment();
    let boot = boot_test::<App>().await.unwrap();
    let ctx = boot.app_context;
    let router = boot.router.unwrap();
    let server = TestServer::new(router.clone()).unwrap();
    seed(&ctx, OWNER, Role::Owner).await;
    let other = seed(&ctx, "second@example.org", Role::Owner).await;
    let browser = signed_in(&server, &ctx, "second@example.org").await;
    let disable = format!(
        "UPDATE staff SET disabled_at = now() WHERE id = {}",
        other.id
    );

    let status = parked(
        router.clone(),
        &browser,
        "GET",
        STAFF,
        json!({}),
        sql(&ctx, &disable),
    )
    .await;
    assert_eq!(status, 404);

    sql(&ctx, "UPDATE staff SET disabled_at = NULL").await;
    let body = json!({ "email": NEW, "role": "owner", "code": code(0).await });
    let status = parked(router, &browser, "POST", INVITES, body, sql(&ctx, &disable)).await;
    assert_eq!(status, 404);
    assert!(staff::Model::find_by_email(&ctx.db, NEW)
        .await
        .unwrap()
        .is_none());
}

/// Holds every staff row, lets `request` run into the lock, then commits `changes`.
async fn overtaken<T>(ctx: &AppContext, changes: &str, request: impl Future<Output = T>) -> T {
    let txn = ctx.db.begin().await.unwrap();
    txn.execute_unprepared("SELECT id FROM staff FOR UPDATE")
        .await
        .unwrap();
    txn.execute_unprepared(changes).await.unwrap();
    let commit = async {
        sleep(Duration::from_millis(700)).await;
        txn.commit().await.unwrap();
    };
    tokio::join!(request, commit).0
}

const REVOKE: &str = "UPDATE staff_sessions SET revoked_at = now() WHERE revoked_at IS NULL";

async fn fresh(ctx: &AppContext) -> staff::Model {
    sql(ctx, "DELETE FROM staff").await;
    seed(ctx, OWNER, Role::Owner).await
}

#[tokio::test]
#[serial]
async fn a_write_overtaken_by_a_lost_session_or_role_changes_nothing() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let demote = "UPDATE staff SET role = 'support'";
        for changes in [REVOKE, demote] {
            let owner = fresh(&ctx).await;
            let support = seed(&ctx, HELP, Role::Support).await;
            let mut browser = signed_in(&server, &ctx, OWNER).await;
            let body = json!({ "email": NEW, "role": "owner", "code": code(0).await });
            overtaken(&ctx, changes, browser.post(&server, INVITES, body))
                .await
                .refused(404, "not_found");
            assert!(staff::Model::find_by_email(&ctx.db, NEW)
                .await
                .unwrap()
                .is_none());

            sql(&ctx, "UPDATE staff SET totp_last_step = NULL").await;
            sql(
                &ctx,
                &format!("UPDATE staff SET role = 'owner' WHERE id = {}", owner.id),
            )
            .await;
            let mut browser = signed_in(&server, &ctx, OWNER).await;
            let path = format!("{STAFF}/{}/changes", support.pid);
            let body = json!({ "kind": "disable", "reason": "offboarding", "code": code(0).await });
            overtaken(&ctx, changes, browser.post(&server, &path, body))
                .await
                .refused(404, "not_found");
            assert!(reload(&ctx, &support).await.disabled_at.is_none());
        }

        let owner = fresh(&ctx).await;
        let mut browser = signed_in(&server, &ctx, OWNER).await;
        overtaken(
            &ctx,
            REVOKE,
            browser.patch(&server, ACCOUNT, json!({ "name": "Changed Name" })),
        )
        .await
        .refused(404, "not_found");
        assert_eq!(reload(&ctx, &owner).await.name, "Test Person");

        let mut browser = signed_in(&server, &ctx, OWNER).await;
        let body = json!({ "code": code(0).await });
        overtaken(
            &ctx,
            REVOKE,
            browser.post(&server, "/api/v1/admin/account/check-code", body),
        )
        .await
        .refused(404, "not_found");
        assert!(sessions_of(&ctx, &owner)
            .await
            .iter()
            .all(|row| row.reauth_until.is_none()));

        sql(&ctx, "UPDATE staff SET totp_last_step = NULL").await;
        let mut browser = signed_in(&server, &ctx, OWNER).await;
        let body = json!({ "code": code(0).await });
        overtaken(
            &ctx,
            REVOKE,
            browser.post(&server, "/api/v1/admin/account/backup-codes", body),
        )
        .await
        .refused(404, "not_found");
        assert_eq!(backup_codes_of(&ctx, &owner).await.len(), 0);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn setting_up_an_authenticator_stops_when_the_session_is_lost_midway() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let owner = fresh(&ctx).await;
        sql(
            &ctx,
            "UPDATE staff SET totp_secret = NULL, totp_confirmed_at = NULL, activated_at = NULL",
        )
        .await;
        let mut browser = password_step(&server, OWNER).await;
        overtaken(&ctx, REVOKE, browser.post(&server, SECRET, json!({})))
            .await
            .refused(404, "not_found");
        assert!(reload(&ctx, &owner).await.totp_pending_secret.is_none());

        let mut browser = password_step(&server, OWNER).await;
        let body = browser.post(&server, SECRET, json!({})).await.ok();
        let secret = Secret::try_from_base32(body["secret"].as_str().unwrap())
            .unwrap()
            .as_bytes()
            .to_vec();
        settle_step().await;
        let body = json!({ "code": code_at(&secret, 0) });
        overtaken(&ctx, REVOKE, browser.post(&server, CONFIRM, body))
            .await
            .refused(404, "not_found");
        assert!(!reload(&ctx, &owner).await.two_factor());

        sql(&ctx, "UPDATE staff SET totp_confirmed_at = now()").await;
        let mut browser = password_step(&server, OWNER).await;
        sql(
            &ctx,
            "UPDATE staff_sessions SET step = 'setup' WHERE revoked_at IS NULL",
        )
        .await;
        overtaken(
            &ctx,
            "UPDATE staff SET disabled_at = now()",
            browser.post(&server, FINISH, json!({})),
        )
        .await
        .refused(404, "not_found");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_code_read_before_a_reset_or_disable_is_not_accepted_after_it() {
    environment();
    let boot = boot_test::<App>().await.unwrap();
    let ctx = boot.app_context;
    let keys = ring();
    for change in [
        "UPDATE staff SET totp_secret = NULL",
        "UPDATE staff SET disabled_at = now()",
    ] {
        let stale = fresh(&ctx).await;
        sql(&ctx, change).await;
        assert!(!stale
            .accept_code(&ctx.db, &keys, &code(0).await)
            .await
            .unwrap());
    }
    let stale = fresh(&ctx).await;
    sql(&ctx, "UPDATE staff SET disabled_at = now()").await;
    assert!(stale.claim_code_attempt(&ctx.db).await.unwrap().is_none());
    assert!(stale
        .claim_password_attempt(&ctx.db)
        .await
        .unwrap()
        .is_none());
}

#[tokio::test]
#[serial]
async fn a_new_authenticator_is_not_blocked_by_codes_used_with_the_old_one() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        fresh(&ctx).await;
        let mut browser = signed_in(&server, &ctx, OWNER).await;
        let body = json!({ "code": code(0).await });
        browser
            .post(&server, "/api/v1/admin/account/check-code", body)
            .await
            .ok();
        let body = browser.post(&server, SECRET, json!({})).await.ok();
        let secret = Secret::try_from_base32(body["secret"].as_str().unwrap())
            .unwrap()
            .as_bytes()
            .to_vec();
        browser
            .post(&server, CONFIRM, json!({ "code": code_at(&secret, 0) }))
            .await
            .ok();
    })
    .await;
}

async fn queue_rows(ctx: &AppContext) -> Vec<String> {
    ctx.db
        .query_all_raw(Statement::from_string(
            DbBackend::Postgres,
            "SELECT task_data::text FROM pg_loco_queue",
        ))
        .await
        .unwrap()
        .iter()
        .map(|row| row.try_get_by_index::<String>(0).unwrap())
        .collect()
}

async fn booted(folder: &str, replace: &[(&str, &str)]) -> (AppContext, TestServer) {
    booted_as(StartMode::ServerOnly, folder, replace).await
}

async fn booted_as(
    mode: StartMode,
    folder: &str,
    replace: &[(&str, &str)],
) -> (AppContext, TestServer) {
    let mut yaml = fs::read_to_string("config/test.yaml").unwrap();
    for (from, to) in replace {
        yaml = yaml.replace(from, to);
    }
    let folder = env::temp_dir().join(folder);
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("test.yaml"), yaml).unwrap();
    let config = Config::from_folder(&Environment::Test, &folder).unwrap();
    let boot = App::boot(mode, &Environment::Test, config).await.unwrap();
    let server = TestServer::new(boot.router.unwrap()).unwrap();
    (boot.app_context, server)
}

#[tokio::test]
#[serial]
async fn the_queued_mail_job_holds_no_link_token() {
    environment();
    let (ctx, server) = booted("arknox-queued-mail", QUEUED).await;
    sql(&ctx, "DELETE FROM pg_loco_queue").await;
    sql(&ctx, "DELETE FROM jobs").await;
    fresh(&ctx).await;
    let mut browser = signed_in(&server, &ctx, OWNER).await;
    let body = json!({ "email": NEW, "role": "support", "code": code(0).await });
    browser.post(&server, INVITES, body).await.ok();

    let person = staff::Model::find_by_email(&ctx.db, NEW)
        .await
        .unwrap()
        .unwrap();
    let rows = queue_rows(&ctx).await;
    sql(&ctx, "DELETE FROM pg_loco_queue").await;
    assert_eq!(rows.len(), 1);
    let data: Value = from_str(&rows[0]).unwrap();
    let job = jobs::Entity::find()
        .filter(jobs::Column::Kind.eq("mail.staff_link"))
        .one(&ctx.db)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        data,
        json!({ "job": job.pid }),
        "the queue carries the job pid only"
    );
    assert_eq!(job.args, json!({ "staff": person.pid }));
    assert!(person.link_token_hash.is_none());
}

#[tokio::test]
#[serial]
async fn a_queue_worker_writes_and_sends_the_queued_staff_mail() {
    environment();
    let (ctx, server) = booted_as(StartMode::ServerAndWorker, "arknox-worked-mail", QUEUED).await;
    sql(&ctx, "DELETE FROM pg_loco_queue").await;
    fresh(&ctx).await;
    let mut browser = signed_in(&server, &ctx, OWNER).await;
    let body = json!({ "email": NEW, "role": "support", "code": code(0).await });
    browser.post(&server, INVITES, body).await.ok();

    let queue = ctx.queue_provider.clone().unwrap();
    let running = spawn({
        let queue = queue.clone();
        async move { queue.run(vec![]).await }
    });
    let mailer = ctx.mailer.clone().unwrap();
    for _ in 0..100 {
        if mailer.deliveries().count > 0 {
            break;
        }
        sleep(Duration::from_millis(100)).await;
    }
    queue.shutdown().unwrap();
    running.abort();
    sql(&ctx, "DELETE FROM pg_loco_queue").await;
    assert_eq!(mailer.deliveries().count, 1);
}

#[tokio::test]
#[serial]
async fn sending_a_staff_link_leaves_other_queue_jobs_alone() {
    environment();
    let (ctx, server) = booted("arknox-kept-jobs", QUEUED).await;
    sql(&ctx, "DELETE FROM pg_loco_queue").await;
    sql(
        &ctx,
        "INSERT INTO pg_loco_queue (id, name, task_data, status, run_at, created_at, updated_at) \
         VALUES ('old-failure', 'OtherWorker', '{}', 'failed', now(), \
         now() - interval '3 days', now() - interval '3 days')",
    )
    .await;
    fresh(&ctx).await;
    let mut browser = signed_in(&server, &ctx, OWNER).await;
    let body = json!({ "email": NEW, "role": "support", "code": code(0).await });
    browser.post(&server, INVITES, body).await.ok();
    let rows = queue_rows(&ctx).await;
    sql(&ctx, "DELETE FROM pg_loco_queue").await;
    assert_eq!(rows.len(), 2);
}

#[tokio::test]
#[serial]
async fn sign_in_takes_a_minimum_time_and_a_locked_account_adds_no_audit_rows() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        fresh(&ctx).await;
        let failures = || async {
            audit_logs::Entity::find()
                .filter(audit_logs::Column::Action.eq("sign_in_failed"))
                .all(&ctx.db)
                .await
                .unwrap()
                .len()
        };
        for email in [OWNER, "nobody@example.org"] {
            let started = Instant::now();
            Browser::default()
                .post(
                    &server,
                    SIGN_IN,
                    json!({ "email": email, "password": "not-the-password" }),
                )
                .await
                .refused(401, "invalid_credentials");
            assert!(started.elapsed() >= Duration::from_millis(500), "{email}");
        }
        for _ in 0..4 {
            Browser::default()
                .post(
                    &server,
                    SIGN_IN,
                    json!({ "email": OWNER, "password": "not-the-password" }),
                )
                .await
                .refused(401, "invalid_credentials");
        }
        assert_eq!(failures().await, 5);
        let started = Instant::now();
        for password in [PASSWORD, "not-the-password", &"x".repeat(200)] {
            Browser::default()
                .post(
                    &server,
                    SIGN_IN,
                    json!({ "email": OWNER, "password": password }),
                )
                .await
                .refused(401, "invalid_credentials");
        }
        assert!(started.elapsed() >= Duration::from_millis(1500));
        assert_eq!(failures().await, 5);
    })
    .await;
}
