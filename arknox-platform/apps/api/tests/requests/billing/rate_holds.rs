//! Decision 12 of `billing-backend.md`: a rate that moved more than about 20% is held,
//! converted auto-pay waits for staff, and same-currency auto-pay goes on.

use arknox_api::{app::App, staff_access::Role};
use loco_rs::{app::AppContext, testing::prelude::*, TestServer};
use serde_json::json;
use serial_test::serial;
use uuid::Uuid;

use super::support::{
    admin, audits, balance, change_balance, covered, customer, day, detail, fresh_code, instalment,
    number, ok, owner, project, set_auto_pay, staff,
};
use crate::requests::admin::support::{environment, sql, wrong_code, Browser};

async fn rate(ctx: &AppContext, currency: &str, micros: i64) {
    sql(
        ctx,
        &format!(
            "INSERT INTO exchange_rates (currency, per_usd_micros, source, rated_at) \
             VALUES ('{currency}', {micros}, 'exchangerate-api', now() - interval '2 hours')"
        ),
    )
    .await;
}

/// A pending hold of INR at 120 per dollar, from a stored 95.
async fn held(ctx: &AppContext) -> String {
    let pid = Uuid::new_v4().to_string();
    sql(
        ctx,
        &format!(
            "INSERT INTO exchange_rate_holds \
             (pid, currency, per_usd_micros, previous_micros, source, rated_at) \
             VALUES ('{pid}', 'INR', 120000000, 95000000, 'exchangerate-api', \
             now() - interval '1 hour')"
        ),
    )
    .await;
    pid
}

fn holds(rest: &str) -> String {
    admin(&format!("exchange-rates/holds{rest}"))
}

/// A USD bill of 100.00 due today, a USD balance of 50.00 and an INR balance of
/// 20000.00, with auto-pay switched on last. Answers the project and the bill.
async fn bill(
    server: &TestServer,
    ctx: &AppContext,
    owner: &mut Browser,
    browser: &mut Browser,
    client: &str,
) -> (String, String) {
    let pid = project(server, owner, client, "Site", "USD", 100_000).await;
    let due = instalment(
        server,
        owner,
        &pid,
        "Design",
        10_000,
        Some(&day(ctx, 0).await),
    )
    .await;
    set_auto_pay(server, browser, client, false).await;
    ok(change_balance(server, ctx, owner, client, "adjustment", "INR", 2_000_000).await);
    ok(change_balance(server, ctx, owner, client, "adjustment", "USD", 5_000).await);
    set_auto_pay(server, browser, client, true).await;
    (pid, due)
}

