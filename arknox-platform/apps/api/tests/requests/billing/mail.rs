//! Project mail to a client's owners and admins: what is sent, to whom and in which language.

use arknox_api::{
    app::App,
    billing::notices,
    jobs::{self, Outcome},
    pdf::labels::Language,
};
use chrono::NaiveDate;
use loco_rs::{app::AppContext, testing::prelude::*, TestServer};
use sea_orm::{ConnectionTrait, Statement};
use serde_json::json;
use serial_test::serial;
use uuid::Uuid;

use super::support::{
    admin, cash, customer, day, detail, fresh_code, instalment, line, number, ok, org, owner,
    project, record, sign_up,
};
use crate::requests::{
    admin::support::environment,
    mailbox::{mail_texts, sent},
};

const CLIENT: &str = "client@example.org";

async fn sql(ctx: &AppContext, statement: &str) {
    ctx.db
        .execute_unprepared(statement)
        .await
        .unwrap_or_else(|error| panic!("{statement}: {error}"));
}

async fn verify(ctx: &AppContext, email: &str) {
    sql(
        ctx,
        &format!("UPDATE users SET email_verified_at = now() WHERE email = '{email}'"),
    )
    .await;
}

/// Signs up `email` and adds them to the organization with `role`.
async fn join(server: &TestServer, ctx: &AppContext, organization: &str, email: &str, role: &str) {
    sign_up(server, email).await;
    sql(
        ctx,
        &format!(
            "INSERT INTO memberships (created_at, updated_at, role, organization_id, user_id) \
             SELECT now(), now(), '{role}', o.id, u.id FROM organizations o, users u \
             WHERE o.pid = '{organization}' AND u.email = '{email}'"
        ),
    )
    .await;
}

/// The address each mail went to.
fn recipients(texts: &[String]) -> Vec<String> {
    let mut to: Vec<String> = texts
        .iter()
        .map(|text| {
            text.lines()
                .find_map(|line| line.strip_prefix("To: "))
                .unwrap_or_default()
                .trim()
                .to_owned()
        })
        .collect();
    to.sort();
    to
}

async fn today(ctx: &AppContext) -> NaiveDate {
    NaiveDate::parse_from_str(&day(ctx, 0).await, "%Y-%m-%d").unwrap()
}

async fn notice_jobs(ctx: &AppContext, status: &str) -> i64 {
    number(
        ctx,
        &format!(
            "SELECT count(*) FROM jobs WHERE kind = 'mail.project_notice' AND status = '{status}'"
        ),
    )
    .await
}

