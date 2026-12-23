//! Monthly services, such as the SEO service (`seo-service.md`).

use arknox_api::{app::App, billing::services};
use loco_rs::{app::AppContext, testing::prelude::*, TestServer};
use sea_orm::ConnectionTrait;
use serde_json::{json, Value};
use serial_test::serial;
use uuid::Uuid;

use super::support::{
    admin, audits, cash, credit, customer, day, fresh_code, line, number, ok, org, owner, record,
    set_auto_pay,
};
use crate::requests::{
    admin::support::{environment, Browser},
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

async fn sql(ctx: &AppContext, statement: &str) {
    ctx.db.execute_unprepared(statement).await.unwrap();
}

/// The day of the month of `offset` days from today, capped at 28.
async fn day_of_month(ctx: &AppContext, offset: i64) -> i64 {
    let day = day(ctx, offset).await;
    day[8..10].parse::<i64>().unwrap().min(28)
}

async fn new_service(
    server: &TestServer,
    staff: &mut Browser,
    client: &str,
    starts_on: &str,
    billing_day: i64,
) -> Value {
    staff
        .post_once(
            server,
            &admin("services"),
            Uuid::new_v4(),
            json!({
                "clientPid": client,
                "name": "Monthly SEO",
                "currency": "INR",
                "monthlyAmount": 1_000_000,
                "startsOn": starts_on,
                "billingDay": billing_day,
            }),
        )
        .await
        .ok()
}

async fn detail(server: &TestServer, staff: &mut Browser, pid: &str) -> Value {
    ok(staff.get(server, &admin(&format!("services/{pid}"))).await)
}

async fn bills(ctx: &AppContext) -> i64 {
    number(ctx, "SELECT count(*) FROM service_bills").await
}

#[tokio::test]
#[serial]
async fn a_service_bills_once_a_month_and_mails_a_pay_link() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (mut client, organization) = customer(&server, CLIENT).await;
        verify(&ctx, CLIENT).await;
        // Billed today: started today on today's day of the month.
        let today = day(&ctx, 0).await;
        let billing_day = day_of_month(&ctx, 0).await;
        let before = sent(&ctx);
        let created = new_service(&server, &mut owner, &organization, &today, billing_day).await;
        let pid = created["pid"].as_str().unwrap().to_owned();
        let service = detail(&server, &mut owner, &pid).await;
        if billing_day == day(&ctx, 0).await[8..10].parse::<i64>().unwrap() {
            assert_eq!(service["bills"].as_array().unwrap().len(), 1, "{service}");
            let bill = &service["bills"][0];
            assert_eq!(bill["status"], "open");
            assert_eq!(bill["amount"], 1_000_000);
            assert_eq!(bill["gross"], 1_180_000);
            assert_eq!(service["owed"], 1_180_000);
            assert_eq!(service["status"], "active");
            assert!(service["projectPid"].is_string());

            let mails = mail_texts(&ctx, before);
            let mail = mails
                .iter()
                .find(|mail| mail.contains("bill for Monthly SEO"))
                .unwrap_or_else(|| panic!("{mails:?}"));
            assert!(mail.contains("₹11,800.00"), "{mail}");
            let project = service["projectPid"].as_str().unwrap();
            assert!(
                mail.contains(&format!("/o/{organization}/projects/{project}")),
                "{mail}"
            );

            // The daily job and a repeat change nothing for this month.
            assert_eq!(services::bill_all(&ctx.db).await.unwrap(), 0);
            assert_eq!(services::bill_all(&ctx.db).await.unwrap(), 0);
            assert_eq!(bills(&ctx).await, 1);
            assert_eq!(audits(&ctx, "service_billed").await, 1);

            // The bill's title keeps its month without a language; the API gives the month
            // so the apps write it out for the reader.
            let month = &today[..7];
            let projects = ok(client.get(&server, &org(&organization, "projects")).await);
            let instalment = &projects[0]["instalments"][0];
            assert_eq!(instalment["title"], format!("Monthly SEO {month}"));
            assert_eq!(instalment["period"], month);
            let books = ok(owner
                .get(&server, &admin(&format!("projects/{project}")))
                .await);
            assert_eq!(books["instalments"][0]["period"], month);

            // The client sees the service and its open bill.
            let seen = ok(client.get(&server, &org(&organization, "services")).await);
            assert_eq!(seen[0]["bills"][0]["status"], "open");
            assert_eq!(seen[0]["by"], "");
            let notices = ok(client
                .get(&server, &org(&organization, "notifications"))
                .await);
            assert!(
                notices
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|notice| notice["kind"] == "serviceBill"),
                "{notices}"
            );
        }
    })
    .await;
}

