use arknox_api::app::App;
use loco_rs::testing::prelude::*;
use serde_json::{json, Value};
use serial_test::serial;
use uuid::Uuid;

use super::support::{
    admin, cash, credit, customer, day, instalment, line, ok, org, owner, project, record,
};
use crate::requests::admin::support::environment;

fn keys(value: &Value) -> Vec<&str> {
    let mut keys: Vec<&str> = value
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    keys
}

#[tokio::test]
#[serial]
async fn a_customer_sees_projects_and_notifications_without_staff_details() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (mut browser, client) = customer(&server, "client@example.org").await;
        credit(&server, &ctx, &mut owner, &client, 236).await;
        let pid = project(&server, &mut owner, &client, "Site", "INR", 1_000).await;
        let past = day(&ctx, -1).await;
        let paid = instalment(&server, &mut owner, &pid, "Paid", 300, None).await;
        let part = instalment(&server, &mut owner, &pid, "Part", 500, Some(&past)).await;
        ok(record(&server, &mut owner, &pid, cash(&ctx, &paid, 300).await).await);
        let today = day(&ctx, 0).await;
        let due_today = instalment(&server, &mut owner, &pid, "Today", 100, Some(&today)).await;
        ok(owner
            .post_once(
                &server,
                &admin(&format!("projects/{pid}/amount-changes")),
                Uuid::new_v4(),
                json!({ "delta": 200, "reason": "Two more pages" }),
            )
            .await);

        let projects = ok(browser.get(&server, &org(&client, "projects")).await);
        let project = &projects[0];
        assert_eq!(
            keys(project),
            [
                "agreedAt",
                "changes",
                "currency",
                "gateways",
                "initialAmount",
                "instalments",
                "international",
                "name",
                "pid",
                "status",
                "taxBasisPoints",
                "transfers",
            ]
        );
        assert_eq!(project["initialAmount"], 1_000);
        assert_eq!(project["taxBasisPoints"], 1800);
        assert_eq!(
            keys(&project["changes"][0]),
            ["at", "delta", "pid", "reason"]
        );

        let done = line(&project["instalments"], "pid", &paid);
        assert_eq!(done["covered"], 300);
        assert_eq!(done["paid"]["method"], "cash");
        assert_eq!(done["paid"]["at"], day(&ctx, 0).await.as_str());
        assert_eq!(
            done["paid"]["charged"],
            json!({ "amount": 354, "currency": "INR" })
        );
        assert!(done.get("fromBalance").is_none() && done.get("dueOn").is_none());
        assert_eq!(done["overdue"], false);

        let partly = line(&project["instalments"], "pid", &part);
        assert_eq!(partly["covered"], 200);
        assert_eq!(partly["dueOn"], past.as_str());
        assert!(partly.get("paid").is_none());
        // The server's billing day decides: before it is overdue, on it is only due.
        assert_eq!(partly["overdue"], true);
        assert_eq!(
            line(&project["instalments"], "pid", &due_today)["overdue"],
            false
        );
        assert_eq!(
            partly["fromBalance"],
            json!({ "amount": 200, "charged": 236 })
        );
        assert!(!projects.to_string().contains("Test Person"));

        let notices = ok(browser.get(&server, &org(&client, "notifications")).await);
        assert_eq!(notices.as_array().unwrap().len(), 4);
        assert_eq!(line(&notices, "kind", "projectCreated")["amount"], 1_000);
        let changed = line(&notices, "kind", "amountChanged");
        assert_eq!(
            (&changed["from"], &changed["to"]),
            (&json!(1_000), &json!(1_200))
        );
        assert_eq!(changed["projectPid"], pid.as_str());
        assert_eq!(changed["projectName"], "Site");
        assert_eq!(changed["currency"], "INR");
        assert_eq!(changed["read"], false);
        let received = line(&notices, "method", "cash");
        assert_eq!(received["kind"], "paymentReceived");
        assert_eq!(received["amount"], 354);
        assert!(!notices.to_string().contains("Test Person"));

        let wallet = ok(browser.get(&server, &org(&client, "balance")).await);
        assert_eq!(wallet["billingDay"], today.as_str());
        let debit = line(&wallet["entries"], "kind", "project");
        assert_eq!(debit["subject"], "Site: Part");
        assert_eq!(debit["method"], "balance");

        let read = org(&client, "notifications/read");
        ok(browser
            .post(&server, &read, json!({ "pids": [changed["pid"]] }))
            .await);
        let notices = ok(browser.get(&server, &org(&client, "notifications")).await);
        assert_eq!(line(&notices, "kind", "amountChanged")["read"], true);
        assert_eq!(line(&notices, "method", "cash")["read"], false);
        browser
            .post(&server, &read, json!({ "pids": [Uuid::new_v4()] }))
            .await
            .refused(404, "not_found");
    })
    .await;
}
