use arknox_api::{
    app::App,
    models::{audit_logs, staff},
    staff_access::Role,
};
use loco_rs::{app::AppContext, testing::prelude::*, TestServer};
use sea_orm::{ColumnTrait, ConnectionTrait, EntityTrait, QueryFilter, TransactionTrait};
use serde_json::{json, Value};
use serial_test::serial;
use std::{future::Future, time::Duration};
use tokio::time::sleep;
use uuid::Uuid;

use super::{
    audit::signed_in,
    support::{
        code, environment, forget_used_codes, password_step, reload, seed, sessions_of, sql,
        wrong_code, Answer, Browser, OWNER, PASSWORD,
    },
};

const STAFF: &str = "/api/v1/admin/staff";
const SESSION: &str = "/api/v1/admin/auth/session";
const HELP: &str = "help@example.org";
const SECOND: &str = "second@example.org";

fn changes(person: &staff::Model) -> String {
    format!("{STAFF}/{}/changes", person.pid)
}

async fn change(
    browser: &mut Browser,
    server: &TestServer,
    person: &staff::Model,
    kind: &str,
) -> Answer {
    let body = json!({
        "kind": kind,
        "role": "finance",
        "reason": "asked by the Owner",
        "code": code(0).await,
    });
    browser.post(server, &changes(person), body).await
}

/// Changes, with the code made usable again for the next one.
async fn apply(
    ctx: &AppContext,
    browser: &mut Browser,
    server: &TestServer,
    person: &staff::Model,
    kind: &str,
) -> Value {
    let body = change(browser, server, person, kind).await.ok();
    forget_used_codes(ctx).await;
    body
}

async fn owners_who_can_sign_in(ctx: &AppContext) -> usize {
    staff::Entity::find()
        .filter(staff::Column::Role.eq("owner"))
        .filter(staff::Column::DisabledAt.is_null())
        .all(&ctx.db)
        .await
        .unwrap()
        .len()
}

#[tokio::test]
#[serial]
async fn the_list_names_people_by_public_id_only() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let owner = seed(&ctx, OWNER, Role::Owner).await;
        staff::Model::invite(&ctx.db, HELP, Role::Support)
            .await
            .unwrap();
        let mut browser = signed_in(&server, &ctx, OWNER).await;

        let body = browser.get(&server, STAFF).await.ok();
        let people = body.as_array().unwrap();
        assert_eq!(people.len(), 2);
        let mut keys: Vec<&str> = people[0]
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        keys.sort_unstable();
        assert_eq!(
            keys,
            [
                "email",
                "invitedAt",
                "lastSignInAt",
                "name",
                "pid",
                "role",
                "status",
                "twoFactor"
            ]
        );
        assert_eq!(people[0]["pid"], owner.pid.to_string());
        assert_eq!(people[1]["status"], "invited");
        assert_eq!(people[1]["twoFactor"], false);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn every_change_needs_a_fresh_authenticator_code() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        seed(&ctx, OWNER, Role::Owner).await;
        let help = seed(&ctx, HELP, Role::Support).await;
        let mut browser = signed_in(&server, &ctx, OWNER).await;
        browser
            .post(
                &server,
                "/api/v1/admin/account/backup-codes",
                json!({ "code": code(0).await }),
            )
            .await
            .ok();
        forget_used_codes(&ctx).await;
        let backup = browser
            .post(
                &server,
                "/api/v1/admin/account/backup-codes",
                json!({ "code": code(0).await }),
            )
            .await
            .ok()["backupCodes"][0]
            .clone();

        forget_used_codes(&ctx).await;
        let spent = code(0).await;
        browser
            .post(
                &server,
                "/api/v1/admin/account/check-code",
                json!({ "code": spent }),
            )
            .await
            .ok();
        for bad in [json!(spent), json!(wrong_code()), backup] {
            let body = json!({ "kind": "disable", "reason": "left the team", "code": bad });
            browser
                .post(&server, &changes(&help), body)
                .await
                .refused(400, "invalid_code");
            browser
                .post(
                    &server,
                    "/api/v1/admin/account/backup-codes",
                    json!({ "code": bad }),
                )
                .await
                .refused(400, "invalid_code");
            browser
                .post(
                    &server,
                    "/api/v1/admin/staff/invites",
                    json!({ "email": "n@example.org", "role": "support", "code": bad }),
                )
                .await
                .refused(400, "invalid_code");
            sql(&ctx, "UPDATE staff SET failed_code_count = 0").await;
        }
        browser
            .post(
                &server,
                &changes(&help),
                json!({ "kind": "disable", "reason": "left the team" }),
            )
            .await
            .refused(400, "invalid_request");
        assert!(reload(&ctx, &help).await.disabled_at.is_none());
        assert!(staff::Model::find_by_email(&ctx.db, "n@example.org")
            .await
            .unwrap()
            .is_none());

        for _ in 0..5 {
            let body =
                json!({ "kind": "disable", "reason": "left the team", "code": wrong_code() });
            browser
                .post(&server, &changes(&help), body)
                .await
                .refused(400, "invalid_code");
        }
        forget_used_codes(&ctx).await;
        change(&mut browser, &server, &help, "disable")
            .await
            .refused(429, "too_many_attempts");
        assert!(reload(&ctx, &help).await.disabled_at.is_none());
    })
    .await;
}

