use arknox_api::{app::App, staff_access::Role};
use loco_rs::testing::prelude::*;
use sea_orm::ConnectionTrait;
use serde_json::{json, Value};
use serial_test::serial;

use super::support::{environment, sql, Browser};
use crate::requests::billing::support::{admin, customer, number, ok, org, owner, staff};

const OVERVIEW: &str = "/api/v1/admin/overview";

async fn overview(browser: &mut Browser, server: &loco_rs::TestServer) -> Value {
    ok(browser.get(server, OVERVIEW).await)
}

async fn clients(browser: &mut Browser, server: &loco_rs::TestServer, query: &str) -> Value {
    ok(browser
        .get(server, &admin(&format!("clients/list?{query}")))
        .await)
}

#[tokio::test]
#[serial]
async fn the_home_page_counts_accounts_keys_and_what_needs_attention() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (mut asha, asha_org) = customer(&server, "asha@example.org").await;
        let (_, meher_org) = customer(&server, "meher@example.org").await;
        sql(&ctx, "UPDATE users SET email_verified_at = now()").await;
        ok(asha
            .post(&server, &org(&asha_org, "api-keys"), json!({ "name": "Live" }))
            .await);
        // A client staff added without an account is not an organization on this page.
        ok(owner
            .post(
                &server,
                &admin("clients"),
                json!({ "legalName": "Paper Co", "contactName": "", "email": "paper@example.org",
                        "phone": "", "country": "", "state": "", "taxId": "", "address": "" }),
            )
            .await);

        let first = overview(&mut owner, &server).await;
        assert_eq!(first["totals"]["organizations"], json!(2));
        assert_eq!(first["totals"]["activeKeys"], json!(1));
        assert_eq!(first["lastDay"]["keysCreated"], json!(1));
        assert!(first["totals"]["users"].as_i64().unwrap() >= 2);
        assert_eq!(first["lastDay"]["signUps"], first["totals"]["users"]);
        let month = ok(owner.get(&server, &format!("{OVERVIEW}?range=last_30_days")).await);
        assert_eq!(month["signUps"].as_array().unwrap().len(), 30);
        let today = &month["signUps"][29];
        assert_eq!(today["count"], first["lastDay"]["signUps"]);
        assert_eq!(
            first["attention"],
            json!({ "failedSignIns": 0, "unverified": 0, "suspended": 0, "uncredited": 0, "reversals": 0 })
        );

        // Two failed sign-ins today and one older, and an address left unverified for four days.
        let failures = |age: &str, times: u8| {
            format!(
                "INSERT INTO audit_logs (pid, action, user_id, created_at, updated_at) \
                 SELECT gen_random_uuid(), 'auth.login_failed', id, now() - interval '{age}', now() \
                 FROM users, generate_series(1, {times}) WHERE email = 'asha@example.org'"
            )
        };
        sql(&ctx, &failures("1 hour", 2)).await;
        sql(&ctx, &failures("2 days", 1)).await;
        sql(
            &ctx,
            "UPDATE users SET email_verified_at = NULL, created_at = now() - interval '4 days' \
             WHERE email = 'meher@example.org'",
        )
        .await;
        let quiet = overview(&mut owner, &server).await;
        assert_eq!(quiet["attention"]["failedSignIns"], json!(0));
        assert_eq!(quiet["attention"]["unverified"], json!(1));

        // A third failure within a day makes them repeated.
        sql(&ctx, &failures("5 minutes", 1)).await;
        let later = overview(&mut owner, &server).await;
        assert_eq!(later["attention"]["failedSignIns"], json!(1));
        assert_eq!(later["attention"]["unverified"], json!(1));

        // Each line opens exactly the clients it counts.
        let failing = clients(&mut owner, &server, "attention=failed_sign_ins").await;
        assert_eq!(failing["total"], json!(1));
        assert_eq!(failing["items"][0]["pid"], json!(asha_org));
        let unverified = clients(&mut owner, &server, "attention=unverified").await;
        assert_eq!(unverified["total"], json!(1));
        assert_eq!(unverified["items"][0]["pid"], json!(meher_org));

    })
    .await;
}

