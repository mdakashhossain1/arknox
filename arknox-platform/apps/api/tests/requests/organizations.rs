use arknox_api::staff_access::Role as StaffRole;
use arknox_api::{
    app::App,
    models,
    models::_entities::{api_keys, audit_logs, memberships, organizations},
};
use loco_rs::testing::prelude::*;
use sea_orm::{ActiveModelTrait, ActiveValue::Set, ConnectionTrait, EntityTrait};
use serde_json::{json, Value};
use serial_test::serial;

use super::{
    admin::support::seed,
    prepare_data::{sign_in, verify_email},
};

#[tokio::test]
#[serial]
async fn a_new_user_owns_an_organization_and_can_use_api_keys() {
    request::<App, _, _>(|mut request, ctx| async move {
        sign_in(&mut request, &ctx, "owner@example.org").await;
        verify_email(&ctx, "owner@example.org").await;
        let organizations: Value = request.get("/api/v1/organizations").await.json();
        assert_eq!(organizations[0]["role"], "owner");
        let keys_url = format!(
            "/api/v1/organizations/{}/api-keys",
            organizations[0]["pid"].as_str().unwrap()
        );

        let issued: Value = request
            .post(&keys_url)
            .json(&json!({ "name": "server" }))
            .await
            .json();
        let key = issued["key"].as_str().unwrap().to_owned();
        let stored = api_keys::Entity::find().all(&ctx.db).await.unwrap();
        assert_ne!(stored[0].key_hash, key, "the key itself must not be stored");

        let bearer = format!("Bearer {key}");
        request.clear_cookies();
        let whoami = request
            .get("/api/v1/whoami")
            .add_header("authorization", bearer.clone())
            .await;
        whoami.assert_status_ok();
        assert_eq!(whoami.json::<Value>()["key"], "server");

        request
            .post("/api/v1/auth/login")
            .json(
                &json!({ "email": "owner@example.org", "password": super::prepare_data::PASSWORD }),
            )
            .await
            .assert_status_ok();
        let revoke_url = format!("{keys_url}/{}", issued["details"]["pid"].as_str().unwrap());
        request.delete(&revoke_url).await.assert_status_ok();
        request
            .get("/api/v1/whoami")
            .add_header("authorization", bearer)
            .expect_failure()
            .await
            .assert_status_unauthorized();

        let actions: Vec<String> = audit_logs::Entity::find()
            .all(&ctx.db)
            .await
            .unwrap()
            .into_iter()
            .map(|log| log.action)
            .collect();
        assert!(actions.contains(&"api_key.created".to_owned()));
        assert!(actions.contains(&"api_key.revoked".to_owned()));
    })
    .await;
}

#[tokio::test]
#[serial]
async fn organizations_and_keys_have_a_limit_and_a_clean_name() {
    request::<App, _, _>(|mut request, ctx| async move {
        let user = sign_in(&mut request, &ctx, "owner@example.org").await;
        verify_email(&ctx, "owner@example.org").await;
        let listed: Value = request.get("/api/v1/organizations").await.json();
        let keys_url = format!(
            "/api/v1/organizations/{}/api-keys",
            listed[0]["pid"].as_str().unwrap()
        );
        for name in ["a\u{7}bc", "<b>x</b>"] {
            request
                .post("/api/v1/organizations")
                .json(&json!({ "name": name }))
                .await
                .assert_status_bad_request();
        }

        let own = models::organizations::Model::owned_ids(&ctx.db, user.id)
            .await
            .unwrap()[0];
        for number in 0..18 {
            models::organizations::Model::create_with_owner(
                &ctx.db,
                &format!("Extra {number}"),
                user.id,
            )
            .await
            .unwrap();
        }
        let mut last = None;
        for number in 0..49 {
            let name = format!("Key {number}");
            let (key, _) = models::api_keys::Model::issue(&ctx.db, own, &name)
                .await
                .unwrap();
            last = Some(key);
        }
        for (url, code) in [
            ("/api/v1/organizations", "too_many_organizations"),
            (keys_url.as_str(), "too_many_keys"),
        ] {
            let body = json!({ "name": "One more" });
            request.post(url).json(&body).await.assert_status_ok();
            let refused = request.post(url).json(&body).await;
            refused.assert_status_conflict();
            assert_eq!(refused.json::<Value>()["error"], code);
        }
        // A revoked key makes room.
        models::api_keys::Model::revoke(&ctx.db, own, last.unwrap().pid)
            .await
            .unwrap();
        request
            .post(&keys_url)
            .json(&json!({ "name": "One more" }))
            .await
            .assert_status_ok();
    })
    .await;
}

#[tokio::test]
#[serial]
async fn organization_writes_are_rate_limited() {
    request::<App, _, _>(|mut request, ctx| async move {
        sign_in(&mut request, &ctx, "owner@example.org").await;
        for _ in 0..10 {
            request
                .post("/api/v1/organizations")
                .json(&json!({ "name": "Another" }))
                .await
                .assert_status_ok();
        }
        let refused = request
            .post("/api/v1/organizations")
            .json(&json!({ "name": "Another" }))
            .await;
        refused.assert_status_too_many_requests();
        assert_eq!(refused.json::<Value>()["error"], "too_many_attempts");
        request
            .get("/api/v1/organizations")
            .await
            .assert_status_ok();
    })
    .await;
}

