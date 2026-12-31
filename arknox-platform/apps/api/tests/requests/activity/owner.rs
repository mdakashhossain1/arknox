//! What the Owner reads and does with the log, and who cannot.

use arknox_api::{
    activity::archives::{self, Month},
    app::App,
    billing::Actor,
    jobs::{self, MAX_ATTEMPTS},
    staff_access::Role,
};
use loco_rs::{app::AppContext, testing::prelude::*, TestServer};
use sea_orm::{ConnectionTrait, TransactionTrait};
use serde_json::{json, Value};
use serial_test::serial;

use super::support::{
    archive, broken, clear, month, months, old_month, owner_row, text, Visitor, CHROME, CLIENT,
};
use crate::requests::{
    admin::support::{backup_codes_of, environment, sql, wrong_code, Browser},
    billing::support::{admin, audits, count, customer, fresh_code, number, ok, owner, staff},
};

async fn settle(server: &TestServer, ctx: &AppContext, owner: &mut Browser, name: &str) -> String {
    archive(ctx, name).await.unwrap();
    month(server, owner, name).await["pid"]
        .as_str()
        .unwrap()
        .to_owned()
}

fn limits(keep_days: i32, files: Option<i32>, audit: Option<i32>, code: &str) -> Value {
    json!({ "keepDays": keep_days, "archiveKeepMonths": files, "auditKeepYears": audit,
        "code": code })
}

#[tokio::test]
#[serial]
async fn support_finance_and_strangers_find_nothing_here() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let mut support = staff(&server, &ctx, "support@example.org", Role::Support).await;
        let mut finance = staff(&server, &ctx, "finance@example.org", Role::Finance).await;
        clear(&ctx).await;
        let name = old_month(&ctx, 5, 2).await;
        let pid = settle(&server, &ctx, &mut owner, &name).await;
        let code = fresh_code(&ctx).await;
        for browser in [&mut support, &mut finance, &mut Browser::default()] {
            for path in [
                "activity",
                "activity/months",
                "activity/settings",
                "activity/downloads/x",
            ] {
                browser
                    .get(&server, &admin(path))
                    .await
                    .refused(404, "not_found");
            }
            browser
                .put(
                    &server,
                    &admin("activity/settings"),
                    limits(30, None, None, &code),
                )
                .await
                .refused(404, "not_found");
            for (path, body) in [
                (
                    "activity/deletions".to_owned(),
                    json!({ "months": [name], "code": code }),
                ),
                (
                    format!("activity/archives/{pid}/link"),
                    json!({ "code": code }),
                ),
                (format!("activity/months/{name}/archive"), json!({})),
            ] {
                browser
                    .post(&server, &admin(&path), body)
                    .await
                    .refused(404, "not_found");
            }
        }
        assert_eq!(month(&server, &mut owner, &name).await["status"], "ready");
        assert_eq!(
            number(&ctx, "SELECT keep_days::bigint FROM activity_settings").await,
            90
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn the_list_names_people_now_and_says_when_an_account_is_gone() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (_, organization) = customer(&server, CLIENT).await;
        Visitor::new("IN", CHROME).sign_in(&server, CLIENT).await;
        clear(&ctx).await;
        let mut away = Visitor::new("DE", CHROME);
        away.sign_in(&server, CLIENT).await;
        ok(owner.get(&server, &admin(&format!("clients/{organization}"))).await);

        let page = ok(owner.get(&server, &admin("activity")).await);
        let items = page["items"].as_array().unwrap();
        assert_eq!(items.len(), 3);
        let viewed = &items[0];
        assert_eq!(viewed["event"], "client_data_viewed");
        assert_eq!(viewed["actor"]["name"], "Test Person");
        assert_eq!(viewed["actor"]["kind"], "staff");
        assert_eq!(viewed["actor"]["gone"], false);
        assert_eq!(viewed["organization"]["name"], "Asha Studio");
        assert_eq!(viewed["subjectPid"], organization.as_str());
        assert!(viewed["network"].as_str().unwrap().ends_with("/24"));
        assert_eq!(viewed["count"], 1);
        let country = items
            .iter()
            .find(|item| item["event"] == "sign_in_new_country")
            .unwrap();
        assert_eq!(country["actor"]["name"], "Asha Studio");
        assert_eq!(country["country"], "DE");
        assert_eq!(country["device"], json!({ "browser": "chrome", "system": "windows" }));

        sql(
            &ctx,
            "UPDATE activity_events SET actor_pid = gen_random_uuid() WHERE actor_kind = 'customer'",
        )
        .await;
        let page = ok(owner.get(&server, &admin("activity?actor=customer")).await);
        for item in page["items"].as_array().unwrap() {
            assert_eq!(item["actor"]["gone"], true);
            assert_eq!(item["actor"].get("name"), None);
        }
    })
    .await;
}

