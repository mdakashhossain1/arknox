use arknox_api::app::App;
use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;

/// Cloud Tasks delivery is off in tests, so every internal call is unknown to callers,
/// with or without a token.
#[tokio::test]
#[serial]
async fn internal_calls_are_not_found_without_cloud_tasks() {
    request::<App, _, _>(|request, _ctx| async move {
        let job = format!("/internal/jobs/{}", Uuid::new_v4());
        for path in [
            job.as_str(),
            "/internal/jobs/1",
            "/internal/schedules/daily",
            "/internal/schedules/sweep",
            "/internal/schedules/nope",
        ] {
            request.post(path).await.assert_status_not_found();
            request
                .post(path)
                .add_header("authorization", "Bearer a.b.c")
                .await
                .assert_status_not_found();
        }
    })
    .await;
}
