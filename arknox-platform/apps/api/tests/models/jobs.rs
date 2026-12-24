use arknox_api::{
    app::App,
    jobs::{self, Kind, NewJob, Outcome, Schedule, JOB_FAILED, KEEP_DONE_DAYS, MAX_ATTEMPTS},
    models::jobs::{Claim, Column, Entity, Model},
};
use loco_rs::{app::AppContext, testing::prelude::*, Error};
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter, TransactionTrait};
use serde_json::json;
use serial_test::serial;
use uuid::Uuid;

use super::billing_support::{number, run};

async fn context() -> AppContext {
    let ctx = boot_test::<App>().await.unwrap().app_context;
    run(&ctx.db, "DELETE FROM jobs").await;
    ctx
}

async fn job(ctx: &AppContext, pid: Uuid) -> Model {
    Model::find_by_pid(&ctx.db, pid).await.unwrap().unwrap()
}

#[tokio::test]
#[serial]
async fn a_job_is_written_with_the_change_or_not_at_all() {
    let ctx = context().await;
    let txn = ctx.db.begin().await.unwrap();
    jobs::enqueue(&txn, NewJob::new(Kind::BillingAutopay))
        .await
        .unwrap();
    txn.rollback().await.unwrap();
    assert_eq!(number(&ctx.db, "SELECT count(*) FROM jobs").await, 0);

    let txn = ctx.db.begin().await.unwrap();
    let pid = jobs::enqueue(&txn, NewJob::new(Kind::BillingAutopay))
        .await
        .unwrap();
    txn.commit().await.unwrap();
    let written = job(&ctx, pid).await;
    assert_eq!(
        (written.status.as_str(), written.attempts, written.sent_at),
        ("queued", 0, None)
    );
    assert_eq!(written.args, json!({}));
}

#[tokio::test]
#[serial]
async fn a_unique_key_writes_one_job() {
    let ctx = context().await;
    let first = jobs::enqueue(&ctx.db, NewJob::new(Kind::BillingAutopay).unique("k:1"))
        .await
        .unwrap();
    let second = jobs::enqueue(&ctx.db, NewJob::new(Kind::BillingAutopay).unique("k:1"))
        .await
        .unwrap();
    assert_eq!(first, second);
    assert_eq!(number(&ctx.db, "SELECT count(*) FROM jobs").await, 1);
}

#[tokio::test]
#[serial]
async fn the_daily_run_pays_once_however_often_it_is_called() {
    let ctx = context().await;
    jobs::run_schedule(&ctx, Schedule::Daily).await.unwrap();
    jobs::run_schedule(&ctx, Schedule::Daily).await.unwrap();
    let rows = number(&ctx.db, "SELECT count(*) FROM jobs").await;
    // Monthly service bills, auto-pay, the clean-up, payment reminders, the birthday run and
    // the due archives of the activity log, once each.
    assert_eq!(rows, 6, "the second run must not add a job");
    let pid = Entity::find()
        .filter(Column::Kind.eq(Kind::BillingAutopay.name()))
        .one(&ctx.db)
        .await
        .unwrap()
        .unwrap()
        .pid;
    let done = job(&ctx, pid).await;
    assert_eq!(done.kind, "billing.autopay");
    assert_eq!((done.status.as_str(), done.attempts), ("done", 1));
    assert!(done.sent_at.is_some() && done.finished_at.is_some());
    assert!(done.unique_key.unwrap().starts_with("billing.autopay:"));

    assert_eq!(jobs::run(&ctx, pid).await.unwrap(), Outcome::Skipped);
    assert_eq!(
        job(&ctx, pid).await.attempts,
        1,
        "a finished job does not run again"
    );
    assert_eq!(
        jobs::run(&ctx, Uuid::new_v4()).await.unwrap(),
        Outcome::Skipped
    );
}

#[tokio::test]
#[serial]
async fn an_unknown_kind_fails_and_staff_can_retry_it() {
    let ctx = context().await;
    let pid = Model::insert(&ctx.db, "no.such.kind", json!({}), None)
        .await
        .unwrap();
    assert_eq!(jobs::run(&ctx, pid).await.unwrap(), Outcome::Failed);
    let failed = job(&ctx, pid).await;
    assert_eq!(failed.status, "failed");
    assert_eq!(failed.last_error.as_deref(), Some("unknown_kind"));
    assert_eq!(jobs::run(&ctx, pid).await.unwrap(), Outcome::Skipped);

    jobs::retry(&ctx, pid).await.unwrap();
    let again = job(&ctx, pid).await;
    assert_eq!((again.status.as_str(), again.attempts), ("failed", 1));
    assert!(jobs::retry(&ctx, Uuid::new_v4()).await.is_err());
}

