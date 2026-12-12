use arknox_api::{
    app::App,
    models::_entities::{api_keys, audit_logs},
};
use loco_rs::testing::prelude::*;
use sea_orm::EntityTrait;
use serde_json::{json, Value};
use serial_test::serial;

use super::prepare_data::sign_in;

#[tokio::test]
#[serial]
async fn a_new_user_owns_an_organization_and_can_use_api_keys() {
    request::<App, _, _>(|mut request, ctx| async move {
        sign_in(&mut request, &ctx, "owner@example.org").await;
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
