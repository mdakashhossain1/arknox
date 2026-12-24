//! A client deleting their own account with their password and a mailed code.

use arknox_api::{
    app::App,
    models::{
        _entities::{api_keys, audit_logs, memberships, organizations},
        organization_invitations::Model as Invitation,
        organizations::Role,
        users,
    },
};
use loco_rs::{app::AppContext, testing::prelude::*, TestServer};
use sea_orm::{ColumnTrait, ConnectionTrait, EntityTrait, PaginatorTrait, QueryFilter};
use serde_json::{json, Value};
use serial_test::serial;

use super::{
    admin::support::environment,
    mailbox::{last_mail_text, sent},
    prepare_data::{register, sign_in, PASSWORD},
};

const EMAIL: &str = "leaving@example.org";

/// The six digits of the last mail.
fn mailed_code(ctx: &AppContext) -> String {
    let text = last_mail_text(ctx);
    text.split(|c: char| !c.is_ascii_digit())
        .find(|part| part.len() == 6)
        .expect("a six digit code in the mail")
        .to_owned()
}

async fn ask_code(request: &TestServer) -> Value {
    let response = request.post("/api/v1/auth/account/deletion/code").await;
    response.assert_status_ok();
    response.json()
}

async fn confirm(request: &TestServer, password: &str, code: &str) -> (u16, Value) {
    let response = request
        .post("/api/v1/auth/account/deletion/confirm")
        .add_header("x-test-client-ip", "10.200.0.1")
        .json(&json!({ "password": password, "code": code }))
        .expect_failure()
        .await;
    let status = response.status_code().as_u16();
    (status, response.json::<Value>())
}

async fn only_organization(ctx: &AppContext, user: &users::Model) -> organizations::Model {
    let membership = memberships::Entity::find()
        .filter(memberships::Column::UserId.eq(user.id))
        .one(&ctx.db)
        .await
        .unwrap()
        .unwrap();
    organizations::Entity::find_by_id(membership.organization_id)
        .one(&ctx.db)
        .await
        .unwrap()
        .unwrap()
}

#[tokio::test]
#[serial]
async fn a_person_deletes_their_account_with_password_and_code() {
    environment();
    request::<App, _, _>(|mut request, ctx| async move {
        let user = sign_in(&mut request, &ctx, EMAIL).await;
        let organization = only_organization(&ctx, &user).await;

        let state: Value = request.get("/api/v1/auth/account/deletion").await.json();
        assert_eq!(state["blockers"], json!([]));
        assert_eq!(state["email"], "l***@example.org");
        // Someone else's organization had invited the address; that goes with the account.
        register(&request, "inviter@example.org").await;
        let inviter = users::Model::find_by_email(&ctx.db, "inviter@example.org")
            .await
            .unwrap();
        let theirs = only_organization(&ctx, &inviter).await;
        Invitation::create(&ctx.db, theirs.id, inviter.id, EMAIL, Role::Member)
            .await
            .unwrap();

        let asked = ask_code(&request).await;
        assert_eq!(asked["email"], "l***@example.org");
        let code = mailed_code(&ctx);
        assert!(last_mail_text(&ctx).contains("delete your Arknox account"));
        // The row keeps a keyed hash, never the code.
        let stored: Option<String> = ctx
            .db
            .query_one_raw(sea_orm::Statement::from_string(
                ctx.db.get_database_backend(),
                "SELECT code_hash FROM account_codes",
            ))
            .await
            .unwrap()
            .unwrap()
            .try_get("", "code_hash")
            .unwrap();
        assert!(!stored.unwrap().contains(&code));

        let (status, body) = confirm(&request, "not-the-password", &code).await;
        assert_eq!(
            (status, body["error"].as_str()),
            (400, Some("invalid_current_password"))
        );
        let wrong = if code == "000000" { "111111" } else { "000000" };
        let (status, body) = confirm(&request, PASSWORD, wrong).await;
        assert_eq!(
            (status, body["error"].as_str()),
            (400, Some("invalid_code"))
        );

        let before = sent(&ctx);
        request
            .post("/api/v1/auth/account/deletion/confirm")
            .json(&json!({ "password": PASSWORD, "code": code }))
            .await
            .assert_status_ok();
        assert_eq!(sent(&ctx), before + 1);
        assert!(last_mail_text(&ctx).contains("Your Arknox account and your sign-in were deleted"));

        assert_eq!(
            Invitation::open_of(&ctx.db, theirs.id).await.unwrap(),
            Vec::new()
        );
        // Signed out, gone, and the organization nothing else used went with it.
        request
            .get("/api/v1/auth/current")
            .expect_failure()
            .await
            .assert_status_unauthorized();
        assert!(users::Model::find_by_email(&ctx.db, EMAIL).await.is_err());
        assert!(organizations::Entity::find_by_id(organization.id)
            .one(&ctx.db)
            .await
            .unwrap()
            .is_none());
        let recorded = audit_logs::Entity::find()
            .filter(audit_logs::Column::Action.eq("account.deleted"))
            .count(&ctx.db)
            .await
            .unwrap();
        assert_eq!(recorded, 1);
        request
            .post("/api/v1/auth/login")
            .json(&json!({ "email": EMAIL, "password": PASSWORD }))
            .expect_failure()
            .await
            .assert_status_unauthorized();
        // The address can open a new account.
        register(&request, EMAIL).await;
        assert!(users::Model::find_by_email(&ctx.db, EMAIL).await.is_ok());
    })
    .await;
}

