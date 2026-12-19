use arknox_api::app::App;
use loco_rs::testing::prelude::*;
use serde_json::{json, Value};
use serial_test::serial;
use uuid::Uuid;

use super::support::{
    admin, audits, cash, count, customer, day, detail, instalment, line, number, ok, owner,
    project, record, staff,
};
use crate::requests::admin::support::environment;
use arknox_api::staff_access::Role;

#[tokio::test]
#[serial]
async fn a_project_is_created_with_a_new_client_an_advance_and_a_schedule() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut finance = staff(&server, &ctx, "money@example.org", Role::Finance).await;
        let key = Uuid::new_v4();
        let tomorrow = day(&ctx, 1).await;
        let body = json!({
            "client": { "name": "Meher Works", "email": " Meher@Example.org " },
            "name": "Booking app",
            "currency": "INR",
            "amount": 9_000_000,
            "advance": { "amount": 3_000_000, "method": "upi", "title": "Advance", "reference": "ab 12-cd" },
            "instalments": [{ "title": "Design", "amount": 2_000_000, "due": tomorrow }, { "title": "Launch", "amount": 1_000_000 }],
        });
        let path = admin("projects");
        let created = ok(finance.post_once(&server, &path, key, body.clone()).await);
        let again = ok(finance.post_once(&server, &path, key, body.clone()).await);
        assert_eq!(created, again);
        for (field, value) in [("amount", json!(9_000_001)), ("currency", json!("USD"))] {
            let mut changed = body.clone();
            changed[field] = value;
            finance
                .post_once(&server, &path, key, changed)
                .await
                .refused(409, "idempotency_mismatch");
        }
        assert_eq!(count(&ctx, "projects").await, 1);
        assert_eq!(audits(&ctx, "project_created").await, 1);
        assert_eq!(audits(&ctx, "payment_recorded").await, 1);

        let pid = created["pid"].as_str().unwrap();
        let project = detail(&server, &mut finance, pid).await;
        assert_eq!(project["agreedAmount"], 9_000_000);
        assert_eq!(project["taxRate"], 1800);
        assert_eq!(project["status"], "ongoing");
        assert_eq!(project["createdBy"], "Test Person");
        assert_eq!(project["client"]["email"], "meher@example.org");
        assert_eq!(project["client"]["customer"], false);
        assert_eq!(project["instalments"].as_array().unwrap().len(), 3);
        let payment = &project["payments"][0];
        assert_eq!(payment["amount"], 3_000_000);
        assert_eq!(payment["tax"], 540_000);
        assert_eq!(payment["method"], "upi");
        assert_eq!(payment["reference"], "ab 12-cd");
        assert!(payment["number"].as_str().unwrap().starts_with("PAY-"));
        assert_eq!(payment["date"], day(&ctx, 0).await.as_str());
        assert_eq!(project["messages"][0]["kind"], "payment_received");
        assert_eq!(project["messages"][0]["channel"], "notification");
        assert_eq!(project["messages"][0]["to"], "meher@example.org");

        let duplicate = json!({
            "client": { "name": "Other", "email": "meher@example.org" },
            "name": "Second", "currency": "INR", "amount": 100,
        });
        finance
            .post_once(&server, &path, Uuid::new_v4(), duplicate)
            .await
            .refused(409, "client_exists");

        let reused = json!({
            "client": { "name": "Third", "email": "third@example.org" },
            "name": "Second", "currency": "INR", "amount": 100,
            "advance": { "amount": 50, "method": "cheque", "title": "Advance", "reference": "AB12CD" },
        });
        finance
            .post_once(&server, &path, Uuid::new_v4(), reused)
            .await
            .refused(409, "reference_used");
        assert_eq!(count(&ctx, "projects").await, 1);
        assert_eq!(
            number(&ctx, "SELECT count(*) FROM organizations WHERE billing_email IS NOT NULL").await,
            1
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_project_that_cannot_be_right_is_refused() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (_, client) = customer(&server, "client@example.org").await;
        let good = json!({ "client": { "pid": client }, "name": "Site", "currency": "INR", "amount": 100 });
        let cases: [(&str, Value, u16, &str); 11] = [
            ("name", json!("x"), 400, "invalid_name"),
            ("amount", json!(0), 400, "invalid_amount"),
            ("amount", json!(10_000_000_000_001_i64), 400, "invalid_amount"),
            ("currency", json!("BTC"), 400, "invalid_currency"),
            ("instalments", json!([{ "title": "A", "amount": 60 }, { "title": "B", "amount": 41 }]), 409, "over_unscheduled"),
            ("instalments", json!([{ "title": "A", "amount": 0 }]), 400, "invalid_amount"),
            ("advance", json!({ "amount": 101, "method": "cash", "title": "A" }), 409, "over_unscheduled"),
            ("advance", json!({ "amount": 10, "method": "upi", "title": "A" }), 400, "reference_required"),
            ("advance", json!({ "amount": 10, "method": "balance", "title": "A" }), 400, "invalid_request"),
            ("client", json!({ "pid": Uuid::new_v4() }), 404, "not_found"),
            ("client", json!({ "name": "New", "email": "client@example.org" }), 409, "client_exists"),
        ];
        for (field, value, status, code) in cases {
            let mut body = good.clone();
            body[field] = value;
            owner
                .post_once(&server, &admin("projects"), Uuid::new_v4(), body)
                .await
                .refused(status, code);
        }
        owner
            .post(&server, &admin("projects"), good)
            .await
            .refused(400, "invalid_request");
        for table in ["projects", "instalments", "project_payments"] {
            assert_eq!(count(&ctx, table).await, 0, "{table}");
        }
        assert_eq!(audits(&ctx, "project_created").await, 0);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn projects_are_listed_sorted_and_searched_by_status() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (_, client) = customer(&server, "client@example.org").await;
        let small = project(&server, &mut owner, &client, "Alpha", "INR", 100).await;
        let large = project(&server, &mut owner, &client, "Beta 50%", "INR", 900).await;
        let held = project(&server, &mut owner, &client, "Gamma", "INR", 500).await;
        let due = day(&ctx, -1).await;
        instalment(&server, &mut owner, &large, "First", 300, Some(&due)).await;
        ok(owner
            .post(
                &server,
                &admin(&format!("projects/{held}/status")),
                json!({ "status": "on_hold" }),
            )
            .await);

        let base = "projects?status=ongoing&search=&sort=total&descending=true&page=1&pageSize=1";
        let page = ok(owner.get(&server, &admin(base)).await);
        assert_eq!(page["total"], 2);
        assert_eq!(
            page["counts"],
            json!({ "ongoing": 2, "on_hold": 1, "completed": 0 })
        );
        assert_eq!(page["items"].as_array().unwrap().len(), 1);
        assert_eq!(page["items"][0]["pid"], large.as_str());
        assert_eq!(page["items"][0]["client"], "Asha Studio");
        assert_eq!(page["items"][0]["pending"], 900);
        assert_eq!(page["items"][0]["overdue"], 300);
        assert_eq!(page["items"][0]["nextDue"], due.as_str());
        let today = day(&ctx, 0).await;
        instalment(&server, &mut owner, &large, "Second", 200, Some(&today)).await;
        let opened = ok(owner
            .get(&server, &admin(&format!("projects/{large}")))
            .await);
        let late = |title: &str| line(&opened["instalments"], "title", title)["overdue"].clone();
        assert_eq!((late("First"), late("Second")), (json!(true), json!(false)));

        let by_due = ok(owner
            .get(
                &server,
                &admin("projects?status=ongoing&sort=nextDue&descending=true&pageSize=100"),
            )
            .await);
        assert_eq!(by_due["items"][0]["pid"], large.as_str());
        assert_eq!(by_due["items"][1]["pid"], small.as_str());
        let searched = ok(owner
            .get(&server, &admin("projects?status=ongoing&search=a%2050%25"))
            .await);
        assert_eq!(searched["total"], 1);
        let none = ok(owner
            .get(&server, &admin("projects?status=ongoing&search=%25%25"))
            .await);
        assert_eq!(none["total"], 0);
        for bad in [
            "projects?status=gone",
            "projects?pageSize=101",
            "projects?page=0",
            "projects?sort=id",
        ] {
            owner
                .get(&server, &admin(bad))
                .await
                .refused(400, "invalid_request");
        }

        ok(owner
            .patch(
                &server,
                &admin(&format!("projects/{small}")),
                json!({ "name": " Alpha site ", "description": "Two pages" }),
            )
            .await);
        owner
            .patch(
                &server,
                &admin(&format!("projects/{small}")),
                json!({ "name": " ", "description": "" }),
            )
            .await
            .refused(400, "invalid_name");
        let small = detail(&server, &mut owner, &small).await;
        assert_eq!(small["name"], "Alpha site");
        assert_eq!(small["description"], "Two pages");
        assert_eq!(audits(&ctx, "project_updated").await, 1);
        assert_eq!(audits(&ctx, "project_status_changed").await, 1);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn the_total_cannot_go_below_what_is_paid_or_scheduled() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (_, client) = customer(&server, "client@example.org").await;
        let pid = project(&server, &mut owner, &client, "Site", "INR", 1_000).await;
        let paid = instalment(&server, &mut owner, &pid, "Paid", 400, None).await;
        instalment(&server, &mut owner, &pid, "Later", 300, None).await;
        ok(record(&server, &mut owner, &pid, cash(&ctx, &paid, 400).await).await);

        let path = admin(&format!("projects/{pid}/amount-changes"));
        let change = |delta: i64| json!({ "delta": delta, "reason": "Scope changed" });
        for (delta, status, code) in [
            (-601, 409, "below_paid"),
            (-301, 409, "below_scheduled"),
            (-1_000, 400, "invalid_amount"),
            (0, 400, "invalid_amount"),
            (10_000_000_000_000, 400, "invalid_amount"),
        ] {
            owner
                .post_once(&server, &path, Uuid::new_v4(), change(delta))
                .await
                .refused(status, code);
        }
        owner
            .post_once(&server, &path, Uuid::new_v4(), json!({ "delta": 1, "reason": "x" }))
            .await
            .refused(400, "invalid_request");

        let key = Uuid::new_v4();
        ok(owner.post_once(&server, &path, key, change(-300)).await);
        ok(owner.post_once(&server, &path, key, change(-300)).await);
        owner
            .post_once(&server, &path, key, change(-299))
            .await
            .refused(409, "idempotency_mismatch");
        let project = detail(&server, &mut owner, &pid).await;
        assert_eq!(project["agreedAmount"], 1_000);
        assert_eq!(project["changes"].as_array().unwrap().len(), 1);
        assert_eq!(project["changes"][0]["delta"], -300);
        assert_eq!(project["changes"][0]["by"], "Test Person");
        assert_eq!(audits(&ctx, "amount_changed").await, 1);
        assert_eq!(
            number(&ctx, "SELECT count(*) FROM project_notices WHERE kind = 'amount_changed' AND from_amount = 1000 AND to_amount = 700").await,
            1
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn only_what_is_unpaid_can_be_edited_split_or_removed() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (_, client) = customer(&server, "client@example.org").await;
        let pid = project(&server, &mut owner, &client, "Site", "INR", 1_000).await;
        let paid = instalment(&server, &mut owner, &pid, "Paid", 200, None).await;
        let part = instalment(&server, &mut owner, &pid, "Part", 500, None).await;
        ok(record(&server, &mut owner, &pid, cash(&ctx, &paid, 200).await).await);
        ok(record(&server, &mut owner, &pid, cash(&ctx, &part, 100).await).await);
        let at = |rest: &str| admin(&format!("projects/{pid}/instalments/{rest}"));
        let terms = |amount: i64| json!({ "title": "Renamed", "amount": amount });

        owner
            .put(&server, &at(&paid), terms(300))
            .await
            .refused(409, "already_paid");
        owner
            .post_once(
                &server,
                &at(&format!("{paid}/split")),
                Uuid::new_v4(),
                terms(50),
            )
            .await
            .refused(409, "already_paid");
        owner
            .delete(&server, &at(&paid))
            .await
            .refused(409, "already_paid");
        owner
            .put(&server, &at(&part), terms(99))
            .await
            .refused(409, "below_paid");
        owner
            .put(&server, &at(&part), terms(801))
            .await
            .refused(409, "over_unscheduled");
        owner
            .put(&server, &at(&part), terms(0))
            .await
            .refused(400, "invalid_amount");
        owner
            .delete(&server, &at(&part))
            .await
            .refused(409, "below_paid");
        owner
            .post_once(
                &server,
                &at(&format!("{part}/split")),
                Uuid::new_v4(),
                terms(401),
            )
            .await
            .refused(409, "below_paid");
        owner
            .post_once(
                &server,
                &at(&format!("{part}/split")),
                Uuid::new_v4(),
                terms(500),
            )
            .await
            .refused(400, "invalid_amount");
        owner
            .post_once(
                &server,
                &admin(&format!("projects/{pid}/instalments")),
                Uuid::new_v4(),
                terms(301),
            )
            .await
            .refused(409, "over_unscheduled");

        let key = Uuid::new_v4();
        ok(owner
            .post_once(&server, &at(&format!("{part}/split")), key, terms(150))
            .await);
        ok(owner
            .post_once(&server, &at(&format!("{part}/split")), key, terms(150))
            .await);
        owner
            .post_once(&server, &at(&format!("{part}/split")), key, terms(151))
            .await
            .refused(409, "idempotency_mismatch");
        let project_detail = detail(&server, &mut owner, &pid).await;
        let items = &project_detail["instalments"];
        assert_eq!(items.as_array().unwrap().len(), 3);
        assert_eq!(line(items, "pid", &part)["amount"], 350);
        assert_eq!(line(items, "title", "Renamed")["amount"], 150);

        let spare = line(items, "title", "Renamed")["pid"]
            .as_str()
            .unwrap()
            .to_owned();
        ok(owner
            .put(
                &server,
                &at(&spare),
                json!({ "title": "Spare", "amount": 450, "due": day(&ctx, 3).await }),
            )
            .await);
        ok(owner.delete(&server, &at(&spare)).await);
        owner
            .delete(&server, &at(&spare))
            .await
            .refused(404, "not_found");
        let after = detail(&server, &mut owner, &pid).await;
        assert_eq!(after["instalments"].as_array().unwrap().len(), 2);

        let other = project(&server, &mut owner, &client, "Other", "INR", 1_000).await;
        owner
            .put(
                &server,
                &admin(&format!("projects/{other}/instalments/{part}")),
                terms(10),
            )
            .await
            .refused(404, "not_found");
        record(&server, &mut owner, &other, cash(&ctx, &part, 10).await)
            .await
            .refused(404, "not_found");
        assert_eq!(audits(&ctx, "instalments_changed").await, 5);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_reduction_and_a_new_instalment_never_leave_the_schedule_above_the_total() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let mut other = staff(&server, &ctx, "money@example.org", Role::Finance).await;
        let (_, client) = customer(&server, "client@example.org").await;
        for round in 0..5 {
            let pid = project(
                &server,
                &mut owner,
                &client,
                &format!("Site {round}"),
                "INR",
                1_000,
            )
            .await;
            let changes_path = admin(&format!("projects/{pid}/amount-changes"));
            let instalments_path = admin(&format!("projects/{pid}/instalments"));
            let (less, more) = tokio::join!(
                owner.post_once(
                    &server,
                    &changes_path,
                    Uuid::new_v4(),
                    json!({ "delta": -600, "reason": "Smaller" })
                ),
                other.post_once(
                    &server,
                    &instalments_path,
                    Uuid::new_v4(),
                    json!({ "title": "Big", "amount": 700 })
                ),
            );
            assert_eq!(
                usize::from(less.status == 200) + usize::from(more.status == 200),
                1,
                "{} {}",
                less.body,
                more.body
            );
            let project = detail(&server, &mut owner, &pid).await;
            let total = 1_000
                + project["changes"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|c| c["delta"].as_i64().unwrap())
                    .sum::<i64>();
            let scheduled: i64 = project["instalments"]
                .as_array()
                .unwrap()
                .iter()
                .map(|i| i["amount"].as_i64().unwrap())
                .sum();
            assert!(scheduled <= total);
        }
    })
    .await;
}