#[tokio::test]
#[serial]
async fn a_running_job_is_taken_over_only_when_silent() {
    let ctx = context().await;
    let pid = Model::insert(&ctx.db, Kind::BillingAutopay.name(), json!({}), None)
        .await
        .unwrap();
    let Claim::Taken(running) = Model::claim(&ctx.db, pid).await.unwrap() else {
        panic!("a queued job is taken");
    };
    assert!(matches!(
        Model::claim(&ctx.db, pid).await.unwrap(),
        Claim::Busy
    ));
    assert_eq!(jobs::run(&ctx, pid).await.unwrap(), Outcome::Busy);

    run(
        &ctx.db,
        "UPDATE jobs SET started_at = now() - interval '16 minutes'",
    )
    .await;
    let Claim::Taken(again) = Model::claim(&ctx.db, pid).await.unwrap() else {
        panic!("a silent job is taken over");
    };
    assert_eq!(again.attempts, 2);
    running.release(&ctx.db, "late").await.unwrap();
    let kept = job(&ctx, pid).await;
    assert_eq!(
        (kept.status.as_str(), kept.last_error),
        ("running", None),
        "only the delivery holding the claim may finish it"
    );
    again.release(&ctx.db, "boom").await.unwrap();
    let released = job(&ctx, pid).await;
    assert_eq!(released.status, "queued");
    assert_eq!(released.last_error.as_deref(), Some("boom"));
    assert_eq!(released.finished_at, None);
    assert!(
        released.sent_at.is_some(),
        "a retry under way counts as sent"
    );
}

#[tokio::test]
#[serial]
async fn a_job_that_keeps_crashing_is_failed() {
    let ctx = context().await;
    let pid = Model::insert(&ctx.db, Kind::BillingAutopay.name(), json!({}), None)
        .await
        .unwrap();
    run(
        &ctx.db,
        &format!("UPDATE jobs SET attempts = {MAX_ATTEMPTS} WHERE pid = '{pid}'"),
    )
    .await;
    assert_eq!(jobs::run(&ctx, pid).await.unwrap(), Outcome::Failed);
    let failed = job(&ctx, pid).await;
    assert_eq!(failed.status, "failed");
    assert_eq!(failed.last_error.as_deref(), Some("abandoned"));
}

#[tokio::test]
#[serial]
async fn the_last_attempt_marks_the_job_failed() {
    let ctx = context().await;
    let pid = Model::insert(&ctx.db, Kind::BillingAutopay.name(), json!({}), None)
        .await
        .unwrap();
    let Claim::Taken(taken) = Model::claim(&ctx.db, pid).await.unwrap() else {
        panic!("a queued job is taken");
    };
    taken.mark_failed(&ctx.db, &"x".repeat(900)).await.unwrap();
    let failed = job(&ctx, pid).await;
    assert_eq!(failed.status, "failed");
    assert_eq!(failed.last_error.map(|error| error.len()), Some(500));
}

#[tokio::test]
#[serial]
async fn the_sweep_sends_only_jobs_whose_delivery_was_lost() {
    let ctx = context().await;
    let lost = Model::insert(&ctx.db, Kind::BillingAutopay.name(), json!({}), None)
        .await
        .unwrap();
    let fresh = Model::insert(&ctx.db, Kind::BillingAutopay.name(), json!({}), None)
        .await
        .unwrap();
    run(
        &ctx.db,
        &format!("UPDATE jobs SET created_at = now() - interval '2 hours' WHERE pid = '{lost}'"),
    )
    .await;
    jobs::run_schedule(&ctx, Schedule::Sweep).await.unwrap();
    assert_eq!(job(&ctx, lost).await.status, "done");
    assert_eq!(job(&ctx, fresh).await.status, "queued");
}

#[tokio::test]
#[serial]
async fn the_daily_run_deletes_only_old_done_jobs() {
    let ctx = context().await;
    let mut pids = Vec::new();
    for _ in 0..5 {
        pids.push(
            Model::insert(&ctx.db, Kind::BillingAutopay.name(), json!({}), None)
                .await
                .unwrap(),
        );
    }
    let [old_done, new_done, old_failed, old_queued, old_running] = pids[..] else {
        unreachable!()
    };
    let old = format!("now() - interval '{} days'", KEEP_DONE_DAYS + 1);
    let recent = format!("now() - interval '{} days'", KEEP_DONE_DAYS - 1);
    for (pid, status, finished) in [
        (old_done, "done", old.as_str()),
        (new_done, "done", recent.as_str()),
        (old_failed, "failed", old.as_str()),
        (old_queued, "queued", "NULL"),
        (old_running, "running", "NULL"),
    ] {
        run(
            &ctx.db,
            &format!(
                "UPDATE jobs SET status = '{status}', finished_at = {finished}, \
                 created_at = {old}, sent_at = now(), started_at = now() WHERE pid = '{pid}'"
            ),
        )
        .await;
    }

    jobs::run_schedule(&ctx, Schedule::Daily).await.unwrap();

    assert!(Model::find_by_pid(&ctx.db, old_done)
        .await
        .unwrap()
        .is_none());
    for kept in [new_done, old_failed, old_queued, old_running] {
        assert!(
            Model::find_by_pid(&ctx.db, kept).await.unwrap().is_some(),
            "only done jobs past the limit go"
        );
    }
    let cleanup = Entity::find()
        .filter(Column::Kind.eq(Kind::JobsCleanup.name()))
        .one(&ctx.db)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(cleanup.status, "done");
    assert!(cleanup.unique_key.unwrap().starts_with("jobs.cleanup:"));
}