#[tokio::test]
#[serial]
async fn recent_staff_actions_follow_the_audit_scope() {
    environment();
    request::<App, _, _>(|mut server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let mut help = staff(&server, &ctx, "help@example.org", Role::Support).await;
        let mut money = staff(&server, &ctx, "money@example.org", Role::Finance).await;

        let actors = |body: &Value| -> Vec<String> {
            body["recent"]
                .as_array()
                .unwrap()
                .iter()
                .map(|event| {
                    assert_eq!(event["actor"]["kind"], json!("staff"), "{event}");
                    event["actor"]["pid"].as_str().unwrap().to_owned()
                })
                .collect()
        };
        let all = overview(&mut owner, &server).await;
        assert!(all["recent"].as_array().unwrap().len() <= 6);
        let mut everyone = actors(&all);
        everyone.sort();
        everyone.dedup();
        assert_eq!(everyone.len(), 3, "{all}");

        for (browser, email) in [
            (&mut help, "help@example.org"),
            (&mut money, "money@example.org"),
        ] {
            let own = overview(browser, &server).await;
            let shown = actors(&own);
            assert!(!shown.is_empty(), "{own}");
            for pid in shown {
                let theirs = number(
                    &ctx,
                    &format!(
                        "SELECT count(*) FROM staff WHERE email = '{email}' AND pid = '{pid}'"
                    ),
                )
                .await;
                assert_eq!(theirs, 1, "{own}");
            }
        }

        // Signed out is not found.
        server.clear_cookies();
        let mut stranger = Browser::default();
        stranger
            .get(&server, OVERVIEW)
            .await
            .refused(404, "not_found");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn staff_find_a_client_by_member_email_or_key_prefix() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut help = staff(&server, &ctx, "help@example.org", Role::Support).await;
        let (mut asha, asha_org) = customer(&server, "asha@example.org").await;
        customer(&server, "meher@example.org").await;
        sql(&ctx, "UPDATE users SET email_verified_at = now()").await;
        ok(asha
            .post(
                &server,
                &org(&asha_org, "api-keys"),
                json!({ "name": "Live" }),
            )
            .await);
        let prefix: String = ctx
            .db
            .query_one_raw(sea_orm::Statement::from_string(
                ctx.db.get_database_backend(),
                "SELECT prefix FROM api_keys LIMIT 1",
            ))
            .await
            .unwrap()
            .unwrap()
            .try_get_by_index(0)
            .unwrap();

        let by_email = clients(&mut help, &server, "q=asha%40example").await;
        assert_eq!(by_email["total"], json!(1));
        assert_eq!(by_email["items"][0]["pid"], json!(asha_org));
        assert_eq!(
            by_email["items"][0]["match"],
            json!({ "kind": "email", "value": "asha@example.org" })
        );

        let by_prefix = clients(&mut help, &server, &format!("q={}", &prefix[..8])).await;
        assert_eq!(by_prefix["total"], json!(1));
        assert_eq!(by_prefix["items"][0]["pid"], json!(asha_org));
        assert_eq!(
            by_prefix["items"][0]["match"],
            json!({ "kind": "prefix", "value": prefix })
        );

        // A prefix is case sensitive, needs four characters, and a name match shows no reason.
        let upper = clients(
            &mut help,
            &server,
            &format!("q={}", prefix[..8].to_uppercase()),
        )
        .await;
        assert!(upper["items"]
            .as_array()
            .unwrap()
            .iter()
            .all(|item| item["match"]["kind"] != json!("prefix")));
        let short = clients(&mut help, &server, "q=ak_").await;
        assert_eq!(short["total"], json!(0));
        let by_name = clients(&mut help, &server, "q=Asha%20Studio").await;
        assert_eq!(by_name["total"], json!(2));
        assert!(by_name["items"][0].get("match").is_none());

        // Support sees the client, not what it owes, and cannot edit it.
        assert_eq!(by_name["items"][0]["owed"], json!([]));
        ok(help
            .get(&server, &admin(&format!("clients/{asha_org}")))
            .await);
        help.put(&server, &admin(&format!("clients/{asha_org}")), json!({}))
            .await
            .refused(404, "not_found");
    })
    .await;
}
