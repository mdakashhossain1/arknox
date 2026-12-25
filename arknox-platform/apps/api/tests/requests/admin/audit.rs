use arknox_api::{
    app::App,
    models::{
        audit_logs::{self, StaffEvent},
        organizations,
    },
    staff_access::Role,
};
use chrono::{Duration, SecondsFormat, Utc};
use loco_rs::{app::AppContext, testing::prelude::*, TestServer};
use serde_json::{json, Value};
use serial_test::serial;
use std::fs;

use super::support::{
    code, environment, forget_used_codes, password_step, seed, sql, Browser, OWNER,
};
use crate::requests::prepare_data;

const AUDIT: &str = "/api/v1/admin/audit";
const HELP: &str = "help@example.org";
const CUSTOMER: &str = "person@example.org";

pub async fn signed_in(server: &TestServer, ctx: &AppContext, email: &str) -> Browser {
    let mut browser = password_step(server, email).await;
    browser
        .post(
            server,
            "/api/v1/admin/auth/verify",
            json!({ "code": code(0).await }),
        )
        .await
        .ok();
    forget_used_codes(ctx).await;
    browser
}

async fn list(browser: &mut Browser, server: &TestServer, query: &str) -> Vec<Value> {
    let body = browser.get(server, &format!("{AUDIT}?{query}")).await.ok();
    body["items"].as_array().unwrap().clone()
}

fn actions(items: &[Value]) -> Vec<&str> {
    items
        .iter()
        .map(|item| item["action"].as_str().unwrap())
        .collect()
}

