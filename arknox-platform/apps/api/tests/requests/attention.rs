use arknox_api::{app::App, models::_entities::memberships};
use loco_rs::{app::AppContext, testing::prelude::*, TestServer};
use sea_orm::{ActiveModelTrait, ActiveValue::Set};
use serde_json::{json, Value};
use serial_test::serial;
use uuid::Uuid;

use super::{
    admin::support::{environment, sql, Browser},
    billing::support::{
        admin, cash, count, credit, customer, day, instalment, number, ok, org, owner, project,
        record, set_auto_pay, sign_up,
    },
};

async fn items(server: &TestServer, who: &mut Browser, pid: &str) -> Vec<Value> {
    ok(who.get(server, &org(pid, "attention")).await)
        .as_array()
        .unwrap()
        .clone()
}

fn keys(items: &[Value]) -> Vec<&str> {
    items
        .iter()
        .map(|item| item["key"].as_str().unwrap())
        .collect()
}

fn kinds(items: &[Value]) -> Vec<&str> {
    items
        .iter()
        .map(|item| item["kind"].as_str().unwrap())
        .collect()
}

fn dismiss(pid: &str, key: &str) -> String {
    org(pid, &format!("attention/{key}/dismiss"))
}

async fn join(ctx: &AppContext, organization: &str, email: &str, role: &str) {
    let organization = number(
        ctx,
        &format!("SELECT id FROM organizations WHERE pid = '{organization}'"),
    )
    .await;
    let user = number(
        ctx,
        &format!("SELECT id FROM users WHERE email = '{email}'"),
    )
    .await;
    memberships::ActiveModel {
        organization_id: Set(organization),
        user_id: Set(user),
        role: Set(role.to_owned()),
        ..Default::default()
    }
    .insert(&ctx.db)
    .await
    .unwrap();
}

async fn set_due(ctx: &AppContext, instalment: &str, offset: i64) {
    let due = day(ctx, offset).await;
    sql(
        ctx,
        &format!("UPDATE instalments SET due_on = '{due}' WHERE pid = '{instalment}'"),
    )
    .await;
}

async fn tax_basis_points(server: &TestServer, client: &mut Browser, pid: &str) -> i64 {
    let projects = ok(client.get(server, &org(pid, "projects")).await);
    projects[0]["taxBasisPoints"].as_i64().unwrap()
}

fn with_tax(amount: i64, basis_points: i64) -> i64 {
    amount + (amount * basis_points + 5_000) / 10_000
}