#[tokio::test]
#[serial]
async fn missed_months_are_billed_each_once() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (_client, organization) = customer(&server, CLIENT).await;
        let later = day(&ctx, 40).await;
        let created = new_service(&server, &mut owner, &organization, &later, 5).await;
        let pid = created["pid"].as_str().unwrap().to_owned();
        assert_eq!(bills(&ctx).await, 0);
        // As if the job had not run for three months.
        sql(
            &ctx,
            &format!(
                "UPDATE recurring_services SET next_bill_on = \
                 date_trunc('month', (SELECT (now() AT TIME ZONE time_zone)::date FROM billing_settings) \
                 - interval '3 months')::date + 4 WHERE pid = '{pid}'"
            ),
        )
        .await;
        assert_eq!(services::bill_all(&ctx.db).await.unwrap(), 0);
        let made = bills(&ctx).await;
        assert!((3..=4).contains(&made), "{made}");
        assert_eq!(
            number(&ctx, "SELECT count(DISTINCT period) FROM service_bills").await,
            made
        );
        assert_eq!(services::bill_all(&ctx.db).await.unwrap(), 0);
        assert_eq!(bills(&ctx).await, made);
        let service = detail(&server, &mut owner, &pid).await;
        let next = service["nextBillOn"].as_str().unwrap().to_owned();
        assert!(next > day(&ctx, 0).await, "{next}");
        // The project total is the sum of the bills.
        let total = number(
            &ctx,
            "SELECT t.total FROM project_totals t JOIN recurring_services s ON s.project_id = t.project_id",
        )
        .await;
        assert_eq!(total, made * 1_000_000);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_paused_service_skips_its_months_and_an_ended_one_stops() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (_client, organization) = customer(&server, CLIENT).await;
        let later = day(&ctx, 40).await;
        let created = new_service(&server, &mut owner, &organization, &later, 5).await;
        let pid = created["pid"].as_str().unwrap().to_owned();
        let status = admin(&format!("services/{pid}/status"));
        ok(owner
            .post(&server, &status, json!({ "status": "paused" }))
            .await);
        sql(
            &ctx,
            &format!(
                "UPDATE recurring_services SET next_bill_on = next_bill_on - 90 WHERE pid = '{pid}'"
            ),
        )
        .await;
        services::bill_all(&ctx.db).await.unwrap();
        assert_eq!(bills(&ctx).await, 0);
        // Resuming bills from the next billing day on, not the months it was paused.
        ok(owner
            .post(&server, &status, json!({ "status": "active" }))
            .await);
        assert!(bills(&ctx).await <= 1);
        let service = detail(&server, &mut owner, &pid).await;
        assert!(service["nextBillOn"].as_str().unwrap() > day(&ctx, 0).await.as_str());

        ok(owner
            .post(&server, &status, json!({ "status": "ended" }))
            .await);
        sql(
            &ctx,
            &format!(
                "UPDATE recurring_services SET next_bill_on = next_bill_on - 90 WHERE pid = '{pid}'"
            ),
        )
        .await;
        let had = bills(&ctx).await;
        services::bill_all(&ctx.db).await.unwrap();
        assert_eq!(bills(&ctx).await, had);
        owner
            .post(&server, &status, json!({ "status": "active" }))
            .await
            .refused(409, "service_ended");
        owner
            .patch(
                &server,
                &admin(&format!("services/{pid}")),
                json!({ "name": "SEO", "monthlyAmount": 5_000, "billingDay": 3 }),
            )
            .await
            .refused(409, "service_ended");
        assert_eq!(audits(&ctx, "service_status_changed").await, 3);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn the_open_bill_can_be_repriced_until_it_is_paid() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (_client, organization) = customer(&server, CLIENT).await;
        let earlier = day(&ctx, -3).await;
        let billing_day = day_of_month(&ctx, -3).await;
        let created = new_service(&server, &mut owner, &organization, &earlier, billing_day).await;
        let pid = created["pid"].as_str().unwrap().to_owned();
        let service = detail(&server, &mut owner, &pid).await;
        let Some(bill) = service["bills"].as_array().unwrap().first().cloned() else {
            // Three days back fell in the last month on a day above 28: nothing billed yet.
            return;
        };
        let path = admin(&format!("services/{pid}"));
        ok(owner
            .patch(
                &server,
                &path,
                json!({
                    "name": "Monthly SEO plus",
                    "monthlyAmount": 1_500_000,
                    "billingDay": billing_day,
                    "applyToOpenBill": true,
                }),
            )
            .await);
        let service = detail(&server, &mut owner, &pid).await;
        assert_eq!(service["monthlyAmount"], 1_500_000);
        assert_eq!(service["name"], "Monthly SEO plus");
        assert_eq!(service["bills"][0]["amount"], 1_500_000);

        // Part of it paid: the open bill keeps its amount.
        let project = service["projectPid"].as_str().unwrap().to_owned();
        let instalment = bill["instalmentPid"].as_str().unwrap();
        ok(record(&server, &mut owner, &project, cash(&ctx, instalment, 500_000).await).await);
        owner
            .patch(
                &server,
                &path,
                json!({
                    "name": "Monthly SEO plus",
                    "monthlyAmount": 2_000_000,
                    "billingDay": billing_day,
                    "applyToOpenBill": true,
                }),
            )
            .await
            .refused(409, "already_paid");
        // Only coming months change.
        ok(owner
            .patch(
                &server,
                &path,
                json!({ "name": "Monthly SEO plus", "monthlyAmount": 2_000_000, "billingDay": billing_day }),
            )
            .await);
        let service = detail(&server, &mut owner, &pid).await;
        assert_eq!(service["bills"][0]["amount"], 1_500_000);
        assert_eq!(service["monthlyAmount"], 2_000_000);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn auto_pay_pays_a_new_bill_from_the_balance() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (mut client, organization) = customer(&server, CLIENT).await;
        set_auto_pay(&server, &mut client, &organization, true).await;
        credit(&server, &ctx, &mut owner, &organization, 5_000_000).await;
        let later = day(&ctx, 40).await;
        let created = new_service(&server, &mut owner, &organization, &later, 5).await;
        let pid = created["pid"].as_str().unwrap().to_owned();
        sql(
            &ctx,
            &format!(
                "UPDATE recurring_services SET next_bill_on = \
                 (SELECT (now() AT TIME ZONE time_zone)::date FROM billing_settings) WHERE pid = '{pid}'"
            ),
        )
        .await;
        services::bill_all(&ctx.db).await.unwrap();
        // Due seven days later, so auto-pay waits for the due day.
        let service = detail(&server, &mut owner, &pid).await;
        assert_eq!(service["bills"][0]["status"], "open");
        sql(&ctx, "UPDATE instalments SET due_on = due_on - 7").await;
        arknox_api::billing::autopay(&ctx).await.unwrap();
        let service = detail(&server, &mut owner, &pid).await;
        assert_eq!(service["bills"][0]["status"], "paid", "{service}");
        assert_eq!(service["owed"], 0);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn rules_for_creating_and_removing_a_service() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (mut client, organization) = customer(&server, CLIENT).await;
        let (mut other, elsewhere) = customer(&server, "other@example.org").await;
        let later = day(&ctx, 40).await;
        let base = json!({
            "clientPid": organization,
            "name": "Monthly SEO",
            "currency": "INR",
            "monthlyAmount": 1_000_000,
            "startsOn": later,
            "billingDay": 5,
        });
        let with = |key: &str, value: Value| {
            let mut body = base.clone();
            body[key] = value;
            body
        };
        let path = admin("services");
        for (body, status, code) in [
            (with("billingDay", json!(29)), 400, "invalid_request"),
            (with("monthlyAmount", json!(0)), 400, "invalid_amount"),
            (with("currency", json!("XYZ")), 400, "invalid_currency"),
            (
                with("startsOn", json!(day(&ctx, -60).await)),
                400,
                "invalid_date",
            ),
            (with("name", json!("x")), 400, "invalid_name"),
            (
                with("clientPid", json!(Uuid::new_v4().to_string())),
                404,
                "not_found",
            ),
        ] {
            owner
                .post_once(&server, &path, Uuid::new_v4(), body)
                .await
                .refused(status, code);
        }
        // The same request twice makes one service.
        let key = Uuid::new_v4();
        let first = owner
            .post_once(&server, &path, key, base.clone())
            .await
            .ok();
        let again = owner
            .post_once(&server, &path, key, base.clone())
            .await
            .ok();
        assert_eq!(first["pid"], again["pid"]);
        owner
            .post_once(&server, &path, key, with("monthlyAmount", json!(5)))
            .await
            .refused(409, "idempotency_mismatch");
        let pid = first["pid"].as_str().unwrap();

        // Another organization's members see nothing of it.
        let seen = ok(other.get(&server, &org(&elsewhere, "services")).await);
        assert_eq!(seen, json!([]));
        other
            .get(&server, &org(&organization, "services"))
            .await
            .refused(404, "not_found");
        let listed = ok(owner
            .get(
                &server,
                &format!("{path}?client={organization}&status=active"),
            )
            .await);
        assert_eq!(listed.as_array().unwrap().len(), 1);
        owner
            .get(&server, &format!("{path}?status=gone"))
            .await
            .refused(400, "invalid_request");

        // Not billed yet: it can be removed. Once billed, only ended.
        ok(owner
            .delete(&server, &admin(&format!("services/{pid}")))
            .await);
        assert_eq!(audits(&ctx, "service_deleted").await, 1);
        let today = day(&ctx, 0).await;
        let billing_day = day_of_month(&ctx, 0).await;
        let created = new_service(&server, &mut owner, &organization, &today, billing_day).await;
        let pid = created["pid"].as_str().unwrap();
        if bills(&ctx).await == 1 {
            owner
                .delete(&server, &admin(&format!("services/{pid}")))
                .await
                .refused(409, "service_billed");
        }
        // The client cannot change it.
        client
            .post(
                &server,
                &admin(&format!("services/{pid}/status")),
                json!({ "status": "ended" }),
            )
            .await
            .refused(404, "not_found");
    })
    .await;
}

