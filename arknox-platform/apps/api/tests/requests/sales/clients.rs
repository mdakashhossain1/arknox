use arknox_api::app::App;
use loco_rs::testing::prelude::*;
use serde_json::{json, Value};
use serial_test::serial;

use crate::requests::{
    admin::support::{environment, sql, Browser},
    billing::support::{admin, audits, number, ok, owner, project, sign_up, staff},
    mailbox::link_token,
    prepare_data::PASSWORD,
};
use arknox_api::staff_access::Role;

fn client(name: &str, email: &str) -> Value {
    json!({
        "legalName": name,
        "contactName": "Meher Das",
        "email": email,
        "phone": "+91 90000 00000",
        "country": "IN",
        "state": "16",
        "taxId": "16AAAAA0000A1Z5",
        "address": "Agartala",
    })
}

#[tokio::test]
#[serial]
async fn staff_add_find_and_edit_clients() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let saved = audits(&ctx, "client_saved").await;
        let created = ok(owner
            .post(&server, &admin("clients"), client("Meher Works", "Meher@Example.org"))
            .await);
        let pid = created["pid"].as_str().unwrap().to_owned();
        assert_eq!(audits(&ctx, "client_saved").await, saved + 1);

        owner
            .post(&server, &admin("clients"), client("Again", "meher@example.org"))
            .await
            .refused(409, "client_exists");
        let mut bad = client("Bad Tax", "bad@example.org");
        bad["taxId"] = json!("12345");
        owner
            .post(&server, &admin("clients"), bad)
            .await
            .refused(400, "invalid_tax_id");
        owner
            .post(&server, &admin("clients"), client("<b>", "x@example.org"))
            .await
            .refused(400, "invalid_name");

        let found = ok(owner
            .get(&server, &admin("clients/match?email=MEHER@example.org"))
            .await);
        assert_eq!(found["pid"], json!(pid));
        assert_eq!(found["account"], json!(false));
        assert_eq!(found["state"], json!("16"));
        let none = owner
            .get(&server, &admin("clients/match?email=nobody@example.org"))
            .await
            .ok();
        assert_eq!(none, Value::Null);

        // An address only an unverified sign-up holds is not linked to a stranger.
        sign_up(&server, "pending@example.org").await;
        owner
            .get(&server, &admin("clients/match?email=pending@example.org"))
            .await
            .refused(409, "email_unverified");
        owner
            .post(&server, &admin("clients"), client("Pending", "pending@example.org"))
            .await
            .refused(409, "email_unverified");

        let page = ok(owner
            .get(&server, &admin("clients/list?account=no&q=meher%20works&sort=name&dir=asc"))
            .await);
        assert_eq!(page["total"], json!(1));
        assert_eq!(page["items"][0]["legalName"], json!("Meher Works"));
        assert_eq!(page["items"][0]["email"], json!("meher@example.org"));
        assert_eq!(page["items"][0]["projects"], json!(0));
        assert_eq!(page["items"][0]["owed"], json!([]));
        owner
            .get(&server, &admin("clients/list?account=maybe"))
            .await
            .refused(400, "invalid_request");

        let mut long = client("Meher Works", "meher@example.org");
        long["address"] = json!("x".repeat(501));
        owner
            .put(&server, &admin(&format!("clients/{pid}")), long)
            .await
            .refused(400, "address_too_long");

        let mut edited = client("Meher Works Pvt Ltd", "billing@meher.example.org");
        edited["country"] = json!("AE");
        edited["state"] = json!("Dubai");
        edited["taxId"] = json!("TRN-100");
        ok(owner
            .put(&server, &admin(&format!("clients/{pid}")), edited)
            .await);
        let shown = ok(owner.get(&server, &admin(&format!("clients/{pid}"))).await);
        assert_eq!(shown["legalName"], json!("Meher Works Pvt Ltd"));
        assert_eq!(shown["email"], json!("billing@meher.example.org"));
        assert_eq!(shown["taxId"], json!("TRN-100"));
        // The legal name never renames the workspace.
        assert_eq!(
            number(
                &ctx,
                &format!("SELECT count(*) FROM organizations WHERE pid = '{pid}' AND name = 'Meher Works'")
            )
            .await,
            1
        );
        owner
            .get(&server, &admin("clients/00000000-0000-4000-8000-000000000000"))
            .await
            .refused(404, "not_found");
        owner
            .get(&server, &admin("clients/1"))
            .await
            .refused(404, "not_found");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn verifying_an_email_claims_the_client_staff_added_for_it() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let created = ok(owner
            .post(
                &server,
                &admin("clients"),
                client("Claim Co", "claim@example.org"),
            )
            .await);
        let pid = created["pid"].as_str().unwrap().to_owned();
        let members = format!(
            "SELECT count(*) FROM memberships m JOIN organizations o ON o.id = m.organization_id \
             WHERE o.pid = '{pid}' AND m.role = 'owner'"
        );

        sign_up(&server, "claim@example.org").await;
        assert_eq!(number(&ctx, &members).await, 0, "claimed before verifying");
        let token = link_token(&ctx, "verify-email");
        let mut visitor = Browser::default();
        // The mailbox alone does not hand the client to whoever opened the account.
        visitor
            .post(&server, "/api/v1/auth/verify", json!({ "token": token }))
            .await
            .refused(409, "sign_in_needed");
        assert_eq!(number(&ctx, &members).await, 0, "claimed without a sign-in");
        visitor
            .post(
                &server,
                "/api/v1/auth/verify",
                json!({ "token": token, "password": PASSWORD }),
            )
            .await
            .ok();
        assert_eq!(number(&ctx, &members).await, 1);
        let shown = ok(owner.get(&server, &admin(&format!("clients/{pid}"))).await);
        assert_eq!(shown["account"], json!(true));
        assert_eq!(shown["email"], json!("claim@example.org"));

        // A password reset proves the address too.
        let reset = ok(owner
            .post(
                &server,
                &admin("clients"),
                client("Reset Co", "reset@example.org"),
            )
            .await);
        let reset = reset["pid"].as_str().unwrap().to_owned();
        sign_up(&server, "reset@example.org").await;
        visitor
            .post(
                &server,
                "/api/v1/auth/forgot",
                json!({ "email": "reset@example.org" }),
            )
            .await
            .ok();
        let token = link_token(&ctx, "reset-password");
        visitor
            .post(
                &server,
                "/api/v1/auth/reset",
                json!({ "token": token, "password": "a-brand-new-password-42" }),
            )
            .await
            .ok();
        assert_eq!(
            number(
                &ctx,
                &format!(
                    "SELECT count(*) FROM memberships m JOIN organizations o \
                     ON o.id = m.organization_id WHERE o.pid = '{reset}' AND m.role = 'owner'"
                )
            )
            .await,
            1
        );

        // A client someone can already sign in to is never claimed.
        let taken = ok(owner
            .post(
                &server,
                &admin("clients"),
                client("Taken Co", "taken@example.org"),
            )
            .await);
        let taken = taken["pid"].as_str().unwrap().to_owned();
        sign_up(&server, "first@example.org").await;
        sql(
            &ctx,
            &format!(
                "INSERT INTO memberships (organization_id, user_id, role, created_at, updated_at) \
                 SELECT o.id, u.id, 'owner', now(), now() FROM organizations o, users u \
                 WHERE o.pid = '{taken}' AND u.email = 'first@example.org'"
            ),
        )
        .await;
        sign_up(&server, "taken@example.org").await;
        sql(
            &ctx,
            "UPDATE users SET email_verified_at = now() WHERE email = 'taken@example.org'",
        )
        .await;
        let user = arknox_api::models::users::Model::find_by_email(&ctx.db, "taken@example.org")
            .await
            .unwrap();
        arknox_api::clients::claim(&ctx.db, &user).await.unwrap();
        assert_eq!(
            number(
                &ctx,
                &format!(
                    "SELECT count(*) FROM memberships m JOIN organizations o \
                     ON o.id = m.organization_id WHERE o.pid = '{taken}'"
                )
            )
            .await,
            1
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn the_client_page_lists_only_that_clients_projects() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let mut finance = staff(&server, &ctx, "money@example.org", Role::Finance).await;
        let mut support = staff(&server, &ctx, "help@example.org", Role::Support).await;
        let mine = ok(owner
            .post(
                &server,
                &admin("clients"),
                client("Meher Works", "meher@example.org"),
            )
            .await)["pid"]
            .as_str()
            .unwrap()
            .to_owned();
        let other = ok(owner
            .post(
                &server,
                &admin("clients"),
                client("Other Co", "other@example.org"),
            )
            .await)["pid"]
            .as_str()
            .unwrap()
            .to_owned();
        let path = admin(&format!("clients/{mine}/projects"));
        assert_eq!(ok(finance.get(&server, &path).await), json!([]));

        let done = project(&server, &mut finance, &mine, "Logo", "INR", 50_000).await;
        let held = project(&server, &mut finance, &mine, "Old site", "INR", 500_000).await;
        let first = project(&server, &mut finance, &mine, "Booking app", "INR", 900_000).await;
        let second = project(&server, &mut finance, &mine, "Shop", "USD", 120_000).await;
        project(&server, &mut finance, &other, "Not theirs", "INR", 100_000).await;
        ok(finance
            .post(
                &server,
                &admin(&format!("projects/{held}/status")),
                json!({ "status": "on_hold" }),
            )
            .await);

        ok(finance
            .post(
                &server,
                &admin(&format!("projects/{done}/status")),
                json!({ "status": "completed" }),
            )
            .await);

        let listed = ok(finance.get(&server, &path).await);
        let pids: Vec<&str> = listed
            .as_array()
            .unwrap()
            .iter()
            .map(|item| item["pid"].as_str().unwrap())
            .collect();
        // Running projects first, newest first, then those on hold, then completed ones.
        assert_eq!(
            pids,
            [
                second.as_str(),
                first.as_str(),
                held.as_str(),
                done.as_str()
            ]
        );
        let shop = &listed[0];
        assert_eq!(shop["name"], json!("Shop"));
        assert_eq!(shop["currency"], json!("USD"));
        assert_eq!(shop["status"], json!("ongoing"));
        assert_eq!(shop["paid"], json!(0));
        assert_eq!(shop["pending"], shop["total"]);
        assert!(shop.get("id").is_none());
        assert_eq!(listed[2]["status"], json!("on_hold"));
        assert_eq!(listed[3]["status"], json!("completed"));
        assert_eq!(ok(owner.get(&server, &path).await), listed);

        support.get(&server, &path).await.refused(404, "not_found");
        Browser::default()
            .get(&server, &path)
            .await
            .refused(404, "not_found");
        finance
            .get(
                &server,
                &admin("clients/00000000-0000-4000-8000-000000000000/projects"),
            )
            .await
            .refused(404, "not_found");
        finance
            .get(&server, &admin("clients/1/projects"))
            .await
            .refused(404, "not_found");
    })
    .await;
}
