//! Monthly archives: what is in the file, and when rows may leave the database.

use std::{io::Read, path::Path};

use arknox_api::{
    activity::archives::{self, BATCH},
    app::App,
    jobs::{self, Outcome, Schedule, MAX_ATTEMPTS},
    models::jobs::Model as Job,
};
use loco_rs::{app::AppContext, testing::prelude::*};
use sea_orm::{ConnectionTrait, Statement, TransactionTrait};
use serde_json::{json, Value};
use serial_test::serial;
use sha2::{Digest, Sha256};

use super::support::{archive, broken, clear, month, old_month, text};
use crate::requests::{
    admin::support::{environment, sql, Browser},
    billing::support::{admin, audits, count, number, ok, owner},
};

async fn key(ctx: &AppContext, version: i32) -> String {
    let pid = text(ctx, "SELECT pid::text FROM activity_archives").await;
    format!("activity/{pid}-{version}.zip")
}

async fn stored(ctx: &AppContext, version: i32) -> bool {
    let key = key(ctx, version).await;
    ctx.storage.exists(Path::new(&key)).await.unwrap()
}

async fn status(ctx: &AppContext) -> String {
    text(ctx, "SELECT status FROM activity_archives").await
}

fn entry(zip: &[u8], name: &str) -> String {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(zip)).unwrap();
    let mut out = String::new();
    zip.by_name(name).unwrap().read_to_string(&mut out).unwrap();
    out
}

fn sha(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .fold(String::new(), |text, byte| text + &format!("{byte:02x}"))
}

async fn archive_now(server: &loco_rs::TestServer, owner: &mut Browser, name: &str) -> Value {
    ok(owner
        .post(
            server,
            &admin(&format!("activity/months/{name}/archive")),
            json!({}),
        )
        .await)
}