#[tokio::test]
#[serial]
async fn the_list_filters_pages_and_ends_with_what_became_of_older_months() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        clear(&ctx).await;
        // From 8 months back: deleted, archived, nothing, incomplete, failed, running, copied,
        // and still here.
        let mut names = Vec::new();
        for ago in [8, 7, 5, 4, 3, 2, 1] {
            names.push(old_month(&ctx, ago, 1).await);
        }
        let set = |name: &str, status: &str| {
            format!(
                "INSERT INTO activity_archives (month, status, version, size, sha256, row_count, \
                 first_at, last_at, stored_at) \
                 VALUES ('{name}-01', '{status}', 1, 1, 'x', 1, now(), now(), now())"
            )
        };
        for (name, status) in names.iter().zip([
            "deleted",
            "ready",
            "delete_incomplete",
            "failed",
            "running",
            "copy_only",
        ]) {
            sql(&ctx, &set(name, status)).await;
        }
        let page = ok(owner.get(&server, &admin("activity")).await);
        let marks: Vec<(&str, &str)> = page["months"]
            .as_array()
            .unwrap()
            .iter()
            .map(|item| {
                (
                    item["month"].as_str().unwrap(),
                    item["mark"].as_str().unwrap(),
                )
            })
            .collect();
        let expected = [
            (names[4].as_str(), "running"),
            (names[3].as_str(), "failed"),
            (names[2].as_str(), "delete_incomplete"),
            (names[1].as_str(), "archived"),
            (names[0].as_str(), "deleted"),
        ];
        // This month and the sixth before it have no rows at all.
        assert_eq!(
            marks.iter().filter(|(_, mark)| *mark == "nothing").count(),
            2
        );
        let told: Vec<_> = marks
            .into_iter()
            .filter(|(_, mark)| *mark != "nothing")
            .collect();
        assert_eq!(told, expected);

        // Only the last page carries them, and only for the asked time.
        old_month(&ctx, 1, 45).await;
        let mut seen = Vec::new();
        let mut path = admin("activity?event=client_data_viewed");
        loop {
            let page = ok(owner.get(&server, &path).await);
            for item in page["items"].as_array().unwrap() {
                seen.push(item["pid"].as_str().unwrap().to_owned());
            }
            assert_eq!(page.get("next").is_some(), page.get("months").is_none());
            let Some(next) = page["next"].as_str() else {
                break;
            };
            path = admin(&format!("activity?event=client_data_viewed&cursor={next}"));
        }
        assert_eq!(seen.len(), 52);
        seen.sort_unstable();
        seen.dedup();
        assert_eq!(seen.len(), 52);
        let from = format!("{}-10T00:00:00Z", names[1]);
        let to = format!("{}-20T00:00:00Z", names[1]);
        let page = ok(owner
            .get(&server, &admin(&format!("activity?from={from}&to={to}")))
            .await);
        assert_eq!(page["items"], json!([]));
        assert_eq!(
            page["months"],
            json!([{ "month": names[1], "mark": "archived" }])
        );
        for wrong in ["event=bill", "actor=somebody", "organization=1", "cursor=x"] {
            owner
                .get(&server, &admin(&format!("activity?{wrong}")))
                .await
                .refused(400, "invalid_request");
        }
        owner
            .get(&server, &admin("activity?from=yesterday"))
            .await
            .refused(400, "invalid_range");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_month_shows_its_rows_their_size_and_its_first_and_last_time() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        clear(&ctx).await;
        let name = old_month(&ctx, 5, 3).await;
        let live = month(&server, &mut owner, &name).await;
        assert_eq!(
            (&live["status"], &live["rowsHeld"]),
            (&json!("none"), &json!(3))
        );
        assert!(live["heldSize"].as_i64().unwrap() > 300);
        assert!(live["firstAt"]
            .as_str()
            .unwrap()
            .starts_with(&format!("{name}-01T00:00:00")));
        assert!(live["lastAt"]
            .as_str()
            .unwrap()
            .starts_with(&format!("{name}-01T00:02:00")));
        assert_eq!((live.get("pid"), live.get("file")), (None, None));
        settle(&server, &ctx, &mut owner, &name).await;
        let done = month(&server, &mut owner, &name).await;
        assert_eq!(
            (&done["rowsHeld"], &done["heldSize"]),
            (&json!(0), &json!(0))
        );
        assert_eq!(done["firstAt"], live["firstAt"]);
        assert_eq!(done["lastAt"], live["lastAt"]);
        assert!(done["file"]["archivedAt"].is_string());
        assert_eq!(months(&server, &mut owner).await.len(), 1);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn the_limits_change_only_within_bounds_and_with_a_fresh_code() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let path = admin("activity/settings");
        let shown = ok(owner.get(&server, &path).await);
        assert_eq!(shown["keepDays"], 90);
        assert_eq!(shown["archiveKeepMonths"], Value::Null);
        assert_eq!(shown["auditKeepYears"], Value::Null);

        let code = fresh_code(&ctx).await;
        for wrong in [
            limits(29, None, None, &code),
            limits(366, None, None, &code),
            limits(90, Some(2), None, &code),
            limits(90, None, Some(0), &code),
            json!({ "keepDays": 90, "code": code }),
        ] {
            owner
                .put(&server, &path, wrong)
                .await
                .refused(400, "invalid_request");
        }
        owner
            .put(&server, &path, limits(30, None, None, &wrong_code()))
            .await
            .refused(400, "invalid_code");
        assert_eq!(
            number(&ctx, "SELECT keep_days::bigint FROM activity_settings").await,
            90
        );
        assert_eq!(audits(&ctx, "activity_retention_changed").await, 0);

        for days in [30, 365] {
            let code = fresh_code(&ctx).await;
            ok(owner
                .put(&server, &path, limits(days, Some(24), Some(8), &code))
                .await);
        }
        // Saving the same again changes nothing and leaves no entry.
        let code = fresh_code(&ctx).await;
        ok(owner
            .put(&server, &path, limits(365, Some(24), Some(8), &code))
            .await);
        assert_eq!(audits(&ctx, "activity_retention_changed").await, 2);
        assert_eq!(
            text(
                &ctx,
                "SELECT target FROM audit_logs WHERE action = 'activity_retention_changed' \
                 ORDER BY id LIMIT 1"
            )
            .await,
            "keep_days: 90 -> 30; archive_keep_months: off -> 24; audit_keep_years: off -> 8"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn an_owner_deletes_a_month_with_a_code_and_the_audit_log_holds_both_ends() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        clear(&ctx).await;
        let old = old_month(&ctx, 6, 2).await;
        let live = old_month(&ctx, 3, 2).await;
        let kept = old_month(&ctx, 4, 2).await;
        let pid = settle(&server, &ctx, &mut owner, &old).await;
        let path = admin("activity/deletions");
        let body = |months: &[&String], code: &str| json!({ "months": months, "code": code });

        owner
            .post(&server, &path, body(&[&old], &wrong_code()))
            .await
            .refused(400, "invalid_code");
        assert_eq!(audits(&ctx, "activity_delete_started").await, 0);

        let code = fresh_code(&ctx).await;
        ok(owner
            .post(&server, &path, body(&[&old, &live], &code))
            .await);
        for name in [&old, &live] {
            let shown = month(&server, &mut owner, name).await;
            assert_eq!(shown["status"], "deleted");
            assert_eq!(shown["rowsHeld"], 0);
            assert!(shown["deletedAt"].is_string());
            assert_eq!(shown["deletable"], false);
            assert_eq!(shown.get("pid"), None);
        }
        // What the file was stays as history.
        assert_eq!(month(&server, &mut owner, &old).await["file"]["rows"], 2);
        let key = format!("activity/{pid}-1.zip");
        assert!(!ctx
            .storage
            .exists(std::path::Path::new(&key))
            .await
            .unwrap());
        assert_eq!(month(&server, &mut owner, &kept).await["rowsHeld"], 2);
        assert_eq!(
            text(
                &ctx,
                "SELECT string_agg(action || ' ' || target, ',' ORDER BY id) FROM audit_logs \
                 WHERE action LIKE 'activity_delete%' AND staff_id IS NOT NULL"
            )
            .await,
            [
                format!("activity_delete_started {old}"),
                format!("activity_delete_started {live}"),
                format!("activity_delete_completed {old}"),
                format!("activity_delete_completed {live}"),
            ]
            .join(",")
        );
        let code = fresh_code(&ctx).await;
        owner
            .post(&server, &path, body(&[&old], &code))
            .await
            .refused(409, "nothing_to_delete");
        let code = fresh_code(&ctx).await;
        owner
            .post(&server, &path, body(&[], &code))
            .await
            .refused(400, "invalid_request");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn the_last_thirty_days_cannot_be_deleted_by_anyone() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        clear(&ctx).await;
        let now = old_month(&ctx, 0, 1).await;
        let last = old_month(&ctx, 1, 1).await;
        let recent = number(
            &ctx,
            "SELECT (date_trunc('month', now() AT TIME ZONE 'UTC') + interval '30 days' \
             > (now() AT TIME ZONE 'UTC')::date)::int::bigint",
        )
        .await;
        let older = old_month(&ctx, 2, 1).await;
        let mut protected = vec![&now];
        if recent == 1 {
            protected.push(&last);
        }
        for name in protected {
            let code = fresh_code(&ctx).await;
            owner
                .post(
                    &server,
                    &admin("activity/deletions"),
                    // The older month of the same request stays too.
                    json!({ "months": [older, name], "code": code }),
                )
                .await
                .refused(409, "too_recent");
        }
        assert_eq!(count(&ctx, "activity_events").await, 3);
        assert_eq!(audits(&ctx, "activity_delete_started").await, 0);
        // The table refuses it too, whoever asks.
        sql(
            &ctx,
            "INSERT INTO activity_events (event, actor_kind, actor_pid, created_at) \
             VALUES ('data_exported', 'staff', gen_random_uuid(), now() - interval '29 days')",
        )
        .await;
        let refused = ctx
            .db
            .execute_unprepared("DELETE FROM activity_events WHERE event = 'data_exported'")
            .await;
        assert!(refused.unwrap_err().to_string().contains("are kept"));
        assert_eq!(count(&ctx, "activity_events").await, 4);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_backup_code_deletes_and_downloads_nothing() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        clear(&ctx).await;
        let name = old_month(&ctx, 5, 2).await;
        let pid = settle(&server, &ctx, &mut owner, &name).await;
        let code = fresh_code(&ctx).await;
        let made = ok(owner
            .post(
                &server,
                &admin("account/backup-codes"),
                json!({ "code": code }),
            )
            .await);
        let backup = made["backupCodes"][0]
            .as_str()
            .unwrap_or_else(|| panic!("{made}"))
            .to_owned();
        for (path, body) in [
            (
                "activity/deletions".to_owned(),
                json!({ "months": [name], "code": backup }),
            ),
            (
                format!("activity/archives/{pid}/link"),
                json!({ "code": backup }),
            ),
        ] {
            owner
                .post(&server, &admin(&path), body)
                .await
                .refused(400, "invalid_code");
        }
        let person = owner_row(&ctx).await;
        let left = backup_codes_of(&ctx, &person).await;
        assert!(left.iter().all(|code| code.used_at.is_none()));
        assert_eq!(month(&server, &mut owner, &name).await["status"], "ready");
    })
    .await;
}