#[tokio::test]
#[serial]
async fn a_cleanup_with_nothing_old_deletes_nothing() {
    let ctx = context().await;
    let pid = Model::insert(&ctx.db, Kind::BillingAutopay.name(), json!({}), None)
        .await
        .unwrap();
    run(
        &ctx.db,
        &format!("UPDATE jobs SET status = 'done', finished_at = now() WHERE pid = '{pid}'"),
    )
    .await;
    assert_eq!(jobs::cleanup(&ctx).await.unwrap(), 0);
    assert!(Model::find_by_pid(&ctx.db, pid).await.unwrap().is_some());
}

#[tokio::test]
#[serial]
async fn a_newer_link_mail_closes_the_waiting_one_for_the_same_person() {
    let ctx = context().await;
    let (person, other) = (Uuid::new_v4(), Uuid::new_v4());
    let first = jobs::enqueue_replacing(&ctx.db, NewJob::staff_link(person))
        .await
        .unwrap();
    let elsewhere = jobs::enqueue_replacing(&ctx.db, NewJob::staff_link(other))
        .await
        .unwrap();
    let second = jobs::enqueue_replacing(&ctx.db, NewJob::staff_link(person))
        .await
        .unwrap();

    let closed = job(&ctx, first).await;
    assert_eq!(closed.status, "done");
    assert_eq!(closed.last_error.as_deref(), Some("superseded"));
    assert_eq!(jobs::run(&ctx, first).await.unwrap(), Outcome::Skipped);
    assert_eq!(job(&ctx, second).await.status, "queued");
    assert_eq!(job(&ctx, elsewhere).await.status, "queued");
    assert_eq!(job(&ctx, second).await.args, json!({ "staff": person }));
}

#[test]
fn only_fixed_codes_reach_the_job_row() {
    for code in jobs::ERROR_CODES {
        assert_eq!(jobs::error_code(&Error::Message(code.to_owned())), code);
    }
    let detailed =
        Error::Message("could not read a stored file: files/meher@example.org".to_owned());
    assert_eq!(jobs::error_code(&detailed), JOB_FAILED);
    assert_eq!(jobs::error_code(&Error::NotFound), JOB_FAILED);
}

#[tokio::test]
#[serial]
async fn a_failure_stores_its_code_and_never_its_text() {
    let ctx = context().await;
    let pid = Model::insert(&ctx.db, Kind::MailAccountVerify.name(), json!({}), None)
        .await
        .unwrap();
    run(
        &ctx.db,
        &format!(
            "UPDATE jobs SET attempts = {} WHERE pid = '{pid}'",
            MAX_ATTEMPTS - 1
        ),
    )
    .await;
    assert_eq!(jobs::run(&ctx, pid).await.unwrap(), Outcome::Failed);
    let failed = job(&ctx, pid).await;
    assert_eq!(failed.status, "failed");
    assert_eq!(failed.last_error.as_deref(), Some("job_args_invalid"));
}

#[tokio::test]
#[serial]
async fn a_timed_run_that_cannot_be_recorded_still_runs() {
    let ctx = context().await;
    run(
        &ctx.db,
        "ALTER TABLE schedule_runs RENAME TO schedule_runs_away",
    )
    .await;
    let outcome = jobs::run_schedule(&ctx, Schedule::Daily).await;
    run(
        &ctx.db,
        "ALTER TABLE schedule_runs_away RENAME TO schedule_runs",
    )
    .await;
    outcome.unwrap();
    let autopay = Entity::find()
        .filter(Column::Kind.eq(Kind::BillingAutopay.name()))
        .one(&ctx.db)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(autopay.status, "done");
    // The clean-up also prunes the runs, so it failed on the missing table: a database
    // error is stored as the plain code, its text stays in the log.
    let cleanup = Entity::find()
        .filter(Column::Kind.eq(Kind::JobsCleanup.name()))
        .one(&ctx.db)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        (cleanup.status.as_str(), cleanup.last_error.as_deref()),
        ("queued", Some(JOB_FAILED))
    );
}

#[tokio::test]
#[serial]
async fn the_staff_list_has_its_index() {
    let ctx = context().await;
    assert_eq!(
        number(
            &ctx.db,
            "SELECT count(*) FROM pg_indexes WHERE tablename = 'jobs' \
             AND indexname = 'jobs_status_newest_idx'"
        )
        .await,
        1
    );
}
