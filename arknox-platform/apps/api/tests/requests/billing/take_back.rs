//! Money Razorpay took back of a payment that was credited, and how an Owner takes it back
//! from the balance.

use arknox_api::{
    billing::{self, reversals, Actor},
    staff_access::Role,
};
use loco_rs::{app::AppContext, TestServer};
use migration::{Migrator, MigratorTrait};
use sea_orm::{ConnectionTrait, TransactionTrait};
use serde_json::{json, Value};
use serial_test::serial;
use uuid::Uuid;

use super::{
    razorpay::{capture, open, pay_project, stand_in, verified, with_razorpay, with_tax, Mode},
    support::{
        admin, audits, balance, change_balance, count, covered, credit, customer, day, detail,
        fresh_code, instalment, number, ok, org, owner, project, staff,
    },
    uncredited::{deliver, paid_twice, refund, take},
};
use crate::requests::{
    admin::support::{Answer, Browser},
    mailbox::last_mail_text,
};

fn dispute(what: &str, id: &str, payment: &str, amount: i64) -> String {
    json!({ "event": format!("payment.dispute.{what}"), "payload": {
        "dispute": { "entity": { "id": id, "payment_id": payment, "amount": amount,
            "currency": "INR" } } } })
    .to_string()
}

async fn cards(server: &TestServer, staff: &mut Browser) -> Vec<Value> {
    ok(staff
        .get(server, &admin("gateway-payments/reversals"))
        .await)
    .as_array()
    .unwrap()
    .clone()
}

async fn attention(server: &TestServer, staff: &mut Browser) -> Value {
    ok(staff.get(server, &admin("overview")).await)["attention"]["reversals"].clone()
}

fn act(card: &Value, what: &str) -> String {
    let pid = card["pid"].as_str().unwrap();
    admin(&format!("gateway-payments/reversals/{pid}/{what}"))
}

async fn preview(server: &TestServer, owner: &mut Browser, card: &Value) -> Value {
    ok(owner.get(server, &act(card, "preview")).await)
}

/// What the Owner sends after seeing `preview`.
async fn answer(ctx: &AppContext, preview: &Value) -> Value {
    let bills = preview["bills"].as_array().unwrap();
    json!({
        "take": preview["take"],
        "balance": preview["balance"],
        "bills": bills.iter().map(|bill| bill["pid"].clone()).collect::<Vec<_>>(),
        "code": fresh_code(ctx).await,
    })
}

async fn take_back(
    server: &TestServer,
    ctx: &AppContext,
    owner: &mut Browser,
    card: &Value,
) -> Answer {
    let seen = preview(server, owner, card).await;
    let body = answer(ctx, &seen).await;
    owner.post(server, &act(card, "take-back"), body).await
}

async fn close(server: &TestServer, ctx: &AppContext, owner: &mut Browser, card: &Value) -> Answer {
    let body = json!({ "reason": "Settled with the client", "code": fresh_code(ctx).await });
    owner.post(server, &act(card, "close"), body).await
}

/// A client whose balance got `amount` from `pay_Fake1`, for `order_Fake1`.
async fn paid(server: &TestServer, amount: i64) -> (Browser, String) {
    let (mut client, organization) = customer(server, "client@example.org").await;
    ok(open(server, &mut client, &organization, Uuid::new_v4(), amount).await);
    take(server, "pay_Fake1", "order_Fake1", amount).await;
    (client, organization)
}