#[tokio::test]
#[serial]
async fn a_staff_payment_is_mailed_to_each_owner_and_admin_only() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut staff = owner(&server, &ctx).await;
        let (_, client) = customer(&server, CLIENT).await;
        verify(&ctx, CLIENT).await;
        join(&server, &ctx, &client, "admin@example.org", "admin").await;
        verify(&ctx, "admin@example.org").await;
        join(&server, &ctx, &client, "member@example.org", "member").await;
        verify(&ctx, "member@example.org").await;
        // An admin whose address is not checked gets nothing yet.
        join(&server, &ctx, &client, "unchecked@example.org", "admin").await;

        let before = sent(&ctx);
        let pid = project(&server, &mut staff, &client, "Site", "INR", 5_000_000).await;
        let created = mail_texts(&ctx, before);
        assert_eq!(
            recipients(&created),
            ["admin@example.org", CLIENT],
            "{created:?}"
        );

        let due = instalment(&server, &mut staff, &pid, "Design", 2_000_000, None).await;
        let before = sent(&ctx);
        ok(record(&server, &mut staff, &pid, cash(&ctx, &due, 2_000_000).await).await);
        let paid = mail_texts(&ctx, before);
        assert_eq!(recipients(&paid), ["admin@example.org", CLIENT]);
        let date = Language::En.mail_date(today(&ctx).await);
        for text in &paid {
            assert!(text.contains("Payment received for Site"), "{text}");
            assert!(
                text.contains(&format!("On {date} we received ₹23,600.00 for Site.")),
                "{text}"
            );
            assert!(text.contains("Paid by: Cash"), "{text}");
            assert!(
                text.contains(&format!("/o/{client}/projects/{pid}")),
                "{text}"
            );
        }
        assert_eq!(notice_jobs(&ctx, "done").await, 4);
        assert_eq!(notice_jobs(&ctx, "queued").await, 0);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn mail_is_written_in_each_person_s_language() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut staff = owner(&server, &ctx).await;
        let (_, client) = customer(&server, CLIENT).await;
        verify(&ctx, CLIENT).await;
        join(&server, &ctx, &client, "admin@example.org", "admin").await;
        verify(&ctx, "admin@example.org").await;
        sql(
            &ctx,
            &format!("UPDATE users SET language = 'hi' WHERE email = '{CLIENT}'"),
        )
        .await;
        sql(
            &ctx,
            "UPDATE users SET language = 'ar' WHERE email = 'admin@example.org'",
        )
        .await;
        let pid = project(&server, &mut staff, &client, "Site", "INR", 5_000_000).await;
        let due = instalment(&server, &mut staff, &pid, "Design", 2_000_000, None).await;

        let before = sent(&ctx);
        ok(record(&server, &mut staff, &pid, cash(&ctx, &due, 2_000_000).await).await);
        let texts = mail_texts(&ctx, before);
        let to = |email: &str| {
            texts
                .iter()
                .find(|text| text.contains(&format!("To: {email}")))
                .unwrap_or_else(|| panic!("no mail to {email}"))
        };
        let on = today(&ctx).await;
        let hindi = to(CLIENT);
        assert!(hindi.contains("Site का भुगतान मिल गया"), "{hindi}");
        assert!(
            hindi.contains(&format!(
                "{} को Site के लिए हमें ₹23,600.00 मिल गए हैं।",
                Language::Hi.mail_date(on)
            )),
            "{hindi}"
        );
        assert!(hindi.contains("भुगतान का तरीका: नकद"), "{hindi}");
        let arabic = to("admin@example.org");
        assert!(
            arabic.contains("استلمنا دفعة مقابل \u{2068}Site\u{2069}"),
            "{arabic}"
        );
        assert!(arabic.contains(&Language::Ar.mail_date(on)), "{arabic}");
        assert!(arabic.contains("dir=\"rtl\""), "{arabic}");
        assert!(arabic.contains("طريقة الدفع: نقدًا"), "{arabic}");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_notice_job_run_again_sends_nothing_more() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut staff = owner(&server, &ctx).await;
        let (_, client) = customer(&server, CLIENT).await;
        verify(&ctx, CLIENT).await;
        project(&server, &mut staff, &client, "Site", "INR", 5_000_000).await;
        let job: Uuid = ctx
            .db
            .query_one_raw(Statement::from_string(
                ctx.db.get_database_backend(),
                "SELECT pid FROM jobs WHERE kind = 'mail.project_notice'",
            ))
            .await
            .unwrap()
            .unwrap()
            .try_get_by_index(0)
            .unwrap();
        let before = sent(&ctx);
        assert_eq!(jobs::run(&ctx, job).await.unwrap(), Outcome::Skipped);
        jobs::dispatch_all_soon(&ctx, vec![job]).await;
        assert_eq!(sent(&ctx), before);

        // The same notice and person make no second job.
        let (notice, user): (Uuid, Uuid) = {
            let row = ctx
                .db
                .query_one_raw(Statement::from_string(
                    ctx.db.get_database_backend(),
                    "SELECT (args->>'notice')::uuid, (args->>'user')::uuid FROM jobs \
                     WHERE kind = 'mail.project_notice'",
                ))
                .await
                .unwrap()
                .unwrap();
            (
                row.try_get_by_index(0).unwrap(),
                row.try_get_by_index(1).unwrap(),
            )
        };
        let again = jobs::enqueue(&ctx.db, jobs::NewJob::project_notice(notice, user))
            .await
            .unwrap();
        assert_eq!(again, job);

        // Someone who is no longer an admin is not written to.
        sql(&ctx, "UPDATE memberships SET role = 'member'").await;
        notices::deliver(&ctx, notice, user).await.unwrap();
        assert_eq!(sent(&ctx), before);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_billing_sender_switched_off_sends_nothing_and_ends_the_job() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut staff = owner(&server, &ctx).await;
        let (_, client) = customer(&server, CLIENT).await;
        verify(&ctx, CLIENT).await;
        sql(
            &ctx,
            "INSERT INTO mail_connections (pid, name, host, port, encryption, username, \
               password_secret, password_updated_at) \
             VALUES (gen_random_uuid(), 'Main', 'localhost', 1025, 'none', 'user', '\\x00', now()); \
             INSERT INTO mail_senders (pid, from_name, from_address, connection_id, is_default) \
             SELECT gen_random_uuid(), 'Arknox', 'no-reply@example.org', id, true FROM mail_connections; \
             INSERT INTO mail_senders (pid, from_name, from_address, connection_id, enabled) \
             SELECT gen_random_uuid(), 'Billing', 'billing@example.org', id, false FROM mail_connections; \
             INSERT INTO mail_purposes (purpose, sender_id) \
             SELECT 'billing', id FROM mail_senders WHERE NOT enabled;",
        )
        .await;

        let before = sent(&ctx);
        project(&server, &mut staff, &client, "Site", "INR", 5_000_000).await;
        assert_eq!(sent(&ctx), before);
        assert_eq!(notice_jobs(&ctx, "done").await, 1);
        assert_eq!(
            number(
                &ctx,
                "SELECT count(*) FROM jobs WHERE kind = 'mail.project_notice' \
                 AND last_error IS NOT NULL"
            )
            .await,
            0
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_new_project_mail_lists_its_schedule() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut staff = owner(&server, &ctx).await;
        let (mut browser, client) = customer(&server, CLIENT).await;
        verify(&ctx, CLIENT).await;
        let soon = day(&ctx, 5).await;
        let body = json!({
            "client": { "pid": client },
            "name": "Shop & Site",
            "currency": "INR",
            "amount": 5_000_000,
            "instalments": [
                { "title": "Advance", "amount": 2_000_000, "due": soon },
                { "title": "Design <b>", "amount": 1_000_000 },
            ],
        });
        let before = sent(&ctx);
        let created = ok(staff
            .post_once(&server, &admin("projects"), Uuid::new_v4(), body)
            .await);
        let pid = created["pid"].as_str().unwrap();
        let texts = mail_texts(&ctx, before);
        assert_eq!(texts.len(), 1);
        let text = &texts[0];
        let due = Language::En.mail_date(NaiveDate::parse_from_str(&soon, "%Y-%m-%d").unwrap());
        assert!(text.contains("New project: Shop & Site"), "{text}");
        assert!(text.contains("Total: ₹50,000.00"), "{text}");
        assert!(
            text.contains(&format!("- Advance: ₹20,000.00, due on {due}")),
            "{text}"
        );
        assert!(
            text.contains("- Design <b>: ₹10,000.00, date to be set"),
            "{text}"
        );
        assert!(text.contains("Not scheduled yet: ₹20,000.00."), "{text}");
        assert!(text.contains("before tax (18%)"), "{text}");
        // Every value from people is escaped once in the HTML part.
        assert!(text.contains("<strong>Shop &amp; Site</strong>"), "{text}");
        assert!(text.contains("Design &lt;b&gt;: ₹10,000.00"), "{text}");
        assert!(!text.contains("&amp;amp;"), "{text}");

        let notices = ok(browser.get(&server, &org(&client, "notifications")).await);
        let notice = line(&notices, "kind", "projectCreated");
        assert_eq!(notice["projectPid"], pid);
        assert_eq!(notice["amount"], 5_000_000);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn arabic_mail_isolates_typed_names_from_the_right_to_left_text() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut staff = owner(&server, &ctx).await;
        let (_, client) = customer(&server, CLIENT).await;
        verify(&ctx, CLIENT).await;
        sql(
            &ctx,
            &format!("UPDATE users SET language = 'ar' WHERE email = '{CLIENT}'"),
        )
        .await;
        let body = json!({
            "client": { "pid": client },
            "name": "App & API \"Phase 1\"",
            "currency": "USD",
            "amount": 500_000,
            "instalments": [{ "title": "Kickoff & <setup>", "amount": 100_000 }],
        });
        let before = sent(&ctx);
        ok(staff
            .post_once(&server, &admin("projects"), Uuid::new_v4(), body)
            .await);
        let texts = mail_texts(&ctx, before);
        assert_eq!(texts.len(), 1);
        let text = &texts[0];
        // HTML: each typed value in its own <bdi>, escaped once.
        assert!(
            text.contains("<strong><bdi>App &amp; API &quot;Phase 1&quot;</bdi></strong>"),
            "{text}"
        );
        assert!(
            text.contains("<li><bdi>Kickoff &amp; &lt;setup&gt;</bdi>:"),
            "{text}"
        );
        // Plain text and subject: first strong isolate and pop directional isolate.
        assert!(
            text.contains("\u{2068}App & API \"Phase 1\"\u{2069}"),
            "{text}"
        );
        assert!(
            text.contains("- \u{2068}Kickoff & <setup>\u{2069}:"),
            "{text}"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_reversal_and_an_amount_change_mail_their_amounts() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut staff = owner(&server, &ctx).await;
        let (_, client) = customer(&server, CLIENT).await;
        verify(&ctx, CLIENT).await;
        let pid = project(&server, &mut staff, &client, "Site", "INR", 5_000_000).await;

        let before = sent(&ctx);
        ok(staff
            .post_once(
                &server,
                &admin(&format!("projects/{pid}/amount-changes")),
                Uuid::new_v4(),
                json!({ "delta": 1_000_000, "reason": "Two more pages" }),
            )
            .await);
        let changed = mail_texts(&ctx, before);
        assert_eq!(changed.len(), 1);
        assert!(
            changed[0].contains("The amount for Site has changed"),
            "{}",
            changed[0]
        );
        assert!(
            changed[0].contains("changed from ₹50,000.00 to ₹60,000.00."),
            "{}",
            changed[0]
        );

        let due = instalment(&server, &mut staff, &pid, "Design", 2_000_000, None).await;
        ok(record(&server, &mut staff, &pid, cash(&ctx, &due, 2_000_000).await).await);
        let payment = detail(&server, &mut staff, &pid).await["payments"][0]["pid"]
            .as_str()
            .unwrap()
            .to_owned();
        let before = sent(&ctx);
        let reason = "Recorded on the wrong project by mistake";
        ok(staff
            .post_once(
                &server,
                &admin(&format!("projects/{pid}/payments/{payment}/reversal")),
                Uuid::new_v4(),
                json!({ "reason": reason, "code": fresh_code(&ctx).await }),
            )
            .await);
        let reversed = mail_texts(&ctx, before);
        assert_eq!(reversed.len(), 1);
        let text = &reversed[0];
        assert!(text.contains("A payment for Site was reversed"), "{text}");
        assert!(
            text.contains("a payment of ₹23,600.00 (Cash) for Site"),
            "{text}"
        );
        assert!(!text.contains(reason), "{text}");
    })
    .await;
}
