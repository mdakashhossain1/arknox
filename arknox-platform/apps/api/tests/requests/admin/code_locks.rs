use arknox_api::{
    app::App,
    jobs::{self, Outcome},
    models::{jobs as job_rows, staff},
    staff_access::Role,
};
use chrono::Utc;
use loco_rs::{app::AppContext, testing::prelude::*, TestServer};
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};
use serde_json::json;
use serial_test::serial;

use super::{
    audit::signed_in,
    support::{
        code, environment, password_step, reload, seed, sql, wrong_code, Browser, OWNER, PASSWORD,
    },
};

const VERIFY: &str = "/api/v1/admin/auth/verify";

fn mails(ctx: &AppContext) -> usize {
    ctx.mailer.as_ref().unwrap().deliveries().count
}

/// Minutes the code step stays locked, rounded to the nearest one.
async fn locked_minutes(ctx: &AppContext, person: &staff::Model) -> i64 {
    let until = reload(ctx, person).await.code_locked_until.unwrap();
    ((until.to_utc() - Utc::now()).num_seconds() + 30) / 60
}

async fn end_lock(ctx: &AppContext) {
    sql(
        ctx,
        "UPDATE staff SET code_locked_until = now() - interval '1 second'",
    )
    .await;
}

/// Five wrong guesses, one of them a backup code, then one more that finds the door shut.
async fn guess_until_locked(server: &TestServer, browser: &mut Browser) {
    for guess in [&wrong_code(), "AAAA-AAAA", &wrong_code(), &wrong_code()] {
        browser
            .post(server, VERIFY, json!({ "code": guess }))
            .await
            .refused(400, "invalid_code");
    }
    browser
        .post(server, VERIFY, json!({ "code": wrong_code() }))
        .await
        .refused(400, "invalid_code");
    browser
        .post(server, VERIFY, json!({ "code": code(0).await }))
        .await
        .refused(429, "too_many_attempts");
}

#[tokio::test]
#[serial]
async fn each_further_code_lock_lasts_longer_until_a_code_succeeds() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let owner = seed(&ctx, OWNER, Role::Owner).await;
        for (round, minutes) in [15, 60, 24 * 60, 24 * 60].into_iter().enumerate() {
            let mut browser = password_step(&server, OWNER).await;
            guess_until_locked(&server, &mut browser).await;
            assert_eq!(locked_minutes(&ctx, &owner).await, minutes, "lock {round}");
            assert_eq!(mails(&ctx), round + 1);
            end_lock(&ctx).await;
        }

        let mut browser = password_step(&server, OWNER).await;
        browser
            .post(&server, VERIFY, json!({ "code": code(0).await }))
            .await
            .ok();
        let mut browser = password_step(&server, OWNER).await;
        guess_until_locked(&server, &mut browser).await;
        assert_eq!(locked_minutes(&ctx, &owner).await, 15);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_lock_from_a_sensitive_action_mails_the_staff_member_once() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let owner = seed(&ctx, OWNER, Role::Owner).await;
        let mut browser = signed_in(&server, &ctx, OWNER).await;
        for _ in 0..5 {
            browser
                .post(
                    &server,
                    "/api/v1/admin/account/check-code",
                    json!({ "code": wrong_code() }),
                )
                .await
                .refused(400, "invalid_code");
        }
        browser
            .post(
                &server,
                "/api/v1/admin/account/backup-codes",
                json!({ "code": wrong_code() }),
            )
            .await
            .refused(429, "too_many_attempts");

        assert_eq!(locked_minutes(&ctx, &owner).await, 15);
        assert_eq!(mails(&ctx), 1);
        let message = ctx
            .mailer
            .as_ref()
            .unwrap()
            .deliveries()
            .messages
            .pop()
            .unwrap()
            .replace("=\r\n", "");
        assert!(message.contains(OWNER), "{message}");
        assert!(message.contains("locked until"), "{message}");
        assert!(!message.contains(PASSWORD) && !message.contains("/invite#"));

        // The job names the person only, and a lock that has ended sends nothing more.
        let job = job_rows::Entity::find()
            .filter(job_rows::Column::Kind.eq("mail.staff_code_locked"))
            .one(&ctx.db)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(job.args, json!({ "staff": owner.pid }));
        assert_eq!(job.status, "done");
        end_lock(&ctx).await;
        sql(&ctx, "UPDATE jobs SET status = 'queued'").await;
        assert_eq!(jobs::run(&ctx, job.pid).await.unwrap(), Outcome::Done);
        assert_eq!(mails(&ctx), 1);
    })
    .await;
}