#[tokio::test]
#[serial]
async fn an_only_owner_with_members_must_hand_over_first() {
    environment();
    request::<App, _, _>(|mut request, ctx| async move {
        let user = sign_in(&mut request, &ctx, EMAIL).await;
        let organization = only_organization(&ctx, &user).await;
        register(&request, "colleague@example.org").await;
        let colleague = users::Model::find_by_email(&ctx.db, "colleague@example.org")
            .await
            .unwrap();
        ctx.db
            .execute_unprepared(&format!(
                "INSERT INTO memberships (created_at, updated_at, organization_id, user_id, role) \
                 VALUES (now(), now(), {}, {}, 'member')",
                organization.id, colleague.id
            ))
            .await
            .unwrap();

        let state: Value = request.get("/api/v1/auth/account/deletion").await.json();
        assert_eq!(
            state["blockers"],
            json!([{ "organization": organization.pid, "name": organization.name, "reason": "members" }])
        );
        let refused = request
            .post("/api/v1/auth/account/deletion/code")
            .expect_failure()
            .await;
        refused.assert_status(axum::http::StatusCode::CONFLICT);
        assert_eq!(refused.json::<Value>()["error"], "account_blocked");
        assert!(!state.to_string().contains(&format!("\"id\":{}", organization.id)));
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_bank_transfer_waiting_for_staff_keeps_the_account() {
    environment();
    request::<App, _, _>(|mut request, ctx| async move {
        let user = sign_in(&mut request, &ctx, EMAIL).await;
        let organization = only_organization(&ctx, &user).await;
        ctx.db
            .execute_unprepared(&format!(
                "INSERT INTO bank_transfers (organization_id, currency, amount, reference, \
                 reference_key, by_pid, request_key) VALUES ({}, 'INR', 500000, 'UTR 1', \
                 'UTR1', '{}', gen_random_uuid())",
                organization.id, user.pid
            ))
            .await
            .unwrap();

        let state: Value = request.get("/api/v1/auth/account/deletion").await.json();
        assert_eq!(
            state["blockers"],
            json!([{ "organization": organization.pid, "name": organization.name, "reason": "transfer" }])
        );
        let refused = request
            .post("/api/v1/auth/account/deletion/code")
            .expect_failure()
            .await;
        refused.assert_status(axum::http::StatusCode::CONFLICT);
        assert_eq!(refused.json::<Value>()["error"], "account_blocked");

        // Once staff decide, the transfer no longer keeps the account.
        ctx.db
            .execute_unprepared(
                "UPDATE bank_transfers SET status = 'rejected', reason = 'Not received', \
                 decided_at = now()",
            )
            .await
            .unwrap();
        let state: Value = request.get("/api/v1/auth/account/deletion").await.json();
        assert_eq!(state["blockers"], json!([]));
    })
    .await;
}

#[tokio::test]
#[serial]
async fn an_organization_with_records_stays_without_members_and_keys() {
    environment();
    request::<App, _, _>(|mut request, ctx| async move {
        let user = sign_in(&mut request, &ctx, EMAIL).await;
        let organization = only_organization(&ctx, &user).await;
        ctx.db
            .execute_unprepared(&format!(
                "INSERT INTO client_profiles (organization_id, legal_name) VALUES ({}, 'Leaving Ltd')",
                organization.id
            ))
            .await
            .unwrap();
        arknox_api::models::api_keys::Model::issue(&ctx.db, organization.id, "ci")
            .await
            .unwrap();

        ask_code(&request).await;
        let code = mailed_code(&ctx);
        request
            .post("/api/v1/auth/account/deletion/confirm")
            .json(&json!({ "password": PASSWORD, "code": code }))
            .await
            .assert_status_ok();

        assert!(organizations::Entity::find_by_id(organization.id)
            .one(&ctx.db)
            .await
            .unwrap()
            .is_some());
        let members = memberships::Entity::find()
            .filter(memberships::Column::OrganizationId.eq(organization.id))
            .count(&ctx.db)
            .await
            .unwrap();
        assert_eq!(members, 0);
        let live_keys = api_keys::Entity::find()
            .filter(api_keys::Column::OrganizationId.eq(organization.id))
            .filter(api_keys::Column::RevokedAt.is_null())
            .count(&ctx.db)
            .await
            .unwrap();
        assert_eq!(live_keys, 0);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn codes_are_limited_in_number_and_guesses() {
    environment();
    request::<App, _, _>(|mut request, ctx| async move {
        sign_in(&mut request, &ctx, EMAIL).await;
        for _ in 0..3 {
            ask_code(&request).await;
        }
        let refused = request
            .post("/api/v1/auth/account/deletion/code")
            .expect_failure()
            .await;
        refused.assert_status(axum::http::StatusCode::TOO_MANY_REQUESTS);
        assert_eq!(refused.json::<Value>()["error"], "too_many_attempts");

        // Only the newest code counts, and it takes five guesses.
        let code = mailed_code(&ctx);
        let wrong = if code == "000000" { "111111" } else { "000000" };
        for _ in 0..5 {
            let (status, body) = confirm(&request, PASSWORD, wrong).await;
            assert_eq!(
                (status, body["error"].as_str()),
                (400, Some("invalid_code"))
            );
        }
        let (status, body) = confirm(&request, PASSWORD, &code).await;
        assert_eq!(
            (status, body["error"].as_str()),
            (429, Some("too_many_attempts"))
        );
        assert!(users::Model::find_by_email(&ctx.db, EMAIL).await.is_ok());

        // An expired code is refused.
        ctx.db
            .execute_unprepared(
                "UPDATE account_codes SET attempts = 0, expires_at = now() - interval '1 minute'",
            )
            .await
            .unwrap();
        let (status, body) = confirm(&request, PASSWORD, &code).await;
        assert_eq!(
            (status, body["error"].as_str()),
            (400, Some("invalid_code"))
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn deletion_needs_a_session() {
    request::<App, _, _>(|request, _ctx| async move {
        request
            .get("/api/v1/auth/account/deletion")
            .expect_failure()
            .await
            .assert_status_unauthorized();
        request
            .post("/api/v1/auth/account/deletion/code")
            .expect_failure()
            .await
            .assert_status_unauthorized();
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_code_whose_mail_failed_is_made_again_on_the_next_run() {
    use arknox_api::models::account_codes;

    environment();
    request::<App, _, _>(|mut request, ctx| async move {
        let user = sign_in(&mut request, &ctx, EMAIL).await;
        ask_code(&request).await;
        let first = mailed_code(&ctx);
        let row = account_codes::Entity::find()
            .filter(account_codes::Column::UserId.eq(user.id))
            .one(&ctx.db)
            .await
            .unwrap()
            .unwrap();
        // What the job does when the mail server refuses: the code is taken back.
        row.withdraw(&ctx.db).await.unwrap();
        let (status, body) = confirm(&request, PASSWORD, &first).await;
        assert_eq!(
            (status, body["error"].as_str()),
            (400, Some("invalid_code"))
        );

        // The job runs again and mails a fresh code, which works.
        let before = sent(&ctx);
        arknox_api::account_deletion::deliver_code(&ctx, row.pid)
            .await
            .unwrap();
        assert_eq!(sent(&ctx), before + 1);
        let second = mailed_code(&ctx);
        request
            .post("/api/v1/auth/account/deletion/confirm")
            .json(&json!({ "password": PASSWORD, "code": second }))
            .await
            .assert_status_ok();
        assert!(users::Model::find_by_email(&ctx.db, EMAIL).await.is_err());
    })
    .await;
}