#[tokio::test]
#[serial]
async fn another_users_organization_is_invisible() {
    request::<App, _, _>(|mut request, ctx| async move {
        sign_in(&mut request, &ctx, "victim@example.org").await;
        let organizations: Value = request.get("/api/v1/organizations").await.json();
        let keys_url = format!(
            "/api/v1/organizations/{}/api-keys",
            organizations[0]["pid"].as_str().unwrap()
        );

        request.clear_cookies();
        sign_in(&mut request, &ctx, "intruder@example.org").await;
        request
            .get(&keys_url)
            .expect_failure()
            .await
            .assert_status_not_found();
        request
            .post(&keys_url)
            .json(&json!({ "name": "stolen" }))
            .expect_failure()
            .await
            .assert_status_not_found();
        assert_eq!(
            api_keys::Entity::find().all(&ctx.db).await.unwrap().len(),
            0
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn only_owners_and_admins_can_rename_an_organization() {
    request::<App, _, _>(|mut request, ctx| async move {
        sign_in(&mut request, &ctx, "owner@example.org").await;
        let listed: Value = request.get("/api/v1/organizations").await.json();
        let url = format!(
            "/api/v1/organizations/{}",
            listed[0]["pid"].as_str().unwrap()
        );
        let renamed: Value = request
            .patch(&url)
            .json(&json!({ "name": "  Acme  " }))
            .await
            .json();
        assert_eq!(renamed["name"], "Acme");
        assert_eq!(renamed["role"], "owner");
        let short = request
            .patch(&url)
            .json(&json!({ "name": "a" }))
            .expect_failure()
            .await;
        short.assert_status_bad_request();
        assert_eq!(short.json::<Value>()["error"], "invalid_name");
        let organization = organizations::Entity::find()
            .all(&ctx.db)
            .await
            .unwrap()
            .remove(0);

        for (email, role) in [
            ("admin@example.org", "admin"),
            ("member@example.org", "member"),
        ] {
            request.clear_cookies();
            let user = sign_in(&mut request, &ctx, email).await;
            memberships::ActiveModel {
                organization_id: Set(organization.id),
                user_id: Set(user.id),
                role: Set(role.to_owned()),
                ..Default::default()
            }
            .insert(&ctx.db)
            .await
            .unwrap();
            let response = request
                .patch(&url)
                .json(&json!({ "name": format!("By {role}") }))
                .await;
            if role == "admin" {
                response.assert_status_ok();
                assert_eq!(response.json::<Value>()["role"], "admin");
            } else {
                response.assert_status_forbidden();
                assert_eq!(response.json::<Value>()["error"], "forbidden");
            }
        }

        request.clear_cookies();
        sign_in(&mut request, &ctx, "stranger@example.org").await;
        request
            .patch(&url)
            .json(&json!({ "name": "Stolen" }))
            .expect_failure()
            .await
            .assert_status_not_found();

        let stored = organizations::Entity::find_by_id(organization.id)
            .one(&ctx.db)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(stored.name, "By admin");
        let renames = audit_logs::Entity::find()
            .all(&ctx.db)
            .await
            .unwrap()
            .into_iter()
            .filter(|log| log.action == "organization.renamed")
            .count();
        assert_eq!(renames, 2);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn an_unverified_email_cannot_create_api_keys() {
    request::<App, _, _>(|mut request, ctx| async move {
        sign_in(&mut request, &ctx, "owner@example.org").await;
        let listed: Value = request.get("/api/v1/organizations").await.json();
        let keys_url = format!(
            "/api/v1/organizations/{}/api-keys",
            listed[0]["pid"].as_str().unwrap()
        );
        let refused = request
            .post(&keys_url)
            .json(&json!({ "name": "server" }))
            .expect_failure()
            .await;
        refused.assert_status_forbidden();
        assert_eq!(refused.json::<Value>()["error"], "email_not_verified");
        let stored = api_keys::Entity::find().all(&ctx.db).await.unwrap();
        assert_eq!(stored.len(), 0);

        verify_email(&ctx, "owner@example.org").await;
        request
            .post(&keys_url)
            .json(&json!({ "name": "server" }))
            .await
            .assert_status_ok();
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_suspended_organization_cannot_be_renamed() {
    request::<App, _, _>(|mut request, ctx| async move {
        sign_in(&mut request, &ctx, "owner@example.org").await;
        let listed: Value = request.get("/api/v1/organizations").await.json();
        let url = format!(
            "/api/v1/organizations/{}",
            listed[0]["pid"].as_str().unwrap()
        );
        let staff = seed(&ctx, "staff@example.org", StaffRole::Owner).await;
        ctx.db
            .execute_unprepared(&format!(
                "UPDATE organizations SET suspended_at = now(), suspension_reason = 'unpaid', \
                 suspended_by = {}",
                staff.id
            ))
            .await
            .unwrap();
        let refused = request
            .patch(&url)
            .json(&json!({ "name": "Renamed" }))
            .expect_failure()
            .await;
        refused.assert_status_forbidden();
        assert_eq!(refused.json::<Value>()["error"], "organization_suspended");
        let listed: Value = request.get("/api/v1/organizations").await.json();
        assert_ne!(listed[0]["name"], "Renamed");
    })
    .await;
}
