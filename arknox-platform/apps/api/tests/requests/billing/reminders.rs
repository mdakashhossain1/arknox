//! Payment reminders by hand and by the daily job, and resending project mail
//! (`projects-billing.md`, "Payment reminders").

use arknox_api::{app::App, billing::reminders, staff_access::Role};
use loco_rs::{app::AppContext, testing::prelude::*};
use sea_orm::ConnectionTrait;
use serde_json::json;
use serial_test::serial;

use super::support::{
    admin, audits, cash, count, credit, customer, day, detail, instalment, line, ok, org, owner,
    project, record, staff,
};
use crate::requests::{
    admin::support::environment,
    mailbox::{mail_texts, sent},
};

const CLIENT: &str = "client@example.org";

async fn verify(ctx: &AppContext, email: &str) {
    ctx.db
        .execute_unprepared(&format!(
            "UPDATE users SET email_verified_at = now() WHERE email = '{email}'"
        ))
        .await
        .unwrap();
}

fn remind_path(project: &str, instalment: &str) -> String {
    admin(&format!(
        "projects/{project}/instalments/{instalment}/remind"
    ))
}

#[tokio::test]
#[serial]
async fn a_reminder_lists_every_bill_due_soon_once_in_twelve_hours() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (mut client, organization) = customer(&server, CLIENT).await;
        verify(&ctx, CLIENT).await;
        let site = project(&server, &mut owner, &organization, "Site", "INR", 9_000_000).await;
        let app = project(&server, &mut owner, &organization, "App", "INR", 1_000_000).await;
        let late = day(&ctx, -2).await;
        let soon = day(&ctx, 2).await;
        let far = day(&ctx, 20).await;
        let design = instalment(&server, &mut owner, &site, "Design", 1_000_000, Some(&late)).await;
        instalment(&server, &mut owner, &site, "Build", 2_000_000, Some(&soon)).await;
        let launch = instalment(&server, &mut owner, &site, "Launch", 3_000_000, Some(&far)).await;
        instalment(&server, &mut owner, &app, "Pages", 500_000, Some(&late)).await;

        let before = sent(&ctx);
        ok(owner
            .post(&server, &remind_path(&site, &launch), json!({}))
            .await);
        let mails = mail_texts(&ctx, before);
        assert_eq!(mails.len(), 1, "{mails:?}");
        let mail = &mails[0];
        // Overdue and due within three days, across projects, with tax; the bill it was
        // sent for is listed too, though it is due later.
        assert!(mail.contains("Design"), "{mail}");
        assert!(mail.contains("₹11,800.00"), "{mail}");
        assert!(mail.contains("overdue since"), "{mail}");
        assert!(mail.contains("Build"), "{mail}");
        assert!(mail.contains("Pages"), "{mail}");
        assert!(mail.contains("Launch"), "{mail}");
        assert!(mail.contains("4 bills to pay"), "{mail}");

        // One reminder by hand in twelve hours.
        owner
            .post(&server, &remind_path(&site, &design), json!({}))
            .await
            .refused(429, "too_many_attempts");
        assert_eq!(audits(&ctx, "reminder_sent").await, 1);

        let notices = ok(client
            .get(&server, &org(&organization, "notifications"))
            .await);
        let due = line(&notices, "kind", "paymentDue");
        assert_eq!(due["dueOn"], json!(far));
        assert_eq!(due["amount"], json!(3_540_000));
        let shown = detail(&server, &mut owner, &site).await;
        let message = line(&shown["messages"], "kind", "payment_due");
        assert_eq!(message["channel"], json!("email"));
        assert_eq!(message["status"], json!("delivered"));
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_reminder_needs_an_open_bill_and_someone_to_mail() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (_, organization) = customer(&server, CLIENT).await;
        let site = project(&server, &mut owner, &organization, "Site", "INR", 2_000_000).await;
        let late = day(&ctx, -1).await;
        let design = instalment(&server, &mut owner, &site, "Design", 1_000_000, Some(&late)).await;
        let paid = instalment(&server, &mut owner, &site, "Build", 1_000_000, None).await;
        ok(record(
            &server,
            &mut owner,
            &site,
            cash(&ctx, &paid, 1_000_000).await,
        )
        .await);

        // The client's address is not checked yet.
        owner
            .post(&server, &remind_path(&site, &design), json!({}))
            .await
            .refused(409, "no_recipient");
        verify(&ctx, CLIENT).await;
        owner
            .post(&server, &remind_path(&site, &paid), json!({}))
            .await
            .refused(409, "already_paid");
        let mut support = staff(&server, &ctx, "support@example.org", Role::Support).await;
        support
            .post(&server, &remind_path(&site, &design), json!({}))
            .await
            .refused(404, "not_found");
        let mut finance = staff(&server, &ctx, "finance@example.org", Role::Finance).await;
        ok(finance
            .post(&server, &remind_path(&site, &design), json!({}))
            .await);
        assert_eq!(count(&ctx, "payment_reminders").await, 1);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_project_mail_can_be_resent_once_in_ten_minutes() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (_, organization) = customer(&server, CLIENT).await;
        verify(&ctx, CLIENT).await;
        let site = project(&server, &mut owner, &organization, "Site", "INR", 1_000_000).await;
        let design = instalment(&server, &mut owner, &site, "Design", 1_000_000, None).await;
        ok(record(
            &server,
            &mut owner,
            &site,
            cash(&ctx, &design, 1_000_000).await,
        )
        .await);
        let shown = detail(&server, &mut owner, &site).await;
        let received = line(&shown["messages"], "kind", "payment_received");
        assert_eq!(received["status"], json!("delivered"));
        let pid = received["pid"].as_str().unwrap().to_owned();
        let path = admin(&format!("projects/{site}/messages/{pid}/resend"));

        let before = sent(&ctx);
        ok(owner.post(&server, &path, json!({})).await);
        let mails = mail_texts(&ctx, before);
        assert_eq!(mails.len(), 1);
        assert!(
            mails[0].contains("Payment received for Site"),
            "{}",
            mails[0]
        );
        owner
            .post(&server, &path, json!({}))
            .await
            .refused(429, "too_many_attempts");
        assert_eq!(audits(&ctx, "message_resent").await, 1);
        // A message of another project is not found here.
        let other = project(&server, &mut owner, &organization, "App", "INR", 1_000_000).await;
        owner
            .post(
                &server,
                &admin(&format!("projects/{other}/messages/{pid}/resend")),
                json!({}),
            )
            .await
            .refused(404, "not_found");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn reminder_settings_are_kept_and_checked() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut finance = staff(&server, &ctx, "finance@example.org", Role::Finance).await;
        let path = admin("billing/reminders");
        let settings = ok(finance.get(&server, &path).await);
        assert_eq!(
            settings,
            json!({ "on": false, "everyDays": 3, "daysBefore": 3 })
        );
        finance
            .put(
                &server,
                &path,
                json!({ "on": true, "everyDays": 0, "daysBefore": 3 }),
            )
            .await
            .refused(400, "invalid_request");
        finance
            .put(
                &server,
                &path,
                json!({ "on": true, "everyDays": 2, "daysBefore": 31 }),
            )
            .await
            .refused(400, "invalid_request");
        ok(finance
            .put(
                &server,
                &path,
                json!({ "on": true, "everyDays": 2, "daysBefore": 5 }),
            )
            .await);
        let settings = ok(finance.get(&server, &path).await);
        assert_eq!(
            settings,
            json!({ "on": true, "everyDays": 2, "daysBefore": 5 })
        );
        assert_eq!(audits(&ctx, "settings_updated").await, 1);
        let mut support = staff(&server, &ctx, "support@example.org", Role::Support).await;
        support.get(&server, &path).await.refused(404, "not_found");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn the_daily_run_reminds_each_client_once_in_the_interval() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (_, organization) = customer(&server, CLIENT).await;
        verify(&ctx, CLIENT).await;
        let (_, covered) = customer(&server, "covered@example.org").await;
        verify(&ctx, "covered@example.org").await;
        let site = project(&server, &mut owner, &organization, "Site", "INR", 2_000_000).await;
        instalment(
            &server,
            &mut owner,
            &site,
            "Design",
            1_000_000,
            Some(&day(&ctx, -1).await),
        )
        .await;
        // This client's balance will pay its bill on the due day, so no reminder.
        let app = project(&server, &mut owner, &covered, "App", "INR", 1_000_000).await;
        instalment(
            &server,
            &mut owner,
            &app,
            "Pages",
            1_000_000,
            Some(&day(&ctx, 2).await),
        )
        .await;
        credit(&server, &ctx, &mut owner, &covered, 1_180_000).await;

        // Off: nothing.
        let before = sent(&ctx);
        reminders::automatic(&ctx).await.unwrap();
        assert_eq!(sent(&ctx), before);

        ok(owner
            .put(
                &server,
                &admin("billing/reminders"),
                json!({ "on": true, "everyDays": 3, "daysBefore": 3 }),
            )
            .await);
        reminders::automatic(&ctx).await.unwrap();
        let mails = mail_texts(&ctx, before);
        assert_eq!(mails.len(), 1, "{mails:?}");
        assert!(mails[0].contains(&format!("To: {CLIENT}")), "{}", mails[0]);
        assert!(mails[0].contains("Design"), "{}", mails[0]);

        // Again the same day: nothing more.
        reminders::automatic(&ctx).await.unwrap();
        assert_eq!(sent(&ctx), before + 1);
        assert_eq!(count(&ctx, "payment_reminders").await, 1);
        assert_eq!(audits(&ctx, "reminder_sent").await, 1);
    })
    .await;
}
