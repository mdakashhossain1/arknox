//! The optional birthday on the profile and the wish mailed once a year.

use arknox_api::{
    app::App,
    jobs::{self, Schedule},
    models::users,
};
use chrono::{Datelike, NaiveDate};
use loco_rs::{app::AppContext, testing::prelude::*};
use sea_orm::{ConnectionTrait, FromQueryResult, Statement};
use serde_json::{json, Value};
use serial_test::serial;

use super::{
    mailbox::mail_texts,
    prepare_data::{register, sign_in, verify_email},
};

#[derive(FromQueryResult)]
struct Day {
    day: NaiveDate,
}

async fn today(ctx: &AppContext) -> NaiveDate {
    Day::find_by_statement(Statement::from_string(
        ctx.db.get_database_backend(),
        "SELECT (now() AT TIME ZONE time_zone)::date AS day FROM billing_settings",
    ))
    .one(&ctx.db)
    .await
    .unwrap()
    .unwrap()
    .day
}

#[tokio::test]
#[serial]
async fn a_person_can_give_change_and_remove_their_birthday() {
    request::<App, _, _>(|mut request, ctx| async move {
        sign_in(&mut request, &ctx, "asha@example.org").await;
        let current: Value = request.get("/api/v1/auth/current").await.json();
        assert_eq!((current["birthday"].clone(), current["birthday_mail"].clone()), (Value::Null, json!(true)));

        let saved: Value = request
            .put("/api/v1/auth/current/birthday")
            .json(&json!({ "birthday": { "month": 2, "day": 29 }, "birthday_mail": true }))
            .await
            .json();
        assert_eq!(saved["birthday"], json!({ "month": 2, "day": 29, "year": null }));

        for broken in [
            json!({ "month": 4, "day": 31 }),
            json!({ "month": 2, "day": 29, "year": 2001 }),
            json!({ "month": 1, "day": 1, "year": 1800 }),
            json!({ "month": 12, "day": 31, "year": today(&ctx).await.year() + 1 }),
            json!({ "month": 0, "day": 1 }),
        ] {
            let response = request
                .put("/api/v1/auth/current/birthday")
                .json(&json!({ "birthday": broken }))
                .expect_failure()
                .await;
            response.assert_status_bad_request();
            assert_eq!(response.json::<Value>()["error"], "invalid_birthday", "{broken}");
        }

        let saved: Value = request
            .put("/api/v1/auth/current/birthday")
            .json(&json!({ "birthday": { "month": 8, "day": 15, "year": 1990 }, "birthday_mail": false }))
            .await
            .json();
        assert_eq!(saved["birthday"], json!({ "month": 8, "day": 15, "year": 1990 }));
        assert_eq!(saved["birthday_mail"], false);

        let cleared: Value = request
            .put("/api/v1/auth/current/birthday")
            .json(&json!({ "birthday": null, "birthday_mail": true }))
            .await
            .json();
        assert_eq!(cleared["birthday"], Value::Null);
    })
    .await;
}

async fn born_today(ctx: &AppContext, email: &str, verified: bool, wanted: bool, language: &str) {
    if verified {
        verify_email(ctx, email).await;
    }
    let today = today(ctx).await;
    ctx.db
        .execute_unprepared(&format!(
            "UPDATE users SET birth_month = {}, birth_day = {}, birthday_mail = {wanted}, language = '{language}' \
             WHERE email = '{email}'",
            today.month(),
            today.day()
        ))
        .await
        .unwrap();
}

#[tokio::test]
#[serial]
async fn the_daily_run_wishes_each_verified_person_once_a_year() {
    request::<App, _, _>(|request, ctx| async move {
        for email in [
            "hindi@example.org",
            "unverified@example.org",
            "quiet@example.org",
            "other@example.org",
        ] {
            register(&request, email).await;
        }
        born_today(&ctx, "hindi@example.org", true, true, "hi").await;
        born_today(&ctx, "unverified@example.org", false, true, "en").await;
        born_today(&ctx, "quiet@example.org", true, false, "en").await;
        verify_email(&ctx, "other@example.org").await;

        let before = super::mailbox::sent(&ctx);
        jobs::run_schedule(&ctx, Schedule::Daily).await.unwrap();
        let mails = mail_texts(&ctx, before);
        let wishes: Vec<&String> = mails
            .iter()
            .filter(|mail| mail.contains("जन्मदिन"))
            .collect();
        assert_eq!(wishes.len(), 1, "{mails:?}");
        assert!(wishes[0].contains("To: hindi@example.org"));
        assert!(!mails.iter().any(|mail| mail.contains("birthday")));

        // A second run the same day, or a repeat of the job, sends nothing more.
        let before = super::mailbox::sent(&ctx);
        jobs::run_schedule(&ctx, Schedule::Daily).await.unwrap();
        let pid = users::Model::find_by_email(&ctx.db, "hindi@example.org")
            .await
            .unwrap()
            .pid;
        let job = jobs::enqueue(
            &ctx.db,
            jobs::NewJob::birthday(pid, today(&ctx).await.year()),
        )
        .await
        .unwrap();
        jobs::dispatch(&ctx, job).await.unwrap();
        assert_eq!(super::mailbox::sent(&ctx), before);
    })
    .await;
}