#[tokio::test]
#[serial]
async fn an_owner_takes_refunds_back_once_and_never_more_than_was_added() {
    let (url, _) = stand_in(Mode::Answers).await;
    with_razorpay(&url, |server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let mut finance = staff(&server, &ctx, "finance@example.org", Role::Finance).await;
        let mut support = staff(&server, &ctx, "support@example.org", Role::Support).await;
        let (mut client, organization) = paid(&server, 50_000).await;
        assert_eq!(attention(&server, &mut finance).await, 0);

        let event = refund("rfnd_Fake1", "pay_Fake1", "order_Fake1", 20_000);
        for _ in 0..2 {
            deliver(&server, &event).await;
        }
        assert_eq!(
            balance(&ctx, &organization, "INR").await,
            50_000,
            "nothing leaves the balance by itself"
        );
        let list = cards(&server, &mut finance).await;
        assert_eq!(list.len(), 1);
        let card = &list[0];
        assert_eq!(card["client"]["pid"], organization.as_str());
        assert_eq!(
            (&card["kind"], &card["status"], &card["amount"]),
            (&json!("refund"), &json!("waiting"), &json!(20_000))
        );
        assert_eq!(
            (&card["reference"], &card["payment"], &card["added"]),
            (&json!("rfnd_Fake1"), &json!("pay_Fake1"), &json!(50_000))
        );
        assert!(card.get("id").is_none() && card.get("taken").is_none());
        assert_eq!(attention(&server, &mut finance).await, 1);
        assert_eq!(attention(&server, &mut support).await, Value::Null);

        // Finance sees the card; only an Owner decides. Support sees nothing.
        support
            .get(&server, &admin("gateway-payments/reversals"))
            .await
            .refused(404, "not_found");
        for staff in [&mut finance, &mut support] {
            staff
                .get(&server, &act(card, "preview"))
                .await
                .refused(404, "not_found");
            let code = fresh_code(&ctx).await;
            let body = json!({ "take": 20_000, "balance": 50_000, "bills": [], "code": code,
                "reason": "Settled" });
            for what in ["take-back", "close"] {
                staff
                    .post(&server, &act(card, what), body.clone())
                    .await
                    .refused(404, "not_found");
            }
        }

        let seen = preview(&server, &mut owner, card).await;
        assert_eq!(
            seen,
            json!({ "take": 20_000, "balance": 50_000, "after": 30_000, "bills": [] })
        );
        assert_eq!(balance(&ctx, &organization, "INR").await, 50_000);
        assert_eq!(audits(&ctx, "gateway_reversal_taken_back").await, 0);

        let mut body = answer(&ctx, &seen).await;
        let path = act(card, "take-back");
        body["code"] = json!("000000");
        owner
            .post(&server, &path, body.clone())
            .await
            .refused(400, "invalid_code");
        body["code"] = json!(fresh_code(&ctx).await);
        body["note"] = json!(" Client asked ");
        ok(owner.post(&server, &path, body.clone()).await);
        assert_eq!(balance(&ctx, &organization, "INR").await, 30_000);
        body["code"] = json!(fresh_code(&ctx).await);
        owner
            .post(&server, &path, body)
            .await
            .refused(409, "already_decided");
        close(&server, &ctx, &mut owner, card)
            .await
            .refused(409, "already_decided");
        deliver(&server, &event).await;
        assert_eq!(balance(&ctx, &organization, "INR").await, 30_000);
        assert_eq!(
            number(
                &ctx,
                "SELECT count(*) FROM audit_logs WHERE action = 'gateway_reversal_taken_back' \
                 AND target = 'razorpay refund rfnd_Fake1 of pay_Fake1' AND amount = 20000 \
                 AND balance_before = 50000 AND balance_after = 30000 AND reason = 'Client asked'"
            )
            .await,
            1
        );
        let done = &cards(&server, &mut finance).await[0];
        assert_eq!(
            (&done["status"], &done["taken"], &done["note"]),
            (&json!("taken"), &json!(20_000), &json!("Client asked"))
        );
        assert!(done["decidedBy"].is_string());

        // The client sees what it was, not who did it or why.
        let wallet = ok(client.get(&server, &org(&organization, "balance")).await);
        assert_eq!(wallet["entries"][0]["kind"], "gateway_refund");
        assert_eq!(wallet["entries"][0]["amount"], -20_000);
        assert_eq!(wallet["entries"][0]["method"], "razorpay");
        assert!(!wallet.to_string().contains("Client asked"));

        // A dispute of the whole payment takes only what is left of it, then nothing.
        deliver(&server, &dispute("lost", "disp_Fake1", "pay_Fake1", 50_000)).await;
        credit(&server, &ctx, &mut owner, &organization, 100_000).await;
        let list = cards(&server, &mut owner).await;
        assert_eq!(preview(&server, &mut owner, &list[0]).await["take"], 30_000);
        ok(take_back(&server, &ctx, &mut owner, &list[0]).await);
        assert_eq!(balance(&ctx, &organization, "INR").await, 100_000);
        let late = refund("rfnd_Fake2", "pay_Fake1", "order_Fake1", 30_000);
        deliver(&server, &late).await;
        let list = cards(&server, &mut owner).await;
        assert_eq!(
            preview(&server, &mut owner, &list[0]).await,
            json!({ "take": 0, "balance": 100_000, "bills": [] })
        );
        take_back(&server, &ctx, &mut owner, &list[0])
            .await
            .refused(409, "insufficient_balance");
        ok(close(&server, &ctx, &mut owner, &list[0]).await);
        assert_eq!(balance(&ctx, &organization, "INR").await, 100_000);
        assert_eq!(attention(&server, &mut owner).await, 0);

        for sql in [
            "UPDATE gateway_reversals SET note = 'x'",
            "DELETE FROM gateway_reversals",
            "TRUNCATE gateway_reversals",
        ] {
            assert!(ctx.db.execute_unprepared(sql).await.is_err(), "{sql}");
        }
    })
    .await;
}

