use arknox_api::{app::App, models::jobs::Model};
use loco_rs::{boot::run_task, task, testing::prelude::*};
use serde_json::json;
use serial_test::serial;

async fn jobs_task(ctx: &loco_rs::app::AppContext, name: &str, value: &str) -> loco_rs::Result<()> {
    let vars = task::Vars::from_cli_args(vec![(name.to_owned(), value.to_owned())]);
    run_task::<App>(ctx, Some(&"jobs".to_owned()), &vars).await
}

#[tokio::test]
#[serial]
async fn the_jobs_task_retries_a_failed_job_and_explains_bad_arguments() {
    let boot = boot_test::<App>().await.unwrap();
    let ctx = &boot.app_context;
    let pid = Model::insert(&ctx.db, "no.such.kind", json!({}), None)
        .await
        .unwrap();
    arknox_api::jobs::run(ctx, pid).await.unwrap();

    jobs_task(ctx, "retry", &pid.to_string()).await.unwrap();
    for (name, value, message) in [
        ("retry", "not-a-pid", "retry needs a job pid"),
        (
            "retry",
            &uuid::Uuid::new_v4().to_string(),
            "no failed job has that pid",
        ),
        (
            "schedule",
            "hourly",
            "schedule must be daily, monthly or sweep",
        ),
        (
            "other",
            "x",
            "give schedule:<daily|monthly|sweep> or retry:<job pid>",
        ),
    ] {
        let err = jobs_task(ctx, name, value).await.unwrap_err();
        assert!(err.to_string().contains(message), "{name}:{value} -> {err}");
    }
}