#[tokio::test]
#[serial]
async fn a_due_month_becomes_one_checked_zip_and_only_then_its_rows_go() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        clear(&ctx).await;
        // More than two batches of 5,000.
        let rows = 2 * i32::try_from(BATCH).unwrap() + 3;
        let old = old_month(&ctx, 5, rows).await;
        let kept = old_month(&ctx, 1, 2).await;
        Box::pin(archives::start_due(&ctx)).await.unwrap();

        assert_eq!(count(&ctx, "activity_events").await, 2);
        let shown = month(&server, &mut owner, &old).await;
        assert_eq!(
            (&shown["status"], &shown["rowsHeld"]),
            (&json!("ready"), &json!(0))
        );
        assert_eq!(shown["file"]["rows"], json!(rows));
        assert_eq!(shown["file"]["version"], json!(1));
        assert_eq!(month(&server, &mut owner, &kept).await["status"], "none");

        let file: Vec<u8> = ctx
            .storage
            .download(Path::new(&key(&ctx, 1).await))
            .await
            .unwrap();
        assert_eq!(shown["file"]["size"], json!(file.len()));
        assert_eq!(shown["file"]["sha256"], json!(sha(&file)));
        let csv = entry(&file, &format!("activity-{old}.csv"));
        assert_eq!(csv.lines().count(), usize::try_from(rows).unwrap() + 1);
        assert_eq!(
            csv.lines().next().unwrap(),
            "pid,event,count,first_at,last_at,actor_kind,actor_pid,organization_pid,\
             subject_pid,network,country,device,over_limit"
        );
        assert!(csv
            .lines()
            .nth(1)
            .unwrap()
            .contains(",203.0.113.0/24,IN,chrome/windows,false"));
        let manifest: Value = serde_json::from_str(&entry(&file, "manifest.json")).unwrap();
        assert_eq!(
            manifest,
            json!({ "format": 1, "month": old, "version": 1, "last": true, "timeZone": "UTC",
                "file": format!("activity-{old}.csv"), "rows": rows, "bytes": csv.len(),
                "sha256": sha(csv.as_bytes()) })
        );
        assert_eq!(audits(&ctx, "activity_archive_created").await, 1);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn the_days_to_keep_decide_when_a_month_is_due() {
    environment();
    request::<App, _, _>(|_server, ctx| async move {
        clear(&ctx).await;
        // Three months back is 59 to 92 days over.
        sql(&ctx, "UPDATE activity_settings SET keep_days = 100").await;
        old_month(&ctx, 3, 4).await;
        Box::pin(archives::start_due(&ctx)).await.unwrap();
        assert_eq!(count(&ctx, "activity_events").await, 4);
        assert_eq!(count(&ctx, "activity_archives").await, 0);
        sql(&ctx, "UPDATE activity_settings SET keep_days = 30").await;
        Box::pin(archives::start_due(&ctx)).await.unwrap();
        assert_eq!(count(&ctx, "activity_events").await, 0);
        assert_eq!(status(&ctx).await, "ready");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn the_daily_run_archives_and_the_monthly_run_stands_behind_it() {
    environment();
    request::<App, _, _>(|_server, ctx| async move {
        for schedule in [Schedule::Daily, Schedule::Monthly] {
            clear(&ctx).await;
            sql(&ctx, "TRUNCATE activity_archives CASCADE").await;
            sql(&ctx, "DELETE FROM jobs").await;
            old_month(&ctx, 5, 3).await;
            jobs::run_schedule(&ctx, schedule).await.unwrap();
            assert_eq!(count(&ctx, "activity_events").await, 0, "{schedule:?}");
            assert_eq!(status(&ctx).await, "ready");
        }
        // Both on one day archive a month once.
        jobs::run_schedule(&ctx, Schedule::Daily).await.unwrap();
        assert_eq!(
            text(&ctx, "SELECT version::text FROM activity_archives").await,
            "1"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_file_that_is_missing_or_changed_keeps_every_row() {
    environment();
    request::<App, _, _>(|_server, ctx| async move {
        clear(&ctx).await;
        let name = old_month(&ctx, 5, 3).await;
        archive(&ctx, &name).await.unwrap();
        // Back to the moment between the file and the clearing.
        old_month(&ctx, 5, 3).await;
        sql(&ctx, "UPDATE activity_archives SET rows_removed_at = NULL").await;
        let key = key(&ctx, 1).await;
        let path = Path::new(&key);
        let good: Vec<u8> = ctx.storage.download(path).await.unwrap();

        let mut changed = good.clone();
        let middle = changed.len() / 2;
        changed[middle] ^= 1;
        ctx.storage.upload(path, &changed.into()).await.unwrap();
        let err = archive(&ctx, &name).await.unwrap_err();
        assert_eq!(err.to_string(), "archive_check_failed");
        ctx.storage.delete(path).await.unwrap();
        let err = archive(&ctx, &name).await.unwrap_err();
        assert_eq!(err.to_string(), "storage_failed");
        assert_eq!(count(&ctx, "activity_events").await, 3);

        // More rows than the file has are not taken for archived either.
        ctx.storage.upload(path, &good.into()).await.unwrap();
        old_month(&ctx, 5, 1).await;
        let err = archive(&ctx, &name).await.unwrap_err();
        assert_eq!(err.to_string(), "archive_check_failed");
        assert_eq!(count(&ctx, "activity_events").await, 4);
        sql(
            &ctx,
            "ALTER TABLE activity_events DISABLE TRIGGER activity_events_keep_recent",
        )
        .await;
        sql(
            &ctx,
            "DELETE FROM activity_events WHERE id = (SELECT max(id) FROM activity_events)",
        )
        .await;
        sql(
            &ctx,
            "ALTER TABLE activity_events ENABLE TRIGGER activity_events_keep_recent",
        )
        .await;
        archive(&ctx, &name).await.unwrap();
        assert_eq!(count(&ctx, "activity_events").await, 0);
    })
    .await;
}

/// Runs a job until its last try.
async fn give_up(ctx: &AppContext, pid: uuid::Uuid) {
    for _ in 1..MAX_ATTEMPTS {
        assert_ne!(jobs::run(ctx, pid).await.unwrap(), Outcome::Failed);
    }
    assert_eq!(jobs::run(ctx, pid).await.unwrap(), Outcome::Failed);
}

#[tokio::test]
#[serial]
async fn an_archive_that_keeps_failing_is_written_down_shown_and_tried_again() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        clear(&ctx).await;
        let name = old_month(&ctx, 5, 3).await;
        let job = Job::insert(&ctx.db, "activity.archive", json!({ "month": name }), None)
            .await
            .unwrap();
        give_up(&broken(&ctx), job).await;
        let shown = month(&server, &mut owner, &name).await;
        assert_eq!(shown["status"], "failed");
        assert_eq!(shown["rowsHeld"], 3);
        assert_eq!(audits(&ctx, "activity_archive_failed").await, 1);
        let summary = ok(owner.get(&server, &admin("jobs/summary")).await);
        assert_eq!(summary["activity"]["failedMonths"], 1);
        assert_eq!(
            text(&ctx, "SELECT last_error FROM jobs WHERE status = 'failed'").await,
            "storage_failed"
        );
        Box::pin(archives::start_due(&ctx)).await.unwrap();
        assert_eq!(status(&ctx).await, "ready");
        assert_eq!(count(&ctx, "activity_events").await, 0);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_month_within_its_days_is_only_copied_and_the_last_archive_replaces_the_copy() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        clear(&ctx).await;
        sql(&ctx, "UPDATE activity_settings SET keep_days = 100").await;
        let name = old_month(&ctx, 3, 4).await;
        archive_now(&server, &mut owner, &name).await;
        let copied = month(&server, &mut owner, &name).await;
        assert_eq!(copied["status"], "copy_only");
        assert_eq!(
            (&copied["rowsHeld"], &copied["file"]["rows"]),
            (&json!(4), &json!(4))
        );
        assert_eq!(copied["file"]["version"], 1);
        assert!(copied["archiveOn"].is_string());

        // The daily run leaves it alone until its days are over.
        Box::pin(archives::start_due(&ctx)).await.unwrap();
        assert_eq!(
            month(&server, &mut owner, &name).await["file"],
            copied["file"]
        );

        // A second copy takes the place of the first.
        old_month(&ctx, 3, 1).await;
        archive_now(&server, &mut owner, &name).await;
        let again = month(&server, &mut owner, &name).await;
        assert_eq!(again["status"], "copy_only");
        assert_eq!(
            (&again["rowsHeld"], &again["file"]["rows"]),
            (&json!(5), &json!(5))
        );
        assert_eq!(
            (stored(&ctx, 1).await, stored(&ctx, 2).await),
            (false, true)
        );

        sql(&ctx, "UPDATE activity_settings SET keep_days = 30").await;
        Box::pin(archives::start_due(&ctx)).await.unwrap();
        let done = month(&server, &mut owner, &name).await;
        assert_eq!(done["status"], "ready");
        assert_eq!(
            (&done["rowsHeld"], &done["file"]["rows"]),
            (&json!(0), &json!(5))
        );
        assert_eq!(done["file"]["version"], 3);
        assert_eq!(
            (stored(&ctx, 2).await, stored(&ctx, 3).await),
            (false, true)
        );
        assert_eq!(audits(&ctx, "activity_archive_created").await, 3);
        assert_eq!(
            text(
                &ctx,
                "SELECT string_agg(target || (staff_id IS NOT NULL)::text, ',' ORDER BY id) \
                 FROM audit_logs WHERE action = 'activity_archive_created'"
            )
            .await,
            format!("{name} v1 copy_onlytrue,{name} v2 copy_onlytrue,{name} v3 readyfalse")
        );
        owner
            .post(
                &server,
                &admin(&format!("activity/months/{name}/archive")),
                json!({}),
            )
            .await
            .refused(409, "nothing_to_archive");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn this_months_copy_leaves_every_row() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        clear(&ctx).await;
        let name = old_month(&ctx, 0, 2).await;
        archive_now(&server, &mut owner, &name).await;
        assert_eq!(
            month(&server, &mut owner, &name).await["status"],
            "copy_only"
        );
        assert_eq!(count(&ctx, "activity_events").await, 2);
        for (path, code) in [
            ("2020-01", "nothing_to_archive"),
            ("2999-01", "nothing_to_archive"),
        ] {
            owner
                .post(
                    &server,
                    &admin(&format!("activity/months/{path}/archive")),
                    json!({}),
                )
                .await
                .refused(409, code);
        }
        owner
            .post(&server, &admin("activity/months/2026-1/archive"), json!({}))
            .await
            .refused(404, "not_found");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_failed_new_copy_keeps_the_older_file() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        clear(&ctx).await;
        let name = old_month(&ctx, 1, 2).await;
        archive_now(&server, &mut owner, &name).await;
        let first = month(&server, &mut owner, &name).await;
        sql(&ctx, "UPDATE activity_archives SET status = 'running'").await;
        let job = Job::insert(&ctx.db, "activity.archive", json!({ "month": name }), None)
            .await
            .unwrap();
        give_up(&broken(&ctx), job).await;
        let failed = month(&server, &mut owner, &name).await;
        assert_eq!(failed["status"], "failed");
        assert_eq!(failed["file"], first["file"]);
        assert_eq!(failed["pid"], first["pid"]);
        assert!(stored(&ctx, 1).await);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_last_file_is_never_written_again_once_rows_started_to_go() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        clear(&ctx).await;
        let name = old_month(&ctx, 5, 3).await;
        archive(&ctx, &name).await.unwrap();
        let file = month(&server, &mut owner, &name).await["file"].clone();
        // As if the job died after two of the three rows.
        old_month(&ctx, 5, 1).await;
        sql(&ctx, "UPDATE activity_archives SET rows_removed_at = NULL").await;
        archive_now(&server, &mut owner, &name).await;
        let shown = month(&server, &mut owner, &name).await;
        assert_eq!(
            (&shown["status"], &shown["rowsHeld"]),
            (&json!("ready"), &json!(0))
        );
        assert_eq!(shown["file"], file);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn one_month_is_never_archived_and_deleted_at_once() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        clear(&ctx).await;
        let name = old_month(&ctx, 5, 3).await;
        let other = ctx.db.begin().await.unwrap();
        let taken = format!(
            "SELECT pg_advisory_xact_lock({}, {})",
            0x0AC7,
            name.replace('-', "")
        );
        other.execute_unprepared(&taken).await.unwrap();
        let err = archive(&ctx, &name).await.unwrap_err();
        assert_eq!(err.to_string(), "month_busy");
        let code = crate::requests::billing::support::fresh_code(&ctx).await;
        owner
            .post(
                &server,
                &admin("activity/deletions"),
                json!({ "months": [name], "code": code }),
            )
            .await
            .refused(409, "month_busy");
        owner
            .post(
                &server,
                &admin(&format!("activity/months/{name}/archive")),
                json!({}),
            )
            .await
            .refused(409, "month_busy");
        assert_eq!(audits(&ctx, "activity_delete_started").await, 0);
        other.rollback().await.unwrap();
        archive(&ctx, &name).await.unwrap();
        assert_eq!(count(&ctx, "activity_events").await, 0);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn files_are_deleted_by_themselves_only_when_an_owner_set_a_limit() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        clear(&ctx).await;
        let old = old_month(&ctx, 14, 2).await;
        // Older still, but its file is new.
        let newer = old_month(&ctx, 20, 2).await;
        Box::pin(archives::start_due(&ctx)).await.unwrap();
        Box::pin(archives::start_due(&ctx)).await.unwrap();
        assert_eq!(audits(&ctx, "activity_delete_started").await, 0);
        assert_eq!(month(&server, &mut owner, &old).await["status"], "ready");
        sql(
            &ctx,
            "UPDATE activity_settings SET archive_keep_months = 12",
        )
        .await;
        sql(
            &ctx,
            &format!(
                "UPDATE activity_archives SET stored_at = now() - interval '13 months' \
                 WHERE month = '{old}-01'"
            ),
        )
        .await;
        Box::pin(archives::start_due(&ctx)).await.unwrap();
        assert_eq!(month(&server, &mut owner, &old).await["status"], "deleted");
        assert_eq!(month(&server, &mut owner, &newer).await["status"], "ready");
        assert_eq!(
            number(
                &ctx,
                "SELECT count(*) FROM audit_logs WHERE action IN \
                 ('activity_delete_started', 'activity_delete_completed') \
                 AND staff_id IS NULL"
            )
            .await,
            2
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_finished_job_gives_its_month_back_at_once() {
    environment();
    request::<App, _, _>(|_server, ctx| async move {
        clear(&ctx).await;
        let name = old_month(&ctx, 0, 2).await;
        sql(
            &ctx,
            &format!("INSERT INTO activity_archives (month) VALUES ('{name}-01')"),
        )
        .await;
        // A connection in hand looks before a lock left to a later clean-up could go.
        let watching = ctx.db.begin().await.unwrap();
        for _ in 0..40 {
            archive(&ctx, &name).await.unwrap();
            let held = Statement::from_string(
                watching.get_database_backend(),
                "SELECT count(*) FROM pg_locks WHERE locktype = 'advisory' \
                 AND database = (SELECT oid FROM pg_database WHERE datname = current_database())",
            );
            let held: i64 = watching
                .query_one_raw(held)
                .await
                .unwrap()
                .unwrap()
                .try_get_by_index(0)
                .unwrap();
            assert_eq!(held, 0);
        }
        assert_eq!(status(&ctx).await, "copy_only");
    })
    .await;
}