#[tokio::test]
#[serial]
async fn role_disable_and_enable_take_effect_at_once() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        seed(&ctx, OWNER, Role::Owner).await;
        let help = seed(&ctx, HELP, Role::Support).await;
        let mut owner = signed_in(&server, &ctx, OWNER).await;
        let mut theirs = signed_in(&server, &ctx, HELP).await;
        theirs.get(&server, STAFF).await.refused(404, "not_found");

        for (kind, status) in [
            ("enable", 400),
            ("resend_invite", 400),
            ("cancel_invite", 400),
        ] {
            change(&mut owner, &server, &help, kind)
                .await
                .refused(status, "invalid_request");
            forget_used_codes(&ctx).await;
        }
        for bad in [
            json!({ "kind": "delete", "reason": "why not", "code": "000000" }),
            json!({ "kind": "disable", "reason": " x ", "code": "000000" }),
            json!({ "kind": "disable", "reason": "x".repeat(501), "code": "000000" }),
            json!({ "kind": "role", "reason": "promotion", "code": "000000" }),
        ] {
            owner
                .post(&server, &changes(&help), bad)
                .await
                .refused(400, "invalid_request");
        }
        owner
            .post(
                &server,
                &format!("{STAFF}/{}/changes", Uuid::new_v4()),
                json!({ "kind": "disable", "reason": "who is it", "code": code(0).await }),
            )
            .await
            .refused(404, "not_found");
        forget_used_codes(&ctx).await;

        apply(&ctx, &mut owner, &server, &help, "role").await;
        assert_eq!(reload(&ctx, &help).await.role, "finance");
        assert_eq!(theirs.get(&server, SESSION).await.ok()["step"], "anonymous");

        let mut theirs = signed_in(&server, &ctx, HELP).await;
        apply(&ctx, &mut owner, &server, &help, "disable").await;
        assert_eq!(theirs.get(&server, SESSION).await.ok()["step"], "anonymous");
        assert!(sessions_of(&ctx, &help)
            .await
            .iter()
            .all(|row| row.revoked_at.is_some()));
        apply(&ctx, &mut owner, &server, &help, "enable").await;
        signed_in(&server, &ctx, HELP).await;

        let rows = audit_logs::Entity::find()
            .filter(audit_logs::Column::Target.eq(HELP))
            .all(&ctx.db)
            .await
            .unwrap();
        let mut written: Vec<&str> = rows.iter().map(|row| row.action.as_str()).collect();
        written.sort_unstable();
        assert_eq!(
            written,
            ["staff_disabled", "staff_enabled", "staff_role_changed"]
        );
        assert!(rows
            .iter()
            .all(|row| row.ip.is_some() && row.reason.as_deref() == Some("asked by the Owner")));
    })
    .await;
}

#[tokio::test]
#[serial]
async fn resetting_resending_and_cancelling_replace_or_remove_links() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        seed(&ctx, OWNER, Role::Owner).await;
        let help = seed(&ctx, HELP, Role::Support).await;
        let invited = staff::Model::invite(&ctx.db, SECOND, Role::Support)
            .await
            .unwrap();
        let first = invited.issue_link(&ctx.db).await.unwrap();
        let mut owner = signed_in(&server, &ctx, OWNER).await;
        let mut theirs = signed_in(&server, &ctx, HELP).await;

        apply(&ctx, &mut owner, &server, &help, "reset_two_factor").await;
        let person = reload(&ctx, &help).await;
        assert!(person.password_hash.is_none() && !person.two_factor());
        assert!(person.link_token_hash.is_some());
        assert_eq!(person.status(), staff::Status::Active);
        assert_eq!(theirs.get(&server, SESSION).await.ok()["step"], "anonymous");
        Browser::default()
            .post(
                &server,
                "/api/v1/admin/auth/sign-in",
                json!({ "email": HELP, "password": PASSWORD }),
            )
            .await
            .refused(401, "invalid_credentials");
        assert_eq!(ctx.mailer.as_ref().unwrap().deliveries().count, 1);

        apply(&ctx, &mut owner, &server, &invited, "resend_invite").await;
        assert_eq!(ctx.mailer.as_ref().unwrap().deliveries().count, 2);
        let look_up = "/api/v1/admin/auth/invite";
        Browser::default()
            .post(&server, look_up, json!({ "token": first }))
            .await
            .refused(400, "invite_expired");

        let second = reload(&ctx, &invited)
            .await
            .issue_link(&ctx.db)
            .await
            .unwrap();
        apply(&ctx, &mut owner, &server, &invited, "cancel_invite").await;
        assert!(staff::Model::find_by_email(&ctx.db, SECOND)
            .await
            .unwrap()
            .is_none());
        Browser::default()
            .post(&server, look_up, json!({ "token": second }))
            .await
            .refused(400, "invite_expired");

        for action in [
            "staff_two_factor_reset",
            "invite_resent",
            "invite_cancelled",
        ] {
            let rows = audit_logs::Entity::find()
                .filter(audit_logs::Column::Action.eq(action))
                .all(&ctx.db)
                .await
                .unwrap();
            assert_eq!(rows.len(), 1, "{action}");
        }
    })
    .await;
}

