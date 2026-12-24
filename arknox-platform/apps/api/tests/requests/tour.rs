use arknox_api::{app::App, tour};
use loco_rs::testing::prelude::*;
use serde_json::{json, Value};
use serial_test::serial;

use super::{
    admin::support::{environment, Browser},
    billing::support::{count, ok, sign_up},
};

const PATH: &str = "/api/v1/auth/current/tour";
const ALL: [&str; 5] = [
    "balance",
    "projects",
    "services_store",
    "notifications",
    "help",
];

async fn show(server: &loco_rs::TestServer, who: &mut Browser) -> Value {
    ok(who.get(server, PATH).await)
}

#[test]
fn the_registry_lists_the_five_steps_of_the_panel() {
    let ids: Vec<&str> = tour::STEPS.iter().map(|step| step.id).collect();
    assert_eq!(ids, ALL);
    assert!(tour::STEPS.iter().all(|step| step.since >= 1));
    assert_eq!(tour::current_version(), 1);
    assert!(tour::find("help").is_some());
    assert!(tour::find("Help").is_none());
}

#[tokio::test]
#[serial]
async fn a_person_without_a_record_gets_the_whole_tour() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut person = sign_up(&server, "person@example.org").await;
        let answer = person.get(&server, PATH).await;
        assert_eq!(
            answer.headers["cache-control"].to_str().unwrap(),
            "private, no-store"
        );
        assert_eq!(answer.ok(), json!({ "seenVersion": 0, "steps": [] }));
        assert_eq!(count(&ctx, "tour_progress").await, 0);
        assert_eq!(Browser::default().get(&server, PATH).await.status, 401);
        assert_eq!(
            Browser::default()
                .put(&server, PATH, json!({ "skip": true }))
                .await
                .status,
            401
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn each_step_is_saved_for_the_person_alone_and_only_once() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut person = sign_up(&server, "person@example.org").await;
        let mut other = sign_up(&server, "other@example.org").await;

        let saved = ok(person
            .put(&server, PATH, json!({ "stepId": "projects" }))
            .await);
        assert_eq!(saved, json!({ "seenVersion": 1, "steps": ["projects"] }));
        ok(person
            .put(&server, PATH, json!({ "stepId": "balance" }))
            .await);
        let again = ok(person
            .put(&server, PATH, json!({ "stepId": "balance" }))
            .await);
        assert_eq!(again["steps"], json!(["balance", "projects"]));
        assert_eq!(show(&server, &mut person).await, again);
        assert_eq!(count(&ctx, "tour_steps_seen").await, 2);
        assert_eq!(
            show(&server, &mut other).await,
            json!({ "seenVersion": 0, "steps": [] })
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_step_the_server_does_not_know_is_refused_and_nothing_is_saved() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut person = sign_up(&server, "person@example.org").await;
        for id in ["billing", "", "Balance", "balance ", &"x".repeat(500)] {
            person
                .put(&server, PATH, json!({ "stepId": id }))
                .await
                .refused(400, "unknown_step");
        }
        for body in [
            json!({}),
            json!({ "skip": false }),
            json!({ "markAllSeen": false }),
            json!({ "stepId": "help", "skip": true }),
            json!({ "skip": true, "markAllSeen": true }),
            json!({ "stepId": 5 }),
            json!({ "stepId": "help", "extra": 1 }),
            json!(null),
        ] {
            person
                .put(&server, PATH, body)
                .await
                .refused(400, "invalid_request");
        }
        assert_eq!(count(&ctx, "tour_progress").await, 0);
        assert_eq!(count(&ctx, "tour_steps_seen").await, 0);
        assert_eq!(
            show(&server, &mut person).await,
            json!({ "seenVersion": 0, "steps": [] })
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn skipping_counts_as_done_and_marking_everything_seen_does_not_skip() {
    environment();
    request::<App, _, _>(|server, _ctx| async move {
        let mut leaver = sign_up(&server, "leaver@example.org").await;
        let skipped = ok(leaver.put(&server, PATH, json!({ "skip": true })).await);
        assert_eq!(skipped["seenVersion"], 1);
        assert_eq!(skipped["steps"], json!(ALL));
        let at = skipped["dismissedAt"].as_str().unwrap().to_owned();
        assert!(chrono::DateTime::parse_from_rfc3339(&at).is_ok());
        assert!(at.ends_with('Z'));
        let twice = ok(leaver.put(&server, PATH, json!({ "skip": true })).await);
        assert_eq!(twice["dismissedAt"], at.as_str());
        assert_eq!(show(&server, &mut leaver).await, twice);

        let mut finisher = sign_up(&server, "finisher@example.org").await;
        ok(finisher
            .put(&server, PATH, json!({ "stepId": "balance" }))
            .await);
        let done = ok(finisher
            .put(&server, PATH, json!({ "markAllSeen": true }))
            .await);
        assert_eq!(done, json!({ "seenVersion": 1, "steps": ALL }));
    })
    .await;
}
