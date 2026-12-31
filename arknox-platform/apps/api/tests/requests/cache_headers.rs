//! What a browser or an edge may keep of an API answer.

use arknox_api::app::App;
use loco_rs::testing::prelude::*;
use serial_test::serial;

use super::admin::support::environment;

#[tokio::test]
#[serial]
async fn answers_without_their_own_cache_rule_are_never_stored() {
    environment();
    request::<App, _, _>(|server, _ctx| async move {
        for path in [
            "/api/v1/auth/current",
            "/api/v1/organizations",
            "/api/v1/admin/auth/session",
        ] {
            let answer = server.get(path).expect_failure().await;
            assert_eq!(
                answer.header("cache-control"),
                "private, no-store",
                "{path}"
            );
            assert!(
                answer
                    .header("vary")
                    .to_str()
                    .unwrap_or_default()
                    .to_lowercase()
                    .contains("cookie"),
                "{path}"
            );
        }
        let public = server.get("/api/v1/platform").await;
        assert_eq!(public.header("cache-control"), "public, max-age=30");
    })
    .await;
}