#[tokio::test]
#[serial]
async fn an_owner_cannot_lock_themselves_or_the_last_owner_out() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let owner = seed(&ctx, OWNER, Role::Owner).await;
        staff::Model::invite(&ctx.db, SECOND, Role::Owner)
            .await
            .unwrap();
        let mut browser = signed_in(&server, &ctx, OWNER).await;

        for kind in ["disable", "reset_two_factor"] {
            change(&mut browser, &server, &owner, kind)
                .await
                .refused(409, "not_yourself");
            forget_used_codes(&ctx).await;
        }
        change(&mut browser, &server, &owner, "role")
            .await
            .refused(409, "last_owner");
        let person = reload(&ctx, &owner).await;
        assert_eq!(person.role, "owner");
        assert!(person.disabled_at.is_none() && person.two_factor());
    })
    .await;
}

#[tokio::test]
#[serial]
async fn two_owners_cannot_remove_each_other_at_once() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let first = seed(&ctx, OWNER, Role::Owner).await;
        let second = seed(&ctx, SECOND, Role::Owner).await;
        for kind in ["disable", "role"] {
            let mut one = signed_in(&server, &ctx, OWNER).await;
            let mut two = signed_in(&server, &ctx, SECOND).await;
            let (a, b) = tokio::join!(
                change(&mut one, &server, &second, kind),
                change(&mut two, &server, &first, kind),
            );
            // The other one is refused: as gone, or already at the code check when the winner's
            // change holds or has ended their row.
            let mut statuses = [a.status, b.status];
            statuses.sort_unstable();
            assert_eq!(statuses[0], 200, "{kind}: {} {}", a.body, b.body);
            assert!(
                matches!(statuses[1], 400 | 404 | 429),
                "{kind}: {} {}",
                a.body,
                b.body
            );
            assert_eq!(owners_who_can_sign_in(&ctx).await, 1, "{kind}");
            sql(
                &ctx,
                "UPDATE staff SET role = 'owner', disabled_at = NULL, totp_last_step = NULL",
            )
            .await;
        }
        let _ = password_step(&server, OWNER).await;
    })
    .await;
}

/// Holds the person's row, lets `request` run into it, then commits `changes`.
async fn overtaken<T>(ctx: &AppContext, changes: &[&str], request: impl Future<Output = T>) -> T {
    let txn = ctx.db.begin().await.unwrap();
    for statement in changes {
        txn.execute_unprepared(statement).await.unwrap();
    }
    let commit = async {
        sleep(Duration::from_millis(700)).await;
        txn.commit().await.unwrap();
    };
    tokio::join!(request, commit).0
}

#[tokio::test]
#[serial]
async fn a_request_overtaken_by_a_reset_opens_nothing() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let help = seed(&ctx, HELP, Role::Support).await;
        let reset = [
            "UPDATE staff SET password_hash = NULL",
            "UPDATE staff_sessions SET revoked_at = now() WHERE revoked_at IS NULL",
        ];

        let mut pending = password_step(&server, HELP).await;
        let body = json!({ "code": code(0).await });
        overtaken(
            &ctx,
            &reset,
            pending.post(&server, "/api/v1/admin/auth/verify", body),
        )
        .await
        .refused(404, "not_found");

        sql(&ctx, "UPDATE staff SET totp_last_step = NULL").await;
        sql(
            &ctx,
            &format!(
                "UPDATE staff SET password_hash = '{}' WHERE id = {}",
                help.password_hash.as_deref().unwrap(),
                help.id
            ),
        )
        .await;
        let mut visitor = Browser::default();
        let body = json!({ "email": HELP, "password": PASSWORD });
        overtaken(
            &ctx,
            &reset,
            visitor.post(&server, "/api/v1/admin/auth/sign-in", body),
        )
        .await
        .refused(401, "invalid_credentials");
        assert!(sessions_of(&ctx, &help)
            .await
            .iter()
            .all(|row| row.revoked_at.is_some()));

        sql(
            &ctx,
            &format!(
                "UPDATE staff SET password_hash = '{}'",
                help.password_hash.as_deref().unwrap()
            ),
        )
        .await;
        let mut ready = password_step(&server, HELP).await;
        sql(
            &ctx,
            "UPDATE staff_sessions SET step = 'ready' WHERE revoked_at IS NULL",
        )
        .await;
        ready.get(&server, "/api/v1/admin/account").await.ok();
        let body = json!({ "current": PASSWORD, "next": "seven-lanterns-drift-past-midnight" });
        overtaken(
            &ctx,
            &reset,
            ready.post(&server, "/api/v1/admin/account/password", body),
        )
        .await
        .refused(404, "not_found");
        assert!(reload(&ctx, &help).await.password_hash.is_none());
    })
    .await;
}