#[tokio::test]
#[serial]
async fn only_owners_and_admins_of_the_organization_reach_its_attention() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut staff = owner(&server, &ctx).await;
        let (mut client, pid) = customer(&server, "client@example.org").await;
        set_auto_pay(&server, &mut client, &pid, false).await;
        let project = project(&server, &mut staff, &pid, "Site", "INR", 1_000).await;
        let due = instalment(&server, &mut staff, &project, "A", 1_000, None).await;
        set_due(&ctx, &due, -1).await;
        let key = format!("instalment_overdue:{due}");
        let (mut stranger, theirs) = customer(&server, "stranger@example.org").await;
        let mut member = sign_up(&server, "member@example.org").await;
        join(&ctx, &pid, "member@example.org", "member").await;
        let mut anonymous = Browser::default();

        assert_eq!(
            keys(&items(&server, &mut client, &pid).await),
            [key.as_str()]
        );
        stranger
            .get(&server, &org(&pid, "attention"))
            .await
            .refused(404, "not_found");
        stranger
            .post(&server, &dismiss(&pid, &key), json!({}))
            .await
            .refused(404, "not_found");
        member
            .get(&server, &org(&pid, "attention"))
            .await
            .refused(403, "forbidden");
        member
            .post(&server, &dismiss(&pid, &key), json!({}))
            .await
            .refused(403, "forbidden");
        assert_eq!(
            anonymous.get(&server, &org(&pid, "attention")).await.status,
            401
        );
        assert_eq!(
            anonymous
                .post(&server, &dismiss(&pid, &key), json!({}))
                .await
                .status,
            401
        );
        for bad in [Uuid::new_v4().to_string(), "not-a-pid".to_owned()] {
            stranger
                .get(&server, &org(&bad, "attention"))
                .await
                .refused(404, "not_found");
        }
        assert_eq!(
            items(&server, &mut stranger, &theirs).await,
            Vec::<Value>::new()
        );

        sql(
            &ctx,
            "UPDATE memberships SET role = 'admin' WHERE role = 'member'",
        )
        .await;
        assert_eq!(
            keys(&items(&server, &mut member, &pid).await),
            [key.as_str()]
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn items_come_in_the_servers_order_and_an_overdue_bill_replaces_its_reminder() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut staff = owner(&server, &ctx).await;
        let (mut client, pid) = customer(&server, "client@example.org").await;
        set_auto_pay(&server, &mut client, &pid, false).await;
        let site = project(&server, &mut staff, &pid, "Site", "INR", 10_000).await;
        let newer = instalment(&server, &mut staff, &site, "Newer", 1_000, None).await;
        let older = instalment(&server, &mut staff, &site, "Older", 500, None).await;
        let soon = instalment(&server, &mut staff, &site, "Soon", 200, None).await;
        let third = instalment(&server, &mut staff, &site, "Third", 300, None).await;
        let far = instalment(&server, &mut staff, &site, "Far", 400, None).await;
        let paid = instalment(&server, &mut staff, &site, "Paid", 100, None).await;
        instalment(&server, &mut staff, &site, "Undated", 100, None).await;
        set_due(&ctx, &newer, -2).await;
        set_due(&ctx, &older, -5).await;
        set_due(&ctx, &soon, 2).await;
        set_due(&ctx, &third, 3).await;
        set_due(&ctx, &far, 4).await;
        set_due(&ctx, &paid, -1).await;
        ok(record(&server, &mut staff, &site, cash(&ctx, &paid, 100).await).await);
        let rate = tax_basis_points(&server, &mut client, &pid).await;

        let shown = items(&server, &mut client, &pid).await;
        assert_eq!(
            keys(&shown),
            [
                format!("instalment_overdue:{older}"),
                format!("instalment_overdue:{newer}"),
                format!("payment_due:{soon}"),
                format!("payment_due:{third}"),
            ]
        );
        assert_eq!(
            kinds(&shown),
            [
                "instalment_overdue",
                "instalment_overdue",
                "payment_due",
                "payment_due"
            ]
        );
        assert_eq!(
            shown[0],
            json!({
                "key": format!("instalment_overdue:{older}"),
                "kind": "instalment_overdue",
                "severity": "high",
                "dismissible": false,
                "projectPid": site,
                "projectName": "Site",
                "instalmentPid": older,
                "amount": with_tax(500, rate),
                "currency": "INR",
                "dueOn": day(&ctx, -5).await,
            })
        );
        assert_eq!(shown[2]["severity"], "medium");
        assert_eq!(shown[2]["dismissible"], true);

        set_due(&ctx, &soon, -1).await;
        let shown = items(&server, &mut client, &pid).await;
        assert!(keys(&shown).contains(&format!("instalment_overdue:{soon}").as_str()));
        assert!(!keys(&shown).contains(&format!("payment_due:{soon}").as_str()));

        ok(record(&server, &mut staff, &site, cash(&ctx, &older, 500).await).await);
        let shown = items(&server, &mut client, &pid).await;
        assert!(!keys(&shown).contains(&format!("instalment_overdue:{older}").as_str()));
        assert_eq!(shown.len(), 3);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_dismissal_hides_an_item_for_that_person_until_it_runs_out() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut staff = owner(&server, &ctx).await;
        let (mut client, pid) = customer(&server, "client@example.org").await;
        set_auto_pay(&server, &mut client, &pid, false).await;
        let mut other = sign_up(&server, "other@example.org").await;
        join(&ctx, &pid, "other@example.org", "admin").await;
        let site = project(&server, &mut staff, &pid, "Site", "INR", 1_000).await;
        let due = instalment(&server, &mut staff, &site, "A", 100, None).await;
        let late = instalment(&server, &mut staff, &site, "B", 100, None).await;
        set_due(&ctx, &due, 1).await;
        set_due(&ctx, &late, -1).await;
        let reminder = format!("payment_due:{due}");
        let overdue = format!("instalment_overdue:{late}");

        let answer = client
            .post(&server, &dismiss(&pid, &reminder), json!({}))
            .await;
        assert_eq!(
            answer.headers["cache-control"].to_str().unwrap(),
            "private, no-store"
        );
        let hidden = ok(answer);
        assert_eq!(hidden["key"], reminder.as_str());
        let until = chrono::DateTime::parse_from_rfc3339(hidden["until"].as_str().unwrap())
            .unwrap()
            .to_utc();
        let a_day = chrono::Duration::days(1);
        assert!(until > chrono::Utc::now() + a_day - chrono::Duration::minutes(5));
        assert!(until <= chrono::Utc::now() + a_day);
        assert_eq!(
            keys(&items(&server, &mut client, &pid).await),
            [overdue.as_str()]
        );
        assert_eq!(
            keys(&items(&server, &mut other, &pid).await),
            [overdue.as_str(), reminder.as_str()]
        );

        sql(
            &ctx,
            "UPDATE attention_dismissals SET until = now() - interval '1 minute'",
        )
        .await;
        assert_eq!(
            keys(&items(&server, &mut client, &pid).await),
            [overdue.as_str(), reminder.as_str()]
        );

        ok(client
            .post(&server, &dismiss(&pid, &reminder), json!({}))
            .await);
        set_due(&ctx, &due, -1).await;
        let shown = items(&server, &mut client, &pid).await;
        assert!(keys(&shown).contains(&format!("instalment_overdue:{due}").as_str()));
        assert_eq!(shown.len(), 2);

        let stored = count(&ctx, "attention_dismissals").await;
        client
            .post(&server, &dismiss(&pid, &overdue), json!({}))
            .await
            .refused(409, "not_dismissible");
        client
            .post(&server, &dismiss(&pid, "payment_due:nothing"), json!({}))
            .await
            .refused(404, "not_found");
        assert_eq!(count(&ctx, "attention_dismissals").await, stored);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_dismissal_may_be_shortened_and_a_fixed_cause_removes_the_item_at_once() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut staff = owner(&server, &ctx).await;
        let (mut client, pid) = customer(&server, "client@example.org").await;
        set_auto_pay(&server, &mut client, &pid, false).await;
        let site = project(&server, &mut staff, &pid, "Site", "INR", 1_000).await;
        let due = instalment(&server, &mut staff, &site, "A", 100, None).await;
        set_due(&ctx, &due, 2).await;
        let key = format!("payment_due:{due}");

        let soon = (chrono::Utc::now() + chrono::Duration::hours(1)).to_rfc3339();
        let hidden = ok(client
            .post(&server, &dismiss(&pid, &key), json!({ "until": soon }))
            .await);
        let until = chrono::DateTime::parse_from_rfc3339(hidden["until"].as_str().unwrap())
            .unwrap()
            .to_utc();
        assert!(until <= chrono::Utc::now() + chrono::Duration::hours(1));
        for until in [json!("tomorrow"), json!("2001-01-01T00:00:00Z"), json!(5)] {
            client
                .post(&server, &dismiss(&pid, &key), json!({ "until": until }))
                .await
                .refused(400, "invalid_request");
        }
        client
            .post(&server, &dismiss(&pid, &key), json!({ "more": 1 }))
            .await
            .refused(400, "invalid_request");

        sql(&ctx, "DELETE FROM attention_dismissals").await;
        assert_eq!(
            keys(&items(&server, &mut client, &pid).await),
            [key.as_str()]
        );
        ok(record(&server, &mut staff, &site, cash(&ctx, &due, 100).await).await);
        assert_eq!(items(&server, &mut client, &pid).await, Vec::<Value>::new());
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_low_balance_is_decided_by_the_server_and_returns_when_it_gets_worse() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut staff = owner(&server, &ctx).await;
        let (mut client, pid) = customer(&server, "client@example.org").await;
        let site = project(&server, &mut staff, &pid, "Site", "INR", 100_000).await;
        let first = instalment(&server, &mut staff, &site, "First", 1_000, None).await;
        set_due(&ctx, &first, 2).await;
        let rate = tax_basis_points(&server, &mut client, &pid).await;
        let key = "balance_low:INR";

        let shown = items(&server, &mut client, &pid).await;
        assert_eq!(kinds(&shown), ["payment_due", "balance_low"]);
        assert_eq!(
            shown[1],
            json!({
                "key": key,
                "kind": "balance_low",
                "severity": "medium",
                "dismissible": true,
                "currency": "INR",
                "available": 0,
                "needed": with_tax(1_000, rate),
                "nextBillOn": day(&ctx, 2).await,
            })
        );

        credit(&server, &ctx, &mut staff, &pid, 236).await;
        let shown = items(&server, &mut client, &pid).await;
        assert_eq!(shown[1]["available"], 236);
        assert_eq!(shown[1]["needed"], with_tax(1_000, rate));

        ok(client.post(&server, &dismiss(&pid, key), json!({})).await);
        assert_eq!(
            kinds(&items(&server, &mut client, &pid).await),
            ["payment_due"]
        );

        let second = instalment(&server, &mut staff, &site, "Second", 500, None).await;
        set_due(&ctx, &second, 2).await;
        let shown = items(&server, &mut client, &pid).await;
        assert_eq!(kinds(&shown), ["payment_due", "payment_due", "balance_low"]);
        assert_eq!(
            shown[2]["needed"],
            with_tax(1_000, rate) + with_tax(500, rate)
        );

        ok(client.post(&server, &dismiss(&pid, key), json!({})).await);
        assert_eq!(items(&server, &mut client, &pid).await.len(), 2);
        set_due(&ctx, &first, -1).await;
        let shown = items(&server, &mut client, &pid).await;
        assert_eq!(
            kinds(&shown),
            ["instalment_overdue", "payment_due", "balance_low"]
        );
        assert_eq!(shown[2]["severity"], "high");

        credit(&server, &ctx, &mut staff, &pid, 1_000_000).await;
        assert_eq!(
            kinds(&items(&server, &mut client, &pid).await),
            ["payment_due"]
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn no_low_balance_item_without_auto_pay_or_for_a_project_on_hold() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut staff = owner(&server, &ctx).await;
        let (mut client, pid) = customer(&server, "client@example.org").await;
        let site = project(&server, &mut staff, &pid, "Site", "INR", 100_000).await;
        let due = instalment(&server, &mut staff, &site, "First", 1_000, None).await;
        set_due(&ctx, &due, 2).await;

        assert_eq!(
            kinds(&items(&server, &mut client, &pid).await),
            ["payment_due", "balance_low"]
        );
        set_auto_pay(&server, &mut client, &pid, false).await;
        assert_eq!(
            kinds(&items(&server, &mut client, &pid).await),
            ["payment_due"]
        );
        set_auto_pay(&server, &mut client, &pid, true).await;
        sql(&ctx, "UPDATE projects SET status = 'on_hold'").await;
        assert_eq!(
            kinds(&items(&server, &mut client, &pid).await),
            ["payment_due"]
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_service_that_ended_lately_is_shown_for_a_week_after_a_dismissal() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut staff = owner(&server, &ctx).await;
        let (mut client, pid) = customer(&server, "client@example.org").await;
        let (mut stranger, theirs) = customer(&server, "stranger@example.org").await;
        let later = day(&ctx, 40).await;
        let created = ok(staff
            .post_once(
                &server,
                &admin("services"),
                Uuid::new_v4(),
                json!({
                    "clientPid": pid,
                    "name": "Monthly SEO",
                    "currency": "INR",
                    "monthlyAmount": 1_000_000,
                    "startsOn": later,
                    "billingDay": 5,
                }),
            )
            .await);
        let service = created["pid"].as_str().unwrap().to_owned();
        assert_eq!(items(&server, &mut client, &pid).await, Vec::<Value>::new());
        ok(staff
            .post(
                &server,
                &admin(&format!("services/{service}/status")),
                json!({ "status": "ended" }),
            )
            .await);
        let key = format!("service_ending:{service}");

        let shown = items(&server, &mut client, &pid).await;
        assert_eq!(
            shown,
            [json!({
                "key": key,
                "kind": "service_ending",
                "severity": "low",
                "dismissible": true,
                "servicePid": service,
                "name": "Monthly SEO",
                "endsOn": day(&ctx, 0).await,
            })]
        );
        assert_eq!(
            items(&server, &mut stranger, &theirs).await,
            Vec::<Value>::new()
        );

        let hidden = ok(client.post(&server, &dismiss(&pid, &key), json!({})).await);
        let until = chrono::DateTime::parse_from_rfc3339(hidden["until"].as_str().unwrap())
            .unwrap()
            .to_utc();
        let week = chrono::Duration::days(7);
        assert!(until > chrono::Utc::now() + week - chrono::Duration::minutes(5));
        assert_eq!(items(&server, &mut client, &pid).await, Vec::<Value>::new());

        sql(&ctx, "DELETE FROM attention_dismissals").await;
        let ended = day(&ctx, -20).await;
        sql(
            &ctx,
            &format!("UPDATE recurring_services SET ended_on = '{ended}'"),
        )
        .await;
        assert_eq!(items(&server, &mut client, &pid).await, Vec::<Value>::new());
        let ended = day(&ctx, -14).await;
        sql(
            &ctx,
            &format!("UPDATE recurring_services SET ended_on = '{ended}'"),
        )
        .await;
        assert_eq!(items(&server, &mut client, &pid).await.len(), 1);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn attention_answers_are_never_cached() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let (mut client, pid) = customer(&server, "client@example.org").await;
        let answer = client.get(&server, &org(&pid, "attention")).await;
        assert_eq!(
            answer.headers["cache-control"].to_str().unwrap(),
            "private, no-store"
        );
        assert_eq!(answer.ok(), json!([]));
        assert_eq!(count(&ctx, "attention_dismissals").await, 0);
    })
    .await;
}