#[tokio::test]
#[serial]
async fn an_owner_reads_staff_and_customer_events_under_contract_names() {
    environment();
    request::<App, _, _>(|mut server, ctx| async move {
        let customer = prepare_data::sign_in(&mut server, &ctx, CUSTOMER).await;
        server.clear_cookies();
        let organization = organizations::Model::list_for_user(&ctx.db, customer.id)
            .await
            .unwrap()
            .remove(0)
            .0;
        sql(
            &ctx,
            &format!(
                "UPDATE organizations SET name = 'Blue_Kite Studio' WHERE id = {}",
                organization.id
            ),
        )
        .await;
        audit_logs::Model::record(
            &ctx.db,
            Some(organization.id),
            Some(customer.id),
            "api_key.revoked",
            None,
        )
        .await
        .unwrap();
        audit_logs::Model::record(
            &ctx.db,
            None,
            Some(customer.id),
            "auth.password_change_failed",
            None,
        )
        .await
        .unwrap();

        let owner = seed(&ctx, OWNER, Role::Owner).await;
        let mut browser = signed_in(&server, &ctx, OWNER).await;

        let items = list(&mut browser, &server, "").await;
        assert_eq!(actions(&items), ["sign_in", "key_revoked", "sign_in"]);
        let own = &items[0];
        assert_eq!(
            own["actor"],
            json!({ "pid": owner.pid.to_string(), "name": "Test Person", "kind": "staff" })
        );
        assert!(own["ip"].as_str().is_some());
        assert_eq!(own["pid"].as_str().unwrap().len(), 36);
        let key = &items[1];
        assert_eq!(
            key["actor"],
            json!({ "pid": customer.pid.to_string(), "name": customer.name, "kind": "customer" })
        );
        assert_eq!(
            key["organization"],
            json!({ "pid": organization.pid.to_string(), "name": "Blue_Kite Studio" })
        );
        assert!(key.get("ip").is_none() && key.get("target").is_none());

        assert_eq!(
            actions(&list(&mut browser, &server, "actor=customer").await),
            ["key_revoked", "sign_in"]
        );
        assert_eq!(
            actions(&list(&mut browser, &server, "actor=staff").await),
            ["sign_in"]
        );
        let by_pid = format!("actor={}", customer.pid);
        assert_eq!(list(&mut browser, &server, &by_pid).await.len(), 2);
        let by_pid = format!("actor={}&action=sign_in", owner.pid);
        assert_eq!(list(&mut browser, &server, &by_pid).await.len(), 1);
        assert_eq!(list(&mut browser, &server, "action=sign_in").await.len(), 2);
        assert_eq!(
            list(&mut browser, &server, "organization=blue_k")
                .await
                .len(),
            1
        );
        assert_eq!(
            list(&mut browser, &server, "organization=blue%25studio")
                .await
                .len(),
            0
        );
        assert_eq!(
            list(&mut browser, &server, "organization=nobody")
                .await
                .len(),
            0
        );

        let past = (Utc::now() - Duration::hours(1)).to_rfc3339_opts(SecondsFormat::Millis, true);
        assert_eq!(
            list(&mut browser, &server, &format!("from={past}"))
                .await
                .len(),
            3
        );
        assert_eq!(
            list(&mut browser, &server, &format!("to={past}"))
                .await
                .len(),
            0
        );
        browser
            .get(&server, &format!("{AUDIT}?from=yesterday"))
            .await
            .refused(400, "invalid_range");
        for bad in ["cursor=abc", "actor=someone"] {
            browser
                .get(&server, &format!("{AUDIT}?{bad}"))
                .await
                .refused(400, "invalid_request");
        }

        // A change to a member names the person by address, with the role as a note.
        audit_logs::Model::record_change(
            &ctx.db,
            organization.id,
            customer.id,
            "organization.owner_made",
            format!("{}; role member>owner", customer.pid),
            None,
            None,
        )
        .await
        .unwrap();
        let made = list(&mut browser, &server, "action=member_owner_made").await;
        assert_eq!(
            made[0]["target"],
            json!(format!("{CUSTOMER}; role member>owner"))
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn pages_hold_twenty_events_and_never_repeat_one() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let owner = seed(&ctx, OWNER, Role::Owner).await;
        let mut browser = signed_in(&server, &ctx, OWNER).await;
        for number in 0..44 {
            let event = StaffEvent {
                actor: Some(&owner),
                action: "balance_refunded",
                target: Some(format!("row {number}")),
                reason: Some("asked for it".to_owned()),
                amount: Some(1250),
                claimed: Some(1500),
                currency: Some("USD".to_owned()),
                ..Default::default()
            };
            audit_logs::Model::record_staff(&ctx.db, event)
                .await
                .unwrap();
        }

        let mut seen = Vec::new();
        let mut query = String::new();
        let mut sizes = Vec::new();
        loop {
            let body = browser.get(&server, &format!("{AUDIT}?{query}")).await.ok();
            let items = body["items"].as_array().unwrap();
            sizes.push(items.len());
            seen.extend(
                items
                    .iter()
                    .map(|item| item["pid"].as_str().unwrap().to_owned()),
            );
            if sizes.len() == 1 {
                assert_eq!(
                    items[0]["amount"],
                    json!({ "currency": "USD", "amount": 1250 })
                );
                assert_eq!(
                    items[0]["claimed"],
                    json!({ "currency": "USD", "amount": 1500 })
                );
                assert_eq!(items[0]["reason"], "asked for it");
            }
            let Some(next) = body["next"].as_str() else {
                break;
            };
            query = format!("cursor={next}");
        }
        assert_eq!(sizes, [20, 20, 5]);
        let total = seen.len();
        seen.sort();
        seen.dedup();
        assert_eq!(seen.len(), total);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn support_and_finance_see_only_their_own_events() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let owner = seed(&ctx, OWNER, Role::Owner).await;
        signed_in(&server, &ctx, OWNER).await;
        for (email, role) in [(HELP, Role::Support), ("money@example.org", Role::Finance)] {
            let person = seed(&ctx, email, role).await;
            let mut browser = signed_in(&server, &ctx, email).await;
            for query in [String::new(), "actor=staff".to_owned()] {
                let items = list(&mut browser, &server, &query).await;
                assert_eq!(items.len(), 1, "{query}");
                assert_eq!(items[0]["actor"]["pid"], person.pid.to_string());
            }
            for query in [format!("actor={}", owner.pid), "actor=customer".to_owned()] {
                assert_eq!(
                    list(&mut browser, &server, &query).await.len(),
                    0,
                    "{query}"
                );
            }
        }
    })
    .await;
}

#[test]
fn every_action_the_admin_app_knows_has_a_stored_name() {
    let source = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../admin/src/data/types.ts"
    ))
    .unwrap();
    let (_, rest) = source.split_once("export const auditActions = [").unwrap();
    let (names, _) = rest.split_once(']').unwrap();
    let names: Vec<&str> = names
        .split(',')
        .map(|name| name.trim().trim_matches('\''))
        .filter(|name| !name.is_empty())
        .collect();
    assert!(names.len() > 30);
    for name in names {
        assert!(audit_logs::is_contract_name(name), "{name}");
    }
    for (stored, contract) in [
        ("auth.login", "sign_in"),
        ("auth.login_failed", "sign_in_failed"),
        ("api_key.revoked", "key_revoked"),
    ] {
        assert_eq!(audit_logs::contract_name(stored), Some(contract));
    }
    assert_eq!(
        audit_logs::contract_name("billing.auto_pay_changed"),
        Some("auto_pay_changed")
    );
    assert!(!audit_logs::is_contract_name("billing.auto_pay_changed"));
}
