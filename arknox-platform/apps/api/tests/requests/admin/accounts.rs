use arknox_api::{app::App, staff_access::Role};
use loco_rs::{testing::prelude::*, TestServer};
use serde_json::json;
use serial_test::serial;

use super::support::{environment, sql, Browser};
use crate::requests::billing::support::{admin, audits, customer, number, ok, org, owner, staff};

const REASON: &str = "Support ticket 42";

fn client(pid: &str, rest: &str) -> String {
    admin(&format!("clients/{pid}/{rest}"))
}

async fn key_of(server: &TestServer, browser: &mut Browser, organization: &str) -> String {
    let issued = ok(browser
        .post(
            server,
            &org(organization, "api-keys"),
            json!({ "name": "Live" }),
        )
        .await);
    issued["key"].as_str().unwrap().to_owned()
}

async fn whoami(server: &TestServer, key: &str) -> u16 {
    server
        .get("/api/v1/whoami")
        .add_header("authorization", format!("Bearer {key}"))
        .await
        .status_code()
        .as_u16()
}

#[tokio::test]
#[serial]
async fn every_role_reads_a_client_account_and_its_activity() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let mut help = staff(&server, &ctx, "help@example.org", Role::Support).await;
        let mut money = staff(&server, &ctx, "money@example.org", Role::Finance).await;
        let (mut asha, pid) = customer(&server, "asha@example.org").await;
        sql(&ctx, "UPDATE users SET email_verified_at = now()").await;
        key_of(&server, &mut asha, &pid).await;

        for browser in [&mut owner, &mut help, &mut money] {
            let account = ok(browser.get(&server, &client(&pid, "account")).await);
            assert_eq!(account["pid"], json!(pid));
            assert_eq!(account["status"], json!("active"));
            assert_eq!(account["members"], json!(1));
            assert_eq!(account["activeKeys"], json!(1));
            assert_eq!(account["owner"]["email"], json!("asha@example.org"));
            assert_eq!(account["people"][0]["role"], json!("owner"));
            assert_eq!(account["people"][0]["verified"], json!(true));
            assert!(account["people"][0]["lastSignInAt"].is_string());
            assert!(account["keys"][0]["prefix"]
                .as_str()
                .unwrap()
                .starts_with("ak_"));
            assert!(account.get("suspension").is_none());
            // Only the shown prefix leaves the server, never the key or its hash.
            assert!(account["keys"][0].get("key").is_none());
        }

        let events = ok(help.get(&server, &client(&pid, "activity")).await);
        let created = events
            .as_array()
            .unwrap()
            .iter()
            .any(|event| event["action"] == "key_created");
        assert!(created, "{events}");
        let sign_ins = ok(help
            .get(&server, &client(&pid, "activity?scope=sign_ins"))
            .await);
        assert!(sign_ins
            .as_array()
            .unwrap()
            .iter()
            .all(|event| event["action"] == json!("sign_in")
                || event["action"] == json!("sign_in_failed")));
        assert_ne!(sign_ins.as_array().unwrap().len(), 0);
        help.get(&server, &client(&pid, "activity?scope=everything"))
            .await
            .refused(400, "invalid_request");

        // A client staff added without an account has no account to show.
        let paper = ok(owner
            .post(
                &server,
                &admin("clients"),
                json!({ "legalName": "Paper Co", "contactName": "", "email": "paper@example.org",
                        "phone": "", "country": "", "state": "", "taxId": "", "address": "" }),
            )
            .await);
        let paper = paper["pid"].as_str().unwrap();
        owner
            .get(&server, &client(paper, "account"))
            .await
            .refused(404, "not_found");
        owner
            .get(&server, &client("1", "account"))
            .await
            .refused(404, "not_found");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn support_sees_no_money_in_activity_or_its_own_audit_rows() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let mut help = staff(&server, &ctx, "help@example.org", Role::Support).await;
        let mut money = staff(&server, &ctx, "money@example.org", Role::Finance).await;
        let (_, pid) = customer(&server, "asha@example.org").await;
        // One row with an amount, one that only names a bill and one support may see, written
        // by support as after a change of role.
        sql(
            &ctx,
            &format!(
                "INSERT INTO audit_logs (action, staff_id, actor_pid, actor_name, target, \
                 amount, currency, organization_id) \
                 SELECT e.action, s.id, s.pid, s.name, e.target, e.amount, e.currency, o.id \
                 FROM staff s, organizations o, (VALUES \
                     ('balance_adjusted', NULL, 50000, 'INR'), \
                     ('amount_changed', 'Shop; 100>200', NULL, NULL), \
                     ('organization_suspended', NULL, NULL, NULL)) \
                     AS e (action, target, amount, currency) \
                 WHERE s.email = 'help@example.org' AND o.pid = '{pid}'"
            ),
        )
        .await;
        let actions = |events: &serde_json::Value| -> Vec<String> {
            let mut actions: Vec<_> = events
                .as_array()
                .unwrap()
                .iter()
                .map(|event| event["action"].as_str().unwrap().to_owned())
                .collect();
            actions.sort();
            actions
        };
        let all = [
            "amount_changed",
            "balance_adjusted",
            "organization_suspended",
        ];
        for browser in [&mut owner, &mut money] {
            let events = ok(browser.get(&server, &client(&pid, "activity")).await);
            assert_eq!(actions(&events), all);
        }
        let events = ok(help.get(&server, &client(&pid, "activity")).await);
        assert_eq!(actions(&events), ["organization_suspended"]);
        let own = ok(help.get(&server, &admin("audit")).await);
        assert_eq!(
            actions(&own["items"]),
            ["organization_suspended", "sign_in"]
        );
        let home = ok(help.get(&server, &admin("overview")).await);
        assert_eq!(
            actions(&home["recent"]),
            ["organization_suspended", "sign_in"]
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn only_an_owner_suspends_and_a_suspended_organization_s_keys_stop() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let mut help = staff(&server, &ctx, "help@example.org", Role::Support).await;
        let mut money = staff(&server, &ctx, "money@example.org", Role::Finance).await;
        let (mut asha, pid) = customer(&server, "asha@example.org").await;
        sql(&ctx, "UPDATE users SET email_verified_at = now()").await;
        let key = key_of(&server, &mut asha, &pid).await;
        assert_eq!(whoami(&server, &key).await, 200);

        for browser in [&mut help, &mut money] {
            browser
                .post(
                    &server,
                    &client(&pid, "suspend"),
                    json!({ "reason": REASON }),
                )
                .await
                .refused(404, "not_found");
        }
        owner
            .post(&server, &client(&pid, "suspend"), json!({ "reason": "no" }))
            .await
            .refused(400, "invalid_request");

        let suspended = audits(&ctx, "organization_suspended").await;
        ok(owner
            .post(
                &server,
                &client(&pid, "suspend"),
                json!({ "reason": REASON }),
            )
            .await);
        assert_eq!(audits(&ctx, "organization_suspended").await, suspended + 1);
        owner
            .post(
                &server,
                &client(&pid, "suspend"),
                json!({ "reason": REASON }),
            )
            .await
            .refused(409, "stale");

        // Keys stop at once without being revoked; members still sign in and see it.
        assert_eq!(whoami(&server, &key).await, 401);
        assert_eq!(
            number(
                &ctx,
                "SELECT count(*) FROM api_keys WHERE revoked_at IS NULL"
            )
            .await,
            1
        );
        let organizations = ok(asha.get(&server, "/api/v1/organizations").await);
        assert_eq!(organizations[0]["suspended"], json!(true));
        asha.post(&server, &org(&pid, "api-keys"), json!({ "name": "More" }))
            .await
            .refused(403, "organization_suspended");

        let account = ok(owner.get(&server, &client(&pid, "account")).await);
        assert_eq!(account["status"], json!("suspended"));
        assert_eq!(account["suspension"]["reason"], json!(REASON));
        assert_eq!(account["suspension"]["by"], json!("Test Person"));
        let listed = ok(owner
            .get(&server, &admin("clients/list?status=suspended"))
            .await);
        assert_eq!(listed["total"], json!(1));
        assert_eq!(listed["items"][0]["status"], json!("suspended"));
        let home = ok(owner.get(&server, "/api/v1/admin/overview").await);
        assert_eq!(home["attention"]["suspended"], json!(1));

        ok(owner
            .post(
                &server,
                &client(&pid, "unsuspend"),
                json!({ "reason": REASON }),
            )
            .await);
        assert_eq!(audits(&ctx, "organization_unsuspended").await, 1);
        assert_eq!(whoami(&server, &key).await, 200);
        let account = ok(owner.get(&server, &client(&pid, "account")).await);
        assert_eq!(account["status"], json!("active"));
        assert!(account.get("suspension").is_none());
        owner
            .post(
                &server,
                &client(&pid, "unsuspend"),
                json!({ "reason": REASON }),
            )
            .await
            .refused(409, "stale");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn support_revokes_keys_and_resends_customer_mail_with_a_reason() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut help = staff(&server, &ctx, "help@example.org", Role::Support).await;
        let mut money = staff(&server, &ctx, "money@example.org", Role::Finance).await;
        let (mut asha, pid) = customer(&server, "asha@example.org").await;
        sql(&ctx, "UPDATE users SET email_verified_at = now()").await;
        let key = key_of(&server, &mut asha, &pid).await;
        let account = ok(help.get(&server, &client(&pid, "account")).await);
        let key_pid = account["keys"][0]["pid"].as_str().unwrap().to_owned();
        let member = account["people"][0]["pid"].as_str().unwrap().to_owned();
        let revoke = client(&pid, &format!("keys/{key_pid}/revoke"));

        money
            .post(&server, &revoke, json!({ "reason": REASON }))
            .await
            .refused(404, "not_found");
        ok(help.post(&server, &revoke, json!({ "reason": REASON })).await);
        assert_eq!(whoami(&server, &key).await, 401);
        help.post(&server, &revoke, json!({ "reason": REASON }))
            .await
            .refused(409, "already_revoked");
        assert_eq!(
            number(
                &ctx,
                &format!(
                    "SELECT count(*) FROM audit_logs a JOIN api_keys k ON k.prefix = a.target \
                     WHERE a.action = 'key_revoked' AND a.reason = '{REASON}' AND k.pid = '{key_pid}'"
                ),
            )
            .await,
            1
        );
        // Another organization's key is not found through this client.
        let (mut meher, other) = customer(&server, "meher@example.org").await;
        sql(&ctx, "UPDATE users SET email_verified_at = now()").await;
        key_of(&server, &mut meher, &other).await;
        let others = ok(help.get(&server, &client(&other, "account")).await);
        let other_key = others["keys"][0]["pid"].as_str().unwrap();
        help.post(
            &server,
            &client(&pid, &format!("keys/{other_key}/revoke")),
            json!({ "reason": REASON }),
        )
        .await
        .refused(404, "not_found");

        // A verified member gets no verification mail; a reset is always possible.
        let verification = client(&pid, &format!("members/{member}/verification"));
        help.post(&server, &verification, json!({ "reason": REASON }))
            .await
            .refused(409, "stale");
        let jobs = number(&ctx, "SELECT count(*) FROM jobs").await;
        ok(help
            .post(
                &server,
                &client(&pid, &format!("members/{member}/password-reset")),
                json!({ "reason": REASON }),
            )
            .await);
        assert_eq!(number(&ctx, "SELECT count(*) FROM jobs").await, jobs + 1);
        assert_eq!(audits(&ctx, "password_reset_sent").await, 1);
        // The log keeps the member's public id; staff read the address while there is one.
        assert_eq!(
            number(
                &ctx,
                &format!(
                    "SELECT count(*) FROM audit_logs \
                     WHERE action = 'password_reset_sent' AND target = '{member}'"
                )
            )
            .await,
            1
        );
        let log = ok(help
            .get(&server, &admin("audit?action=password_reset_sent"))
            .await);
        assert_eq!(log["items"][0]["target"], json!("asha@example.org"));
        assert_eq!(
            number(
                &ctx,
                "SELECT count(*) FROM users WHERE email = 'asha@example.org' AND reset_token_hash IS NOT NULL"
            )
            .await,
            1
        );

        sql(
            &ctx,
            "UPDATE users SET email_verified_at = NULL WHERE email = 'asha@example.org'",
        )
        .await;
        ok(help
            .post(&server, &verification, json!({ "reason": REASON }))
            .await);
        assert_eq!(audits(&ctx, "verification_resent").await, 1);
        assert_eq!(number(&ctx, "SELECT count(*) FROM jobs").await, jobs + 2);

        // Someone outside the organization is not its member.
        let outsider = others["people"][0]["pid"].as_str().unwrap();
        help.post(
            &server,
            &client(&pid, &format!("members/{outsider}/password-reset")),
            json!({ "reason": REASON }),
        )
        .await
        .refused(404, "not_found");
    })
    .await;
}