/// A service with this month's and next month's bill, made whatever the day is today.
async fn two_bills(
    server: &TestServer,
    ctx: &AppContext,
    owner: &mut Browser,
    organization: &str,
) -> (String, String) {
    let later = day(ctx, 40).await;
    let created = new_service(server, owner, organization, &later, 5).await;
    let pid = created["pid"].as_str().unwrap().to_owned();
    sql(
        ctx,
        "UPDATE recurring_services SET next_bill_on = \
         (SELECT date_trunc('month', now() AT TIME ZONE time_zone)::date - 27 \
          FROM billing_settings)",
    )
    .await;
    sql(ctx, "UPDATE recurring_services SET billing_day = 1").await;
    services::bill_all(&ctx.db).await.unwrap();
    let service = detail(server, owner, &pid).await;
    assert_eq!(service["bills"].as_array().unwrap().len(), 2, "{service}");
    (pid, service["projectPid"].as_str().unwrap().to_owned())
}

#[tokio::test]
#[serial]
async fn a_running_service_s_project_cannot_be_completed() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (_, organization) = customer(&server, CLIENT).await;
        let (service, project) = two_bills(&server, &ctx, &mut owner, &organization).await;
        let status = admin(&format!("projects/{project}/status"));
        let complete = json!({ "status": "completed" });
        owner
            .post(&server, &status, complete.clone())
            .await
            .refused(409, "service_project");
        ok(owner
            .post(&server, &status, json!({ "status": "on_hold" }))
            .await);
        ok(owner
            .post(
                &server,
                &admin(&format!("services/{service}/status")),
                json!({ "status": "ended" }),
            )
            .await);
        ok(owner.post(&server, &status, complete).await);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn what_the_server_wrote_for_a_month_s_bill_names_its_month() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (mut client, organization) = customer(&server, CLIENT).await;
        let (service, project) = two_bills(&server, &ctx, &mut owner, &organization).await;
        ok(owner
            .post_once(
                &server,
                &admin(&format!("projects/{project}/amount-changes")),
                Uuid::new_v4(),
                json!({ "delta": 100, "reason": "Bill for 2020-01" }),
            )
            .await);
        let service = detail(&server, &mut owner, &service).await;
        let months: Vec<&str> = service["bills"]
            .as_array()
            .unwrap()
            .iter()
            .map(|bill| &bill["period"].as_str().unwrap()[..7])
            .collect();

        // The first bill made the project; the second changed its amount. Staff's own change
        // is shown as they wrote it.
        let changes = |shown: &Value| {
            let changes = shown["changes"].as_array().unwrap().clone();
            assert_eq!(changes.len(), 2);
            assert_eq!(changes[0]["billPeriod"], months[0]);
            assert!(changes[1].get("billPeriod").is_none(), "{changes:?}");
        };
        let path = admin(&format!("projects/{project}"));
        changes(&ok(owner.get(&server, &path).await));
        let shown = ok(client.get(&server, &org(&organization, "projects")).await);
        changes(&shown[0]);

        // One bill paid from the balance, then taken back; an adjustment is for no bill.
        sql(
            &ctx,
            "UPDATE instalments SET due_on = CASE WHEN id = (SELECT min(id) FROM instalments) \
             THEN current_date - 5 ELSE current_date + 40 END",
        )
        .await;
        set_auto_pay(&server, &mut client, &organization, true).await;
        credit(&server, &ctx, &mut owner, &organization, 1_180_000).await;
        let shown = ok(owner.get(&server, &path).await);
        let payment = shown["payments"][0]["pid"].as_str().unwrap();
        ok(owner
            .post_once(
                &server,
                &format!("{path}/payments/{payment}/reversal"),
                Uuid::new_v4(),
                json!({ "reason": "Wrong month", "code": fresh_code(&ctx).await }),
            )
            .await);
        for entries in [
            ok(client.get(&server, &org(&organization, "balance")).await),
            ok(owner
                .get(&server, &admin(&format!("balances/{organization}")))
                .await),
        ] {
            let entries = &entries["entries"];
            for kind in ["project", "reversal"] {
                assert_eq!(line(entries, "kind", kind)["billPeriod"], months[1]);
            }
            assert!(line(entries, "kind", "adjustment")
                .get("billPeriod")
                .is_none());
        }
    })
    .await;
}