#[tokio::test]
#[serial]
async fn the_tax_setting_changes_new_projects_only() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let mut finance = staff(&server, &ctx, "money@example.org", Role::Finance).await;
        let (_, client) = customer(&server, "client@example.org").await;
        let old = project(&server, &mut owner, &client, "Old", "INR", 1_000).await;
        let due = instalment(&server, &mut owner, &old, "A", 500, None).await;

        assert_eq!(
            ok(owner.get(&server, &admin("settings/tax")).await),
            json!({ "taxRate": 1800 })
        );
        for bad in [-1, 10_001] {
            owner
                .put(&server, &admin("settings/tax"), json!({ "rate": bad }))
                .await
                .refused(400, "invalid_amount");
        }
        ok(owner
            .put(&server, &admin("settings/tax"), json!({ "rate": 500 }))
            .await);
        finance
            .get(&server, &admin("settings/tax"))
            .await
            .refused(404, "not_found");
        finance
            .put(&server, &admin("settings/tax"), json!({ "rate": 0 }))
            .await
            .refused(404, "not_found");
        assert_eq!(audits(&ctx, "settings_updated").await, 1);

        ok(record(&server, &mut owner, &old, cash(&ctx, &due, 500).await).await);
        let old = detail(&server, &mut owner, &old).await;
        assert_eq!(old["taxRate"], 1800);
        assert_eq!(old["payments"][0]["tax"], 90);
        let new = project(&server, &mut owner, &client, "New", "INR", 1_000).await;
        assert_eq!(detail(&server, &mut owner, &new).await["taxRate"], 500);
    })
    .await;
}