#[tokio::test]
#[serial]
async fn a_held_rate_waits_for_an_owner_to_confirm_it() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (mut browser, client) = customer(&server, "client@example.org").await;
        rate(&ctx, "INR", 95_000_000).await;
        let hold = held(&ctx).await;
        let (pid, due) = bill(&server, &ctx, &mut owner, &mut browser, &client).await;

        // Only the USD balance paid; the INR balance waits for the held rate.
        assert_eq!(
            covered(&detail(&server, &mut owner, &pid).await, &due),
            4_237
        );
        assert_eq!(balance(&ctx, &client, "USD").await, 0);
        assert_eq!(balance(&ctx, &client, "INR").await, 2_000_000);

        let listed = ok(owner.get(&server, &holds("")).await);
        assert_eq!(listed.as_array().unwrap().len(), 1);
        let first = &listed[0];
        assert_eq!(first["pid"], hold.as_str());
        assert_eq!(first["currency"], "INR");
        assert_eq!(first["rateMicros"], 120_000_000);
        assert_eq!(first["previousRateMicros"], 95_000_000);
        assert_eq!(first["changeBp"], 2_632);
        assert_eq!(first["storedRateMicros"], 95_000_000);
        assert!(first["storedRatedAt"].is_string());
        assert_eq!(first["status"], "pending");
        assert!(first.get("decidedAt").is_none());

        let confirm = holds(&format!("/{hold}/confirm"));
        let mut finance = staff(&server, &ctx, "money@example.org", Role::Finance).await;
        ok(finance.get(&server, &holds("")).await);
        finance
            .post(&server, &confirm, json!({ "code": fresh_code(&ctx).await }))
            .await
            .refused(404, "not_found");
        owner
            .post(&server, &confirm, json!({ "code": wrong_code() }))
            .await
            .refused(400, "invalid_code");
        owner
            .post(
                &server,
                &holds(&format!("/{}/confirm", Uuid::new_v4())),
                json!({ "code": fresh_code(&ctx).await }),
            )
            .await
            .refused(404, "not_found");
        assert_eq!(audits(&ctx, "exchange_rate_confirmed").await, 0);

        ok(owner
            .post(&server, &confirm, json!({ "code": fresh_code(&ctx).await }))
            .await);
        owner
            .post(&server, &confirm, json!({ "code": fresh_code(&ctx).await }))
            .await
            .refused(409, "already_decided");
        assert_eq!(
            number(
                &ctx,
                "SELECT per_usd_micros FROM exchange_rates WHERE currency = 'INR'"
            )
            .await,
            120_000_000
        );
        assert_eq!(
            number(
                &ctx,
                "SELECT count(*) FROM exchange_rate_holds h JOIN staff s ON s.id = h.decided_by \
                 WHERE h.status = 'confirmed' AND s.email = 'owner@example.org' \
                 AND h.decided_at IS NOT NULL AND h.reason IS NULL",
            )
            .await,
            1
        );
        assert_eq!(
            number(
                &ctx,
                "SELECT count(*) FROM audit_logs WHERE action = 'exchange_rate_confirmed' \
                 AND target = 'INR 95.000000>120.000000 (+26.32%)' AND actor_name <> ''",
            )
            .await,
            1
        );
        let listed = ok(owner.get(&server, &holds("")).await);
        assert_eq!(listed[0]["status"], "confirmed");
        assert!(listed[0]["decidedAt"].is_string());

        // The next run converts at the confirmed rate: USD 68.00 is INR 8160.00.
        set_auto_pay(&server, &mut browser, &client, false).await;
        set_auto_pay(&server, &mut browser, &client, true).await;
        assert_eq!(
            covered(&detail(&server, &mut owner, &pid).await, &due),
            10_000
        );
        assert_eq!(balance(&ctx, &client, "INR").await, 2_000_000 - 816_000);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_rejected_rate_leaves_the_stored_one_in_use() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (mut browser, client) = customer(&server, "client@example.org").await;
        rate(&ctx, "INR", 95_000_000).await;
        let hold = held(&ctx).await;
        let (pid, due) = bill(&server, &ctx, &mut owner, &mut browser, &client).await;
        assert_eq!(balance(&ctx, &client, "INR").await, 2_000_000);

        let reject = holds(&format!("/{hold}/reject"));
        let mut finance = staff(&server, &ctx, "money@example.org", Role::Finance).await;
        ok(finance.get(&server, &holds("")).await);
        let wrong = json!({ "reason": "Wrong answer", "code": fresh_code(&ctx).await });
        finance
            .post(&server, &reject, wrong)
            .await
            .refused(404, "not_found");
        for reason in ["no", "", &"x".repeat(501)] {
            let body = json!({ "reason": reason, "code": fresh_code(&ctx).await });
            owner
                .post(&server, &reject, body)
                .await
                .refused(400, "invalid_request");
        }
        let body = json!({ "reason": "Wrong answer" });
        owner
            .post(&server, &reject, body)
            .await
            .refused(400, "invalid_request");
        let body = json!({ "reason": "Wrong answer", "code": wrong_code() });
        owner
            .post(&server, &reject, body)
            .await
            .refused(400, "invalid_code");
        let body = json!({ "reason": "Wrong answer", "code": fresh_code(&ctx).await });
        owner
            .post(&server, &holds("/not-a-pid/reject"), body)
            .await
            .refused(404, "not_found");

        let body =
            json!({ "reason": "The provider sent a wrong rate", "code": fresh_code(&ctx).await });
        ok(owner.post(&server, &reject, body).await);
        let body = json!({ "reason": "Again", "code": fresh_code(&ctx).await });
        owner
            .post(&server, &reject, body)
            .await
            .refused(409, "already_decided");
        owner
            .post(
                &server,
                &holds(&format!("/{hold}/confirm")),
                json!({ "code": fresh_code(&ctx).await }),
            )
            .await
            .refused(409, "already_decided");
        assert_eq!(
            number(
                &ctx,
                "SELECT per_usd_micros FROM exchange_rates WHERE currency = 'INR'"
            )
            .await,
            95_000_000
        );
        assert_eq!(
            number(
                &ctx,
                "SELECT count(*) FROM audit_logs WHERE action = 'exchange_rate_rejected' \
                 AND target = 'INR 95.000000>120.000000 (+26.32%)' \
                 AND reason = 'The provider sent a wrong rate'",
            )
            .await,
            1
        );
        let listed = ok(owner.get(&server, &holds("")).await);
        assert_eq!(listed[0]["status"], "rejected");
        assert_eq!(listed[0]["reason"], "The provider sent a wrong rate");

        // Back on the stored 95: USD 68.00 is INR 6460.00.
        set_auto_pay(&server, &mut browser, &client, false).await;
        set_auto_pay(&server, &mut browser, &client, true).await;
        assert_eq!(
            covered(&detail(&server, &mut owner, &pid).await, &due),
            10_000
        );
        assert_eq!(balance(&ctx, &client, "INR").await, 2_000_000 - 646_000);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn rate_holds_do_not_exist_for_other_roles() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let hold = held(&ctx).await;
        let mut support = staff(&server, &ctx, "help@example.org", Role::Support).await;
        let (mut browser, _) = customer(&server, "client@example.org").await;
        let mut anonymous = Browser::default();
        let body = json!({ "code": fresh_code(&ctx).await, "reason": "Because of it" });
        for who in [&mut support, &mut browser, &mut anonymous] {
            who.get(&server, &holds("")).await.refused(404, "not_found");
            for action in ["confirm", "reject"] {
                who.post(&server, &holds(&format!("/{hold}/{action}")), body.clone())
                    .await
                    .refused(404, "not_found");
            }
        }
        assert_eq!(
            number(
                &ctx,
                "SELECT count(*) FROM exchange_rate_holds WHERE status = 'pending'"
            )
            .await,
            1
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_first_rate_for_a_currency_clients_hold_waits_for_an_owner() {
    use arknox_api::exchange_rates::{keep, Kept, Published};

    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (mut browser, client) = customer(&server, "client@example.org").await;
        let (pid, due) = bill(&server, &ctx, &mut owner, &mut browser, &client).await;
        assert_eq!(
            covered(&detail(&server, &mut owner, &pid).await, &due),
            4_237
        );

        let published = Published {
            rated_at: chrono::Utc::now() - chrono::Duration::hours(1),
            rates: vec![("INR".to_owned(), 95_000_000), ("EUR".to_owned(), 900_000)],
        };
        assert_eq!(
            keep(&ctx.db, &published).await.unwrap(),
            Kept { stored: 1, held: 1 }
        );
        let listed = ok(owner.get(&server, &holds("")).await);
        assert_eq!(listed[0]["currency"], "INR");
        assert!(listed[0].get("previousRateMicros").is_none());
        assert!(listed[0].get("changeBp").is_none());
        assert!(listed[0].get("storedRateMicros").is_none());
        assert_eq!(
            number(
                &ctx,
                "SELECT count(*) FROM audit_logs WHERE action = 'exchange_rate_held' \
                 AND target = 'INR first 95.000000'",
            )
            .await,
            1
        );

        let hold = listed[0]["pid"].as_str().unwrap().to_owned();
        let body = json!({ "code": fresh_code(&ctx).await });
        ok(owner
            .post(&server, &holds(&format!("/{hold}/confirm")), body)
            .await);
        set_auto_pay(&server, &mut browser, &client, false).await;
        set_auto_pay(&server, &mut browser, &client, true).await;
        assert_eq!(
            covered(&detail(&server, &mut owner, &pid).await, &due),
            10_000
        );
        assert_eq!(balance(&ctx, &client, "INR").await, 2_000_000 - 646_000);
    })
    .await;
}