#[tokio::test]
#[serial]
async fn bills_the_balance_paid_are_owed_again_newest_first() {
    let (url, _) = stand_in(Mode::Answers).await;
    with_razorpay(&url, |server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (mut client, organization) = customer(&server, "client@example.org").await;
        verified(&ctx, "client@example.org").await;
        let pid = project(&server, &mut owner, &organization, "Site", "INR", 9_000_000).await;
        let (before, today) = (day(&ctx, -1).await, day(&ctx, 0).await);
        let first = instalment(&server, &mut owner, &pid, "First", 100_000, Some(&before)).await;
        let second = instalment(&server, &mut owner, &pid, "Second", 200_000, Some(&today)).await;
        let (one, two) = (with_tax(&ctx, 100_000).await, with_tax(&ctx, 200_000).await);
        let amount = one + two + 5_000;
        ok(open(&server, &mut client, &organization, Uuid::new_v4(), amount).await);
        take(&server, "pay_Fake1", "order_Fake1", amount).await;
        assert_eq!(
            balance(&ctx, &organization, "INR").await,
            5_000,
            "auto-pay ran"
        );

        let event = refund("rfnd_Fake1", "pay_Fake1", "order_Fake1", 50_000);
        deliver(&server, &event).await;
        let card = cards(&server, &mut owner).await[0].clone();
        let seen = preview(&server, &mut owner, &card).await;
        assert_eq!(
            (&seen["take"], &seen["balance"], &seen["after"]),
            (&json!(50_000), &json!(5_000), &json!(5_000 + two - 50_000))
        );
        assert_eq!(seen["bills"].as_array().unwrap().len(), 1);
        assert_eq!(seen["bills"][0]["subject"], "Site: Second");
        assert_eq!(seen["bills"][0]["amount"], -two);
        assert_eq!(seen["bills"][0]["owed"], true);
        assert!(seen.get("staffTook").is_none());
        // A look changes nothing and mails nobody.
        assert_eq!(audits(&ctx, "payment_reversed").await, 0);
        let jobs = count(&ctx, "jobs").await;
        let mail = last_mail_text(&ctx);

        // The balance moved after the look: nothing happens until the Owner looks again.
        let stale = answer(&ctx, &seen).await;
        credit(&server, &ctx, &mut owner, &organization, 10_000).await;
        let path = act(&card, "take-back");
        let mut again = stale.clone();
        again["code"] = json!(fresh_code(&ctx).await);
        owner
            .post(&server, &path, again)
            .await
            .refused(409, "changed");
        // Each part of what was seen counts.
        for (part, wrong) in [
            ("take", json!(49_999)),
            ("balance", json!(15_001)),
            ("bills", json!([])),
        ] {
            let mut other = stale.clone();
            other["balance"] = json!(15_000);
            other[part] = wrong;
            other["code"] = json!(fresh_code(&ctx).await);
            owner
                .post(&server, &path, other)
                .await
                .refused(409, "changed");
        }
        assert_eq!(balance(&ctx, &organization, "INR").await, 15_000);
        assert_eq!(audits(&ctx, "payment_reversed").await, 0);
        assert_eq!(count(&ctx, "jobs").await, jobs);
        assert_eq!(last_mail_text(&ctx), mail);

        ok(take_back(&server, &ctx, &mut owner, &card).await);
        assert_eq!(
            balance(&ctx, &organization, "INR").await,
            15_000 + two - 50_000
        );
        let detail = detail(&server, &mut owner, &pid).await;
        assert_eq!(covered(&detail, &first), 100_000);
        assert_eq!(covered(&detail, &second), 0);
        assert_eq!(
            number(
                &ctx,
                "SELECT count(*) FROM instalments WHERE held_at IS NOT NULL AND title = 'Second'"
            )
            .await,
            1
        );
        let mail = last_mail_text(&ctx);
        assert!(mail.contains("To: client@example.org"), "{mail}");
        assert!(mail.contains("Second") || mail.contains("Site"), "{mail}");
        // Held: auto-pay leaves it owed though the balance now holds enough.
        let txn = ctx.db.begin().await.unwrap();
        let id = number(&ctx, "SELECT organization_id FROM projects").await;
        billing::settle(&txn, id).await.unwrap();
        txn.commit().await.unwrap();
        assert_eq!(audits(&ctx, "balance_deducted").await, 2);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn the_project_payment_made_with_the_money_goes_first() {
    let (url, _) = stand_in(Mode::Answers).await;
    with_razorpay(&url, |server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (mut client, organization) = customer(&server, "client@example.org").await;
        let site = project(&server, &mut owner, &organization, "Site", "INR", 1_000_000).await;
        let design = instalment(&server, &mut owner, &site, "Design", 100_000, None).await;
        let cost = with_tax(&ctx, 100_000).await;
        let key = Uuid::new_v4();
        let order =
            ok(pay_project(&server, &mut client, &organization, &site, key, cost, None).await);
        assert_eq!(capture(&server, "pay_Proj1", &order).await, 200);
        // Later the balance pays another project's bill with other money.
        let shop = project(&server, &mut owner, &organization, "Shop", "INR", 1_000_000).await;
        let today = day(&ctx, 0).await;
        let hosting = instalment(&server, &mut owner, &shop, "Setup", 50_000, Some(&today)).await;
        credit(
            &server,
            &ctx,
            &mut owner,
            &organization,
            with_tax(&ctx, 50_000).await,
        )
        .await;
        assert_eq!(balance(&ctx, &organization, "INR").await, 0);

        let order_id = order["order"].as_str().unwrap();
        deliver(
            &server,
            &refund("rfnd_Fake1", "pay_Proj1", order_id, 10_000),
        )
        .await;
        let card = cards(&server, &mut owner).await[0].clone();
        let seen = preview(&server, &mut owner, &card).await;
        assert_eq!(seen["bills"].as_array().unwrap().len(), 1);
        assert_eq!(seen["bills"][0]["subject"], "Site: Design");
        ok(take_back(&server, &ctx, &mut owner, &card).await);
        assert_eq!(balance(&ctx, &organization, "INR").await, cost - 10_000);
        assert_eq!(
            covered(&detail(&server, &mut owner, &site).await, &design),
            0
        );
        assert_eq!(
            covered(&detail(&server, &mut owner, &shop).await, &hosting),
            50_000
        );
        assert_eq!(count(&ctx, "project_payments").await, 3);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn money_staff_already_took_out_is_not_taken_twice() {
    let (url, _) = stand_in(Mode::Answers).await;
    with_razorpay(&url, |server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (_, organization) = paid(&server, 50_000).await;
        ok(change_balance(
            &server,
            &ctx,
            &mut owner,
            &organization,
            "refund",
            "INR",
            40_000,
        )
        .await);
        // New money does not make up for it.
        credit(&server, &ctx, &mut owner, &organization, 90_000).await;
        let event = refund("rfnd_Fake1", "pay_Fake1", "order_Fake1", 50_000);
        deliver(&server, &event).await;
        let card = cards(&server, &mut owner).await[0].clone();
        let seen = preview(&server, &mut owner, &card).await;
        assert!(seen.get("after").is_none());
        assert_eq!(seen["staffTook"]["amount"], 40_000);
        take_back(&server, &ctx, &mut owner, &card)
            .await
            .refused(409, "insufficient_balance");

        let path = act(&card, "close");
        let code = fresh_code(&ctx).await;
        for reason in ["", "  ", "no"] {
            owner
                .post(&server, &path, json!({ "reason": reason, "code": code }))
                .await
                .refused(400, "invalid_request");
        }
        owner
            .post(
                &server,
                &path,
                json!({ "reason": "Settled", "code": "000000" }),
            )
            .await
            .refused(400, "invalid_code");
        ok(close(&server, &ctx, &mut owner, &card).await);
        assert_eq!(balance(&ctx, &organization, "INR").await, 100_000);
        assert_eq!(audits(&ctx, "gateway_reversal_closed").await, 1);
        let done = &cards(&server, &mut owner).await[0];
        assert_eq!(done["status"], "closed");
        assert_eq!(done["note"], "Settled with the client");
        assert!(done.get("taken").is_none());
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_dispute_waits_until_it_is_lost_and_goes_when_it_is_won() {
    let (url, _) = stand_in(Mode::Answers).await;
    with_razorpay(&url, |server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (mut client, organization) = paid(&server, 50_000).await;

        deliver(
            &server,
            &dispute("created", "disp_Fake1", "pay_Fake1", 30_000),
        )
        .await;
        let card = cards(&server, &mut owner).await[0].clone();
        assert_eq!(
            (&card["kind"], &card["status"]),
            (&json!("dispute"), &json!("open"))
        );
        assert_eq!(
            attention(&server, &mut owner).await,
            0,
            "nothing to decide yet"
        );
        owner
            .get(&server, &act(&card, "preview"))
            .await
            .refused(409, "dispute_open");
        close(&server, &ctx, &mut owner, &card)
            .await
            .refused(409, "dispute_open");

        // Lost, with its final amount; a late opening event does not open it again.
        deliver(&server, &dispute("lost", "disp_Fake1", "pay_Fake1", 25_000)).await;
        deliver(
            &server,
            &dispute("created", "disp_Fake1", "pay_Fake1", 30_000),
        )
        .await;
        let list = cards(&server, &mut owner).await;
        assert_eq!(list.len(), 1);
        assert_eq!(
            (&list[0]["status"], &list[0]["amount"]),
            (&json!("waiting"), &json!(25_000))
        );
        assert_eq!(attention(&server, &mut owner).await, 1);
        ok(take_back(&server, &ctx, &mut owner, &list[0]).await);
        assert_eq!(balance(&ctx, &organization, "INR").await, 25_000);
        let wallet = ok(client.get(&server, &org(&organization, "balance")).await);
        assert_eq!(wallet["entries"][0]["kind"], "dispute");
        // Decided is final, whatever comes later.
        deliver(&server, &dispute("won", "disp_Fake1", "pay_Fake1", 25_000)).await;
        assert_eq!(cards(&server, &mut owner).await[0]["status"], "taken");

        // Won: gone, also when its events come out of order.
        deliver(&server, &dispute("won", "disp_Fake2", "pay_Fake1", 10_000)).await;
        deliver(
            &server,
            &dispute("created", "disp_Fake2", "pay_Fake1", 10_000),
        )
        .await;
        deliver(
            &server,
            &dispute("created", "disp_Fake3", "pay_Fake1", 10_000),
        )
        .await;
        assert_eq!(cards(&server, &mut owner).await.len(), 2);
        deliver(&server, &dispute("won", "disp_Fake3", "pay_Fake1", 10_000)).await;
        let list = cards(&server, &mut owner).await;
        assert_eq!(list.len(), 1);
        assert_eq!(list[0]["reference"], "disp_Fake1");
        assert_eq!(attention(&server, &mut owner).await, 0);
        assert_eq!(balance(&ctx, &organization, "INR").await, 25_000);
        let settings = ok(owner.get(&server, &admin("settings/payments")).await);
        assert!(settings["razorpay"]["events"]
            .as_array()
            .unwrap()
            .contains(&json!("payment.dispute.won")));
    })
    .await;
}

#[tokio::test]
#[serial]
async fn money_that_never_reached_a_balance_makes_no_card() {
    let (url, _) = stand_in(Mode::Answers).await;
    with_razorpay(&url, |server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (_, organization) = paid_twice(&server).await;
        // Refunded before staff add the payment: they add only the rest of it.
        deliver(
            &server,
            &refund("rfnd_Early1", "pay_Fake2", "order_Fake1", 20_000),
        )
        .await;
        assert_eq!(cards(&server, &mut owner).await, Vec::<Value>::new());
        let hidden = number(&ctx, "SELECT count(*) FROM gateway_reversals").await;
        assert_eq!(hidden, 1);
        let item = ok(owner
            .get(&server, &admin("gateway-payments/uncredited"))
            .await)[0]
            .clone();
        assert_eq!(item["refunded"], 20_000);
        let path = format!("gateway-payments/{}/credit", item["pid"].as_str().unwrap());
        let code = fresh_code(&ctx).await;
        ok(owner
            .post(&server, &admin(&path), json!({ "code": code }))
            .await);
        assert_eq!(balance(&ctx, &organization, "INR").await, 80_000);
        assert_eq!(cards(&server, &mut owner).await, Vec::<Value>::new());
        assert_eq!(attention(&server, &mut owner).await, 0);

        // A refund after that is of money in the balance: at most what was added.
        deliver(
            &server,
            &refund("rfnd_Later1", "pay_Fake2", "order_Fake1", 50_000),
        )
        .await;
        let list = cards(&server, &mut owner).await;
        assert_eq!((list.len(), &list[0]["added"]), (1, &json!(30_000)));
        assert_eq!(preview(&server, &mut owner, &list[0]).await["take"], 30_000);

        // The table is filled from the audit log with the same rows, a dispute's events as one.
        for (what, id, amount) in [
            ("created", "disp_Fake1", 10_000),
            ("created", "disp_Fake2", 12_000),
            ("lost", "disp_Fake2", 11_000),
        ] {
            deliver(&server, &dispute(what, id, "pay_Fake1", amount)).await;
        }
        let rows = "SELECT count(*) FROM gateway_reversals WHERE \
            (reference, kind, payment, status, amount) IN ( \
             ('rfnd_Early1', 'refund', 'pay_Fake2', 'never_added', 20000), \
             ('rfnd_Later1', 'refund', 'pay_Fake2', 'waiting', 50000), \
             ('disp_Fake1', 'dispute', 'pay_Fake1', 'open', 10000), \
             ('disp_Fake2', 'dispute', 'pay_Fake1', 'waiting', 11000))";
        assert_eq!(number(&ctx, rows).await, 4);
        let migrations = Migrator::migrations();
        let at = migrations
            .iter()
            .position(|step| step.name() == "m20261224_000204_gateway_reversals")
            .unwrap();
        let steps = u32::try_from(migrations.len() - at).unwrap();
        Migrator::down(&ctx.db, Some(steps)).await.unwrap();
        Migrator::up(&ctx.db, None).await.unwrap();
        assert_eq!(number(&ctx, rows).await, 4);
        assert_eq!(count(&ctx, "gateway_reversals").await, 4);

        // An event whose audit row an older version wrote alone still gets its row.
        ctx.db
            .execute_unprepared(
                "ALTER TABLE gateway_reversals DISABLE TRIGGER gateway_reversals_no_delete; \
                 DELETE FROM gateway_reversals WHERE reference = 'rfnd_Later1'; \
                 ALTER TABLE gateway_reversals ENABLE TRIGGER gateway_reversals_no_delete",
            )
            .await
            .unwrap();
        assert_eq!(number(&ctx, rows).await, 3);
        let again = refund("rfnd_Later1", "pay_Fake2", "order_Fake1", 50_000);
        deliver(&server, &again).await;
        assert_eq!(number(&ctx, rows).await, 4);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_refund_that_comes_before_its_payment_waits_for_it() {
    let (url, _) = stand_in(Mode::Answers).await;
    with_razorpay(&url, |server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (mut client, organization) = customer(&server, "client@example.org").await;
        ok(open(&server, &mut client, &organization, Uuid::new_v4(), 50_000).await);
        deliver(
            &server,
            &refund("rfnd_Fake1", "pay_Fake1", "order_Fake1", 50_000),
        )
        .await;
        assert_eq!(cards(&server, &mut owner).await, Vec::<Value>::new());
        assert_eq!(attention(&server, &mut owner).await, 0);
        let pid = "SELECT pid::text AS number FROM gateway_reversals";
        let row = ctx
            .db
            .query_one_raw(sea_orm::Statement::from_string(
                ctx.db.get_database_backend(),
                pid,
            ))
            .await
            .unwrap()
            .unwrap();
        let hidden = json!({ "pid": row.try_get::<String>("", "number").unwrap() });
        owner
            .get(&server, &act(&hidden, "preview"))
            .await
            .refused(404, "not_found");

        take(&server, "pay_Fake1", "order_Fake1", 50_000).await;
        let card = cards(&server, &mut owner).await[0].clone();
        assert_eq!(attention(&server, &mut owner).await, 1);

        // Two at once: the second waits for the first and finds it decided.
        let id = Uuid::parse_str(card["pid"].as_str().unwrap()).unwrap();
        let press = || async {
            let txn = ctx.db.begin().await?;
            Box::pin(reversals::take_back(&txn, Actor::default(), id, None)).await?;
            txn.commit().await?;
            Ok::<_, loco_rs::Error>(())
        };
        let (one, two) = tokio::join!(press(), press());
        assert_ne!(one.is_ok(), two.is_ok());
        assert_eq!(balance(&ctx, &organization, "INR").await, 0);
        assert_eq!(audits(&ctx, "gateway_reversal_taken_back").await, 1);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn staff_taking_out_other_money_does_not_stop_it_but_is_pointed_out() {
    let (url, _) = stand_in(Mode::Answers).await;
    with_razorpay(&url, |server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (mut client, organization) = customer(&server, "client@example.org").await;
        let site = project(&server, &mut owner, &organization, "Site", "INR", 1_000_000).await;
        instalment(&server, &mut owner, &site, "Design", 100_000, None).await;
        let cost = with_tax(&ctx, 100_000).await;
        let key = Uuid::new_v4();
        let order =
            ok(pay_project(&server, &mut client, &organization, &site, key, cost, None).await);
        assert_eq!(capture(&server, "pay_Proj1", &order).await, 200);
        // The money sits in the project's payment; staff correct something else meanwhile.
        credit(&server, &ctx, &mut owner, &organization, 200).await;
        credit(&server, &ctx, &mut owner, &organization, -200).await;
        assert_eq!(balance(&ctx, &organization, "INR").await, 0);

        deliver(&server, &dispute("lost", "disp_Fake1", "pay_Proj1", cost)).await;
        let card = cards(&server, &mut owner).await[0].clone();
        let seen = preview(&server, &mut owner, &card).await;
        assert_eq!((&seen["take"], &seen["after"]), (&json!(cost), &json!(0)));
        assert_eq!(seen["staffTook"]["amount"], 200);

        // Once that payment is reversed the money is in the balance, and staff take it out.
        let payments = detail(&server, &mut owner, &site).await["payments"].clone();
        let pid = payments[0]["pid"].as_str().unwrap();
        let path = admin(&format!("projects/{site}/payments/{pid}/reversal"));
        let body = json!({ "reason": "Wrong project", "code": fresh_code(&ctx).await });
        ok(owner.post_once(&server, &path, Uuid::new_v4(), body).await);
        credit(&server, &ctx, &mut owner, &organization, -500).await;
        credit(&server, &ctx, &mut owner, &organization, 500).await;
        assert_eq!(balance(&ctx, &organization, "INR").await, cost);
        let seen = preview(&server, &mut owner, &card).await;
        assert!(seen.get("after").is_none());
        assert_eq!(seen["staffTook"]["amount"], 700);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_bill_of_a_refunded_order_is_not_owed_again() {
    let (url, _) = stand_in(Mode::Answers).await;
    with_razorpay(&url, |server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (_, organization) = paid(&server, 200_000).await;
        let site = project(&server, &mut owner, &organization, "Order", "INR", 100_000).await;
        let today = day(&ctx, 0).await;
        instalment(&server, &mut owner, &site, "Kit", 100_000, Some(&today)).await;
        assert_eq!(
            balance(&ctx, &organization, "INR").await,
            200_000 - with_tax(&ctx, 100_000).await
        );
        ctx.db
            .execute_unprepared(
                "INSERT INTO store_orders (number, organization_id, project_id, instalment_id, \
                 currency, subtotal, status, request_key, by_user_pid) \
                 SELECT 'SO-00001', p.organization_id, p.id, i.id, 'INR', 100000, 'refunded', \
                 gen_random_uuid(), gen_random_uuid() \
                 FROM projects p JOIN instalments i ON i.project_id = p.id",
            )
            .await
            .unwrap();
        let event = refund("rfnd_Fake1", "pay_Fake1", "order_Fake1", 200_000);
        deliver(&server, &event).await;
        let card = cards(&server, &mut owner).await[0].clone();
        let seen = preview(&server, &mut owner, &card).await;
        assert_eq!(seen["bills"].as_array().unwrap().len(), 1);
        assert_eq!(seen["bills"][0]["owed"], false);
        ok(take_back(&server, &ctx, &mut owner, &card).await);
        assert_eq!(balance(&ctx, &organization, "INR").await, 0);
        let books = detail(&server, &mut owner, &site).await;
        assert_eq!(books["instalments"], json!([]));
    })
    .await;
}