#[tokio::test]
#[serial]
#[allow(clippy::large_futures)]
async fn a_deletion_that_fails_is_written_down_and_can_be_asked_again() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        clear(&ctx).await;
        let name = old_month(&ctx, 5, 2).await;
        settle(&server, &ctx, &mut owner, &name).await;
        let txn = ctx.db.begin().await.unwrap();
        let person = owner_row(&ctx).await;
        let actor = Actor {
            staff: Some(&person),
            ip: None,
        };
        let job = archives::start_delete(&txn, actor, Month::parse(&name).unwrap())
            .await
            .unwrap();
        txn.commit().await.unwrap();
        assert_eq!(
            month(&server, &mut owner, &name).await["status"],
            "deleting"
        );
        let broken = broken(&ctx);
        for _ in 0..MAX_ATTEMPTS {
            jobs::run(&broken, job).await.unwrap();
        }
        let shown = month(&server, &mut owner, &name).await;
        assert_eq!(shown["status"], "delete_incomplete");
        assert_eq!(shown["deletable"], true);
        assert_eq!(audits(&ctx, "activity_delete_failed").await, 1);
        assert_eq!(audits(&ctx, "activity_delete_completed").await, 0);
        let summary = ok(owner.get(&server, &admin("jobs/summary")).await);
        assert_eq!(summary["activity"]["failedMonths"], 1);

        let code = fresh_code(&ctx).await;
        ok(owner
            .post(
                &server,
                &admin("activity/deletions"),
                json!({ "months": [name], "code": code }),
            )
            .await);
        assert_eq!(month(&server, &mut owner, &name).await["status"], "deleted");
        assert_eq!(audits(&ctx, "activity_delete_completed").await, 1);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_download_link_works_once_for_five_minutes_for_the_owner_who_asked() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let other = staff(&server, &ctx, "second@example.org", Role::Owner).await;
        clear(&ctx).await;
        let name = old_month(&ctx, 5, 2).await;
        let pid = settle(&server, &ctx, &mut owner, &name).await;
        let link = admin(&format!("activity/archives/{pid}/link"));
        owner
            .post(&server, &link, json!({ "code": wrong_code() }))
            .await
            .refused(400, "invalid_code");

        let code = fresh_code(&ctx).await;
        let made = ok(owner.post(&server, &link, json!({ "code": code })).await);
        let url = made["url"].as_str().unwrap().to_owned();
        assert_eq!(
            number(
                &ctx,
                "SELECT extract(epoch FROM expires_at - created_at)::bigint \
                 FROM activity_download_links"
            )
            .await,
            300
        );
        let token = url.rsplit('/').next().unwrap();
        assert_eq!(
            number(
                &ctx,
                &format!(
                    "SELECT count(*) FROM activity_download_links WHERE token_hash = '{token}'"
                )
            )
            .await,
            0
        );
        assert_eq!(other.download(&server, &url).await.0, 404);
        assert_eq!(audits(&ctx, "activity_archive_downloaded").await, 0);
        let (status, headers, bytes) = owner.download(&server, &url).await;
        assert_eq!(status, 200);
        assert_eq!(headers["content-type"], "application/zip");
        assert!(headers["content-disposition"]
            .to_str()
            .unwrap()
            .contains(&format!("activity-{name}.zip")));
        let shown = month(&server, &mut owner, &name).await;
        assert_eq!(shown["file"]["size"], json!(bytes.len()));
        assert_eq!(audits(&ctx, "activity_archive_downloaded").await, 1);
        assert_eq!(owner.download(&server, &url).await.0, 404);

        let code = fresh_code(&ctx).await;
        let made = ok(owner.post(&server, &link, json!({ "code": code })).await);
        let url = made["url"].as_str().unwrap().to_owned();
        sql(
            &ctx,
            "UPDATE activity_download_links SET expires_at = now() - interval '1 second'",
        )
        .await;
        assert_eq!(owner.download(&server, &url).await.0, 404);
        assert_eq!(audits(&ctx, "activity_archive_downloaded").await, 1);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn the_audit_log_itself_still_cannot_be_changed() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        owner(&server, &ctx).await;
        assert!(count(&ctx, "audit_logs").await > 0);
        for statement in [
            "DELETE FROM audit_logs",
            "UPDATE audit_logs SET action = 'x'",
        ] {
            assert!(
                ctx.db.execute_unprepared(statement).await.is_err(),
                "{statement}"
            );
        }
    })
    .await;
}
