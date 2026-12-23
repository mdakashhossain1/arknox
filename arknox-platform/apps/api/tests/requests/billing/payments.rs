use arknox_api::{app::App, staff_access::Role};
use loco_rs::testing::prelude::*;
use serde_json::{json, Value};
use serial_test::serial;
use uuid::Uuid;

use super::support::{
    admin, audits, balance, cash, count, covered, customer, day, detail, fresh_code, instalment,
    line, number, ok, org, owner, project, record, staff,
};
use crate::requests::admin::support::{environment, wrong_code};

#[tokio::test]
#[serial]
async fn a_full_payment_settles_the_instalment_once() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let mut finance = staff(&server, &ctx, "money@example.org", Role::Finance).await;
        let (_, client) = customer(&server, "client@example.org").await;
        let pid = project(&server, &mut owner, &client, "Site", "INR", 5_000_000).await;
        let due = instalment(&server, &mut owner, &pid, "Design", 2_000_000, None).await;
        let body = cash(&ctx, &due, 2_000_000).await;

        let (first, second) = tokio::join!(
            record(&server, &mut owner, &pid, body.clone()),
            record(&server, &mut finance, &pid, body.clone()),
        );
        let (won, lost) = if first.status == 200 {
            (first, second)
        } else {
            (second, first)
        };
        ok(won);
        lost.refused(409, "already_paid");

        let project = detail(&server, &mut owner, &pid).await;
        assert_eq!(project["payments"].as_array().unwrap().len(), 1);
        assert_eq!(project["payments"][0]["amount"], 2_000_000);
        assert_eq!(project["payments"][0]["tax"], 360_000);
        assert_eq!(project["payments"][0]["taxRate"], 1800);
        assert!(project["payments"][0]["extra"].is_null());
        assert_eq!(covered(&project, &due), 2_000_000);
        assert_eq!(count(&ctx, "balance_entries").await, 0);
        assert_eq!(audits(&ctx, "payment_recorded").await, 1);
        assert_eq!(
            number(
                &ctx,
                "SELECT count(*) FROM audit_logs WHERE action = 'payment_recorded' \
                 AND amount = 2360000 AND currency = 'INR' AND balance_before IS NULL \
                 AND organization_id IS NOT NULL",
            )
            .await,
            1
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn extra_money_goes_to_the_balance_only_with_a_code() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut finance = staff(&server, &ctx, "money@example.org", Role::Finance).await;
        let (_, client) = customer(&server, "client@example.org").await;
        let pid = project(&server, &mut finance, &client, "Site", "INR", 5_000_000).await;
        let due = instalment(&server, &mut finance, &pid, "Design", 2_000_000, None).await;
        let mut body = cash(&ctx, &due, 2_500_000).await;

        record(&server, &mut finance, &pid, body.clone())
            .await
            .refused(400, "invalid_code");
        body["code"] = json!(wrong_code());
        record(&server, &mut finance, &pid, body.clone())
            .await
            .refused(400, "invalid_code");
        for table in [
            "project_payments",
            "payment_allocations",
            "balance_entries",
            "project_notices WHERE kind <> 'project_created'",
        ] {
            assert_eq!(count(&ctx, table).await, 0, "{table}");
        }
        assert_eq!(audits(&ctx, "payment_recorded").await, 0);

        body["code"] = json!(fresh_code(&ctx).await);
        ok(record(&server, &mut finance, &pid, body).await);
        assert_eq!(balance(&ctx, &client, "INR").await, 590_000);
        let project = detail(&server, &mut finance, &pid).await;
        assert_eq!(covered(&project, &due), 2_000_000);
        assert_eq!(
            project["payments"][0]["extra"],
            json!({ "currency": "INR", "amount": 590_000 })
        );
        assert_eq!(
            number(
                &ctx,
                "SELECT count(*) FROM audit_logs WHERE action = 'payment_recorded' \
                 AND amount = 2950000 AND balance_before = 0 AND balance_after = 590000",
            )
            .await,
            1
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn money_charged_in_another_currency_is_kept_in_that_currency() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (_, client) = customer(&server, "client@example.org").await;
        let pid = project(&server, &mut owner, &client, "Site", "INR", 5_000_000).await;
        let due = instalment(&server, &mut owner, &pid, "Design", 2_000_000, None).await;
        let mut body = cash(&ctx, &due, 2_500_000).await;
        body["code"] = json!(fresh_code(&ctx).await);
        for (charged, code) in [
            (json!({ "amount": 0, "currency": "USD" }), "invalid_amount"),
            (json!({ "amount": 5, "currency": "XXX" }), "invalid_currency"),
            (json!({ "amount": 5, "currency": "INR" }), "invalid_currency"),
        ] {
            let mut bad = body.clone();
            bad["charged"] = charged;
            bad["code"] = Value::Null;
            record(&server, &mut owner, &pid, bad)
                .await
                .refused(400, code);
        }
        body["charged"] = json!({ "amount": 30_000, "currency": "USD" });
        ok(record(&server, &mut owner, &pid, body).await);

        assert_eq!(balance(&ctx, &client, "USD").await, 6_000);
        assert_eq!(balance(&ctx, &client, "INR").await, 0);
        let project = detail(&server, &mut owner, &pid).await;
        let payment = &project["payments"][0];
        assert_eq!(payment["charged"]["amount"], 30_000);
        assert_eq!(payment["charged"]["currency"], "USD");
        let rate = payment["charged"]["rate"].as_f64().unwrap();
        assert!((rate - 2_950_000.0 / 30_000.0).abs() < 1e-3, "{rate}");
        assert_eq!(
            payment["extra"],
            json!({ "currency": "USD", "amount": 6_000 })
        );
        assert_eq!(
            number(
                &ctx,
                "SELECT count(*) FROM project_payments WHERE fx_source = 'staff' AND fx_at IS NOT NULL",
            )
            .await,
            1
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn an_unscheduled_payment_creates_its_instalment() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (_, client) = customer(&server, "client@example.org").await;
        let pid = project(&server, &mut owner, &client, "Site", "INR", 1_000).await;
        instalment(&server, &mut owner, &pid, "Planned", 600, None).await;
        let today = day(&ctx, 0).await;
        let body = |amount: i64| {
            json!({ "amount": amount, "date": today, "method": "other", "title": "Extra work" })
        };

        // The open instalment is filled first; only the rest needs a title.
        let mut untitled = body(700);
        untitled["title"] = json!(" ");
        record(&server, &mut owner, &pid, untitled)
            .await
            .refused(400, "invalid_request");
        let mut over = body(1_100);
        over["reference"] = json!("\u{0930}\u{0938}\u{0940}\u{0926} 7");
        over["code"] = json!(fresh_code(&ctx).await);
        ok(record(&server, &mut owner, &pid, over).await);
        let project = detail(&server, &mut owner, &pid).await;
        let planned = line(&project["instalments"], "title", "Planned");
        assert_eq!(covered(&project, planned["pid"].as_str().unwrap()), 600);
        let created = line(&project["instalments"], "title", "Extra work");
        assert_eq!(created["amount"], 400);
        assert_eq!(created["due"], today.as_str());
        assert_eq!(covered(&project, created["pid"].as_str().unwrap()), 400);
        assert_eq!(project["payments"].as_array().unwrap().len(), 1);
        assert_eq!(project["payments"][0]["amount"], 1_000);
        assert_eq!(balance(&ctx, &client, "INR").await, 118);

        record(&server, &mut owner, &pid, body(1))
            .await
            .refused(409, "already_paid");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_payment_without_an_instalment_fills_the_oldest_open_ones_first() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (_, client) = customer(&server, "client@example.org").await;
        let pid = project(&server, &mut owner, &client, "Site", "INR", 5_000_000).await;
        let (soon, later, past) = (day(&ctx, 5).await, day(&ctx, 20).await, day(&ctx, -1).await);
        let launch = instalment(&server, &mut owner, &pid, "Launch", 2_000_000, Some(&later)).await;
        let design = instalment(&server, &mut owner, &pid, "Design", 1_000_000, Some(&soon)).await;
        let advance =
            instalment(&server, &mut owner, &pid, "Advance", 1_000_000, Some(&past)).await;
        ok(record(
            &server,
            &mut owner,
            &pid,
            cash(&ctx, &advance, 1_000_000).await,
        )
        .await);
        let today = day(&ctx, 0).await;
        let body = |amount: i64| json!({ "amount": amount, "date": today, "method": "other" });

        // Later instalments are still open, so this is not `already_paid`.
        ok(record(&server, &mut owner, &pid, body(1_500_000)).await);
        let project = detail(&server, &mut owner, &pid).await;
        assert_eq!(covered(&project, &advance), 1_000_000);
        assert_eq!(covered(&project, &design), 1_000_000);
        assert_eq!(covered(&project, &launch), 500_000);
        let payments = project["payments"].as_array().unwrap();
        assert_eq!(payments.len(), 2);
        let spread = payments
            .iter()
            .find(|payment| payment["amount"] == 1_500_000)
            .unwrap();
        assert_eq!(spread["tax"], 270_000);
        assert!(spread["extra"].is_null());
        assert_eq!(count(&ctx, "balance_entries").await, 0);
        assert_eq!(
            number(
                &ctx,
                "SELECT count(*) FROM audit_logs WHERE action = 'payment_recorded' \
                 AND amount = 1770000",
            )
            .await,
            1
        );

        // The rest of the last instalment, then the part not scheduled yet, which needs
        // a title for the instalment it becomes.
        record(&server, &mut owner, &pid, body(2_500_000))
            .await
            .refused(400, "invalid_request");
        let mut titled = body(2_500_000);
        titled["title"] = json!("Extra work");
        ok(record(&server, &mut owner, &pid, titled).await);
        let project = detail(&server, &mut owner, &pid).await;
        assert_eq!(covered(&project, &launch), 2_000_000);
        let created = line(&project["instalments"], "title", "Extra work");
        assert_eq!(created["amount"], 1_000_000);
        assert_eq!(
            covered(&project, created["pid"].as_str().unwrap()),
            1_000_000
        );
        assert_eq!(count(&ctx, "balance_entries").await, 0);

        record(&server, &mut owner, &pid, body(1))
            .await
            .refused(409, "already_paid");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_payment_with_the_same_key_is_recorded_once() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (_, client) = customer(&server, "client@example.org").await;
        let pid = project(&server, &mut owner, &client, "Site", "INR", 1_000).await;
        let due = instalment(&server, &mut owner, &pid, "A", 600, None).await;
        let other = instalment(&server, &mut owner, &pid, "B", 400, None).await;
        let path = admin(&format!("projects/{pid}/payments"));
        let key = Uuid::new_v4();
        let body = cash(&ctx, &due, 100).await;
        let mut twin = owner.clone();

        let (first, second) = tokio::join!(
            owner.post_once(&server, &path, key, body.clone()),
            twin.post_once(&server, &path, key, body.clone()),
        );
        ok(first);
        ok(second);
        assert_eq!(count(&ctx, "project_payments").await, 1);
        assert_eq!(audits(&ctx, "payment_recorded").await, 1);

        let mut usd = body.clone();
        usd["charged"] = json!({ "amount": 2, "currency": "USD" });
        for changed in [
            cash(&ctx, &due, 101).await,
            cash(&ctx, &other, 100).await,
            usd,
        ] {
            owner
                .post_once(&server, &path, key, changed)
                .await
                .refused(409, "idempotency_mismatch");
        }
        owner
            .post(&server, &path, body)
            .await
            .refused(400, "invalid_request");

        let over = Uuid::new_v4();
        let mut body = cash(&ctx, &due, 700).await;
        body["code"] = json!(fresh_code(&ctx).await);
        ok(owner.post_once(&server, &path, over, body.clone()).await);
        ok(owner.post_once(&server, &path, over, body.clone()).await);
        body["amount"] = json!(701);
        owner
            .post_once(&server, &path, over, body)
            .await
            .refused(409, "idempotency_mismatch");
        assert_eq!(count(&ctx, "project_payments").await, 2);
        assert_eq!(count(&ctx, "balance_entries").await, 1);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_bank_reference_is_used_once() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (_, client) = customer(&server, "client@example.org").await;
        let (_, stranger) = customer(&server, "stranger@example.org").await;
        let one = project(&server, &mut owner, &client, "One", "INR", 1_000).await;
        let two = project(&server, &mut owner, &stranger, "Two", "INR", 1_000).await;
        let first = instalment(&server, &mut owner, &one, "A", 500, None).await;
        let second = instalment(&server, &mut owner, &two, "A", 500, None).await;
        let transfer = |due: &str, mut body: Value, reference: Value| {
            body["method"] = json!("bank_transfer");
            body["instalmentPid"] = json!(due);
            body["reference"] = reference;
            body
        };
        let base = cash(&ctx, &first, 100).await;

        for reference in [Value::Null, json!(" - ")] {
            record(
                &server,
                &mut owner,
                &one,
                transfer(&first, base.clone(), reference),
            )
            .await
            .refused(400, "reference_required");
        }
        ok(record(
            &server,
            &mut owner,
            &one,
            transfer(&first, base.clone(), json!("utr-99 1")),
        )
        .await);
        record(
            &server,
            &mut owner,
            &two,
            transfer(&second, base.clone(), json!("UTR991")),
        )
        .await
        .refused(409, "reference_used");
        assert_eq!(count(&ctx, "project_payments").await, 1);
        assert_eq!(audits(&ctx, "payment_recorded").await, 1);

        let mut tomorrow = base.clone();
        tomorrow["date"] = json!(day(&ctx, 1).await);
        record(&server, &mut owner, &one, tomorrow)
            .await
            .refused(400, "invalid_date");
        // The day the admin form may choose up to.
        let shown = detail(&server, &mut owner, &one).await;
        assert_eq!(shown["billingDay"], day(&ctx, 0).await.as_str());
        for (field, value, code) in [
            ("amount", json!(0), "invalid_amount"),
            ("amount", json!(10_000_000_000_001_i64), "invalid_amount"),
            ("method", json!("balance"), "invalid_request"),
            ("date", json!("yesterday"), "invalid_request"),
        ] {
            let mut body = base.clone();
            body[field] = value;
            record(&server, &mut owner, &one, body)
                .await
                .refused(400, code);
        }
        assert_eq!(count(&ctx, "project_payments").await, 1);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn the_billing_overview_lists_what_is_due_and_what_was_paid() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (_, client) = customer(&server, "client@example.org").await;
        let pid = project(&server, &mut owner, &client, "Site", "INR", 1_000).await;
        let held = project(&server, &mut owner, &client, "Held", "INR", 1_000).await;
        let past = day(&ctx, -2).await;
        let next = day(&ctx, 5).await;
        let late = instalment(&server, &mut owner, &pid, "Late", 300, Some(&past)).await;
        instalment(&server, &mut owner, &pid, "Next", 300, Some(&next)).await;
        instalment(&server, &mut owner, &pid, "Undated", 300, None).await;
        instalment(&server, &mut owner, &held, "Held", 300, Some(&past)).await;
        ok(owner
            .post(
                &server,
                &admin(&format!("projects/{held}/status")),
                json!({ "status": "on_hold" }),
            )
            .await);
        ok(record(&server, &mut owner, &pid, cash(&ctx, &late, 100).await).await);

        let overview = ok(owner.get(&server, &admin("billing")).await);
        let due = overview["due"].as_array().unwrap();
        assert_eq!(due.len(), 2);
        assert_eq!(due[0]["title"], "Late");
        assert_eq!(due[0]["remaining"], 200);
        assert_eq!(due[0]["overdue"], true);
        assert_eq!(due[0]["projectPid"], pid.as_str());
        assert_eq!(due[0]["client"], "Asha Studio");
        assert_eq!(due[1]["overdue"], false);
        assert_eq!(overview["history"][0]["project"], "Site");
        assert_eq!(overview["history"][0]["payment"]["amount"], 100);
        assert_eq!(overview["transfers"], json!([]));
        assert_eq!(overview["bankTransfer"]["on"], false);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn money_in_another_currency_is_shared_out_over_the_bills_it_paid() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (mut client, organization) = customer(&server, "client@example.org").await;
        let pid = project(&server, &mut owner, &organization, "Site", "INR", 9_000).await;
        for (title, amount, due) in [("A", 1_000, 1), ("B", 1_000, 2), ("C", 1_000, 3)] {
            let due = day(&ctx, due).await;
            instalment(&server, &mut owner, &pid, title, amount, Some(&due)).await;
        }
        // One payment of 100.00 US dollars pays all three.
        let mut body = cash(&ctx, "", 3_000).await;
        body.as_object_mut().unwrap().remove("instalmentPid");
        body["charged"] = json!({ "amount": 10_000, "currency": "USD" });
        ok(record(&server, &mut owner, &pid, body).await);

        let shown = ok(client.get(&server, &org(&organization, "projects")).await);
        let charged: Vec<i64> = ["A", "B", "C"]
            .iter()
            .map(|title| {
                let paid = &line(&shown[0]["instalments"], "title", title)["paid"];
                assert_eq!(paid["charged"]["currency"], "USD", "{paid}");
                paid["charged"]["amount"].as_i64().unwrap()
            })
            .collect();
        assert_eq!(charged, [3_333, 3_333, 3_334]);
    })
    .await;
}
