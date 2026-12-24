//! Members of an organization: inviting, joining, roles, removing and leaving.

use arknox_api::staff_access::Role as StaffRole;
use arknox_api::{
    app::App,
    models::{
        _entities::{audit_logs, jobs, memberships, organization_invitations, organizations},
        organization_invitations::Model as Invitation,
        organizations::Role,
        users,
    },
};
use loco_rs::{app::AppContext, testing::prelude::*, TestServer};
use sea_orm::{ColumnTrait, ConnectionTrait, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder};
use serde_json::{json, Value};
use serial_test::serial;

use super::{
    admin::support::{environment, seed},
    mailbox::{last_mail_text, link_token, sent},
    prepare_data::{register, sign_in, verify_email, PASSWORD},
    public_ids::leaks,
};

const OWNER: &str = "owner@example.org";
const ADMIN: &str = "admin@example.org";
const MEMBER: &str = "member@example.org";
const NEW: &str = "new@example.org";

async fn call(request: &TestServer, method: &str, path: &str, body: Value) -> (u16, Value) {
    let path = format!("/api/v1{path}");
    let sending = match method {
        "GET" => request.get(&path),
        "POST" => request.post(&path).json(&body),
        "PATCH" => request.patch(&path).json(&body),
        _ => request.delete(&path),
    };
    let response = sending
        // Its own address each time, so the write limit does not count here.
        .add_header(
            "x-test-client-ip",
            format!("10.{}.{}.7", rand::random::<u8>(), rand::random::<u8>()),
        )
        .await;
    let answer: Value = response.json();
    assert_eq!(leaks(&answer), Vec::<String>::new(), "in {answer}");
    (response.status_code().as_u16(), answer)
}

async fn done(request: &TestServer, method: &str, path: &str, body: Value) -> Value {
    let (status, answer) = call(request, method, path, body).await;
    assert_eq!(status, 200, "{method} {path}: {answer}");
    answer
}

async fn refusal(request: &TestServer, method: &str, path: &str, body: Value) -> (u16, String) {
    let (status, answer) = call(request, method, path, body).await;
    (
        status,
        answer["error"].as_str().unwrap_or_default().to_owned(),
    )
}

async fn become_person(request: &mut TestServer, email: &str) {
    request.clear_cookies();
    request
        .post("/api/v1/auth/login")
        .json(&json!({ "email": email, "password": PASSWORD }))
        .await
        .assert_status_ok();
}

struct World {
    organization: organizations::Model,
    path: String,
    admin: users::Model,
    member: users::Model,
}

/// An organization with an owner, an admin and a member; the owner is signed in.
async fn world(request: &mut TestServer, ctx: &AppContext) -> World {
    let mut people = Vec::new();
    for email in [ADMIN, MEMBER] {
        register(request, email).await;
        verify_email(ctx, email).await;
        people.push(users::Model::find_by_email(&ctx.db, email).await.unwrap());
    }
    let owner = sign_in(request, ctx, OWNER).await;
    verify_email(ctx, OWNER).await;
    let own = memberships::Entity::find()
        .filter(memberships::Column::UserId.eq(owner.id))
        .one(&ctx.db)
        .await
        .unwrap()
        .unwrap();
    for (person, role) in people.iter().zip(["admin", "member"]) {
        ctx.db
            .execute_unprepared(&format!(
                "INSERT INTO memberships (organization_id, user_id, role) VALUES ({}, {}, '{role}')",
                own.organization_id, person.id
            ))
            .await
            .unwrap();
    }
    let organization = organizations::Entity::find_by_id(own.organization_id)
        .one(&ctx.db)
        .await
        .unwrap()
        .unwrap();
    let member = people.pop().unwrap();
    World {
        path: format!("/organizations/{}", organization.pid),
        organization,
        admin: people.pop().unwrap(),
        member,
    }
}

impl World {
    async fn invite(&self, request: &TestServer, email: &str, role: &str) -> (u16, String) {
        refusal(
            request,
            "POST",
            &format!("{}/invitations", self.path),
            json!({ "email": email, "role": role }),
        )
        .await
    }

    async fn role_of(&self, ctx: &AppContext, person: &users::Model) -> Option<String> {
        memberships::Entity::find()
            .filter(memberships::Column::OrganizationId.eq(self.organization.id))
            .filter(memberships::Column::UserId.eq(person.id))
            .one(&ctx.db)
            .await
            .unwrap()
            .map(|membership| membership.role)
    }

    async fn live(&self, ctx: &AppContext) -> usize {
        Invitation::open_of(&ctx.db, self.organization.id)
            .await
            .unwrap()
            .iter()
            .filter(|row| row.is_live())
            .count()
    }
}

/// Moves every invitation back in time, past the pause between two mails.
async fn an_hour_passes(ctx: &AppContext) {
    ctx.db
        .execute_unprepared(
            "UPDATE organization_invitations SET created_at = created_at - interval '1 hour'",
        )
        .await
        .unwrap();
}

async fn actions(ctx: &AppContext) -> Vec<(String, Option<String>)> {
    audit_logs::Entity::find()
        .filter(audit_logs::Column::Action.starts_with("organization.member"))
        .order_by_asc(audit_logs::Column::Id)
        .all(&ctx.db)
        .await
        .unwrap()
        .into_iter()
        .map(|row| (row.action, row.target))
        .collect()
}

#[tokio::test]
#[serial]
async fn an_invited_person_opens_an_account_and_joins_in_one_step() {
    environment();
    request::<App, _, _>(|mut request, ctx| async move {
        let world = world(&mut request, &ctx).await;
        let before = sent(&ctx);
        assert_eq!(
            world
                .invite(&request, " New@Example.org ", "member")
                .await
                .0,
            200
        );
        assert_eq!(sent(&ctx), before + 1);
        let mail = last_mail_text(&ctx);
        assert!(
            mail.contains("Test User (owner@example.org) invited you to join"),
            "{mail}"
        );
        assert!(mail.contains("as a member"), "{mail}");
        let token = link_token(&ctx, "join");
        // Neither the row nor the job keeps the token.
        let row = organization_invitations::Entity::find()
            .one(&ctx.db)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(row.email, NEW);
        assert_ne!(row.token_hash.unwrap(), token);
        let jobs = jobs::Entity::find().all(&ctx.db).await.unwrap();
        assert!(jobs
            .iter()
            .all(|job| !job.args.to_string().contains(&token)));

        let listed = done(
            &request,
            "GET",
            &format!("{}/members", world.path),
            json!({}),
        )
        .await;
        assert_eq!(listed["invitations"][0]["email"], NEW);
        assert_eq!(listed["invitations"][0]["ended"], false);
        assert_eq!(listed["members"].as_array().unwrap().len(), 3);
        assert_eq!(listed["members"][0]["you"], true);

        request.clear_cookies();
        let seen = done(
            &request,
            "POST",
            "/invitations/view",
            json!({ "token": token }),
        )
        .await;
        assert_eq!(seen["reader"], "signed_out");
        assert_eq!(seen["email"], "n***@example.org");
        assert_eq!(seen["organization"], world.organization.name);
        assert!(seen.get("organization_pid").is_none());
        let weak = refusal(
            &request,
            "POST",
            "/invitations/register",
            json!({ "token": token, "name": "Nila", "password": "short" }),
        )
        .await;
        assert_eq!(weak.0, 400);
        let joined = done(
            &request,
            "POST",
            "/invitations/register",
            json!({ "token": token, "name": "Nila", "password": PASSWORD, "language": "hi" }),
        )
        .await;
        assert_eq!(joined["organization"]["role"], "member");
        assert_eq!(joined["user"]["email"], NEW);

        // Signed in, checked address, and only this organization.
        let organizations = done(&request, "GET", "/organizations", json!({})).await;
        assert_eq!(organizations.as_array().unwrap().len(), 1);
        assert_eq!(organizations[0]["pid"], world.organization.pid.to_string());
        let person = users::Model::find_by_email(&ctx.db, NEW).await.unwrap();
        assert!(person.email_verified_at.is_some());
        // A member sees names and roles, no addresses and no invitations.
        let listed = done(
            &request,
            "GET",
            &format!("{}/members", world.path),
            json!({}),
        )
        .await;
        assert!(listed.get("invitations").is_none());
        assert!(listed["members"][0].get("email").is_none());
        // The link worked once.
        assert_eq!(
            refusal(
                &request,
                "POST",
                "/invitations/view",
                json!({ "token": token })
            )
            .await,
            (400, "invitation_ended".into())
        );
        assert_eq!(
            actions(&ctx).await,
            [
                (
                    "organization.member_invited".into(),
                    Some("role member".into())
                ),
                (
                    "organization.member_joined".into(),
                    Some("role member".into())
                ),
            ]
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn only_the_invited_account_can_accept() {
    environment();
    request::<App, _, _>(|mut request, ctx| async move {
        let world = world(&mut request, &ctx).await;
        // The address has an account nobody checked; the inviter is not told.
        register(&request, NEW).await;
        assert_eq!(world.invite(&request, NEW, "admin").await.0, 200);
        assert!(last_mail_text(&ctx).contains("as an admin"));
        let token = json!({ "token": link_token(&ctx, "join") });

        let seen = done(&request, "POST", "/invitations/view", token.clone()).await;
        assert_eq!(seen["reader"], "other");
        assert_eq!(
            refusal(&request, "POST", "/invitations/accept", token.clone()).await,
            (403, "other_account".into())
        );
        request.clear_cookies();
        let mut account = token.clone();
        account["name"] = json!("Someone");
        account["password"] = json!("another-long-password");
        assert_eq!(
            refusal(&request, "POST", "/invitations/register", account).await,
            (409, "account_exists".into())
        );
        assert_eq!(
            refusal(&request, "POST", "/invitations/accept", token.clone())
                .await
                .0,
            401
        );

        become_person(&mut request, NEW).await;
        let seen = done(&request, "POST", "/invitations/view", token.clone()).await;
        assert_eq!(seen["reader"], "invited");
        let joined = done(&request, "POST", "/invitations/accept", token.clone()).await;
        assert_eq!(joined["role"], "admin");
        let person = users::Model::find_by_email(&ctx.db, NEW).await.unwrap();
        assert!(person.email_verified_at.is_some());
        assert_eq!(world.role_of(&ctx, &person).await.as_deref(), Some("admin"));
        assert_eq!(
            refusal(&request, "POST", "/invitations/accept", token).await,
            (400, "invitation_ended".into())
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn admins_decide_about_members_only() {
    environment();
    request::<App, _, _>(|mut request, ctx| async move {
        let world = world(&mut request, &ctx).await;
        let owner = users::Model::find_by_email(&ctx.db, OWNER).await.unwrap();
        assert_eq!(
            world.invite(&request, "boss@example.org", "admin").await.0,
            200
        );
        assert_eq!(
            world.invite(&request, NEW, "owner").await,
            (403, "forbidden".into())
        );
        assert_eq!(
            world.invite(&request, NEW, "boss").await,
            (400, "invalid_request".into())
        );
        let listed = done(
            &request,
            "GET",
            &format!("{}/members", world.path),
            json!({}),
        )
        .await;
        let to_admin = format!(
            "{}/invitations/{}",
            world.path,
            listed["invitations"][0]["pid"].as_str().unwrap()
        );

        become_person(&mut request, ADMIN).await;
        assert_eq!(
            world.invite(&request, NEW, "admin").await,
            (403, "forbidden".into())
        );
        assert_eq!(world.invite(&request, NEW, "member").await.0, 200);
        let person = |person: &users::Model| format!("{}/members/{}", world.path, person.pid);
        for (method, path, body) in [
            ("DELETE", to_admin.clone(), json!({})),
            ("POST", format!("{to_admin}/resend"), json!({})),
            ("PATCH", person(&world.member), json!({ "role": "admin" })),
            ("DELETE", person(&owner), json!({})),
            (
                "POST",
                format!("{}/owner/code", person(&world.member)),
                json!({}),
            ),
        ] {
            assert_eq!(
                refusal(&request, method, &path, body).await,
                (403, "forbidden".into()),
                "{method} {path}"
            );
        }
        done(&request, "DELETE", &person(&world.member), json!({})).await;
        assert_eq!(world.role_of(&ctx, &world.member).await, None);

        // Gone at once: the organization is not there for them any more.
        become_person(&mut request, MEMBER).await;
        for path in ["members", "api-keys"] {
            let (status, _) = refusal(
                &request,
                "GET",
                &format!("{}/{path}", world.path),
                json!({}),
            )
            .await;
            assert_eq!(status, 404, "{path}");
        }
        assert_eq!(world.invite(&request, NEW, "member").await.0, 404);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn members_manage_nothing_and_strangers_find_nothing() {
    environment();
    request::<App, _, _>(|mut request, ctx| async move {
        let world = world(&mut request, &ctx).await;
        world.invite(&request, NEW, "member").await;
        let listed = done(
            &request,
            "GET",
            &format!("{}/members", world.path),
            json!({}),
        )
        .await;
        let invitation = format!(
            "{}/invitations/{}",
            world.path,
            listed["invitations"][0]["pid"].as_str().unwrap()
        );
        let admin = format!("{}/members/{}", world.path, world.admin.pid);
        let writes = [
            (
                "POST",
                format!("{}/invitations", world.path),
                json!({ "email": "x@example.org", "role": "member" }),
            ),
            ("DELETE", invitation.clone(), json!({})),
            ("POST", format!("{invitation}/resend"), json!({})),
            ("PATCH", admin.clone(), json!({ "role": "member" })),
            ("DELETE", admin.clone(), json!({})),
            ("POST", format!("{admin}/owner/code"), json!({})),
        ];
        become_person(&mut request, MEMBER).await;
        for (method, path, body) in &writes {
            assert_eq!(
                refusal(&request, method, path, body.clone()).await,
                (403, "forbidden".into()),
                "{method} {path}"
            );
        }
        request.clear_cookies();
        sign_in(&mut request, &ctx, "stranger@example.org").await;
        verify_email(&ctx, "stranger@example.org").await;
        for (method, path, body) in &writes {
            let (status, _) = refusal(&request, method, path, body.clone()).await;
            assert_eq!(status, 404, "{method} {path}");
        }
        // Another organization's invitation is not found through one's own.
        let own = done(&request, "GET", "/organizations", json!({})).await;
        let through = format!(
            "/organizations/{}/invitations/{}",
            own[0]["pid"].as_str().unwrap(),
            listed["invitations"][0]["pid"].as_str().unwrap()
        );
        assert_eq!(
            refusal(&request, "DELETE", &through, json!({})).await.0,
            404
        );
        assert_eq!(world.live(&ctx).await, 1);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn invitations_have_limits() {
    environment();
    request::<App, _, _>(|mut request, ctx| async move {
        let world = world(&mut request, &ctx).await;
        assert_eq!(
            world.invite(&request, "not an address", "member").await,
            (400, "invalid_email".into())
        );
        assert_eq!(
            world.invite(&request, MEMBER, "member").await,
            (409, "already_member".into())
        );
        for index in 0..20 {
            let email = format!("p{index}@example.org");
            assert_eq!(world.invite(&request, &email, "member").await.0, 200);
        }
        assert_eq!(
            world.invite(&request, "p3@example.org", "member").await,
            (409, "already_invited".into())
        );
        assert_eq!(
            world.invite(&request, NEW, "member").await,
            (409, "too_many_invitations".into())
        );

        // One that ran out makes room, is shown as ended, and can be written again.
        ctx.db
            .execute_unprepared(
                "UPDATE organization_invitations SET ends_at = now() - interval '1 minute' \
                 WHERE email = 'p3@example.org'",
            )
            .await
            .unwrap();
        let listed = done(
            &request,
            "GET",
            &format!("{}/members", world.path),
            json!({}),
        )
        .await;
        assert_eq!(listed["invitations"][3]["ended"], true);
        assert_eq!(
            world.invite(&request, "p3@example.org", "member").await,
            (429, "invitation_limit".into())
        );
        for _ in 0..4 {
            an_hour_passes(&ctx).await;
            let listed = done(
                &request,
                "GET",
                &format!("{}/members", world.path),
                json!({}),
            )
            .await;
            let again = listed["invitations"]
                .as_array()
                .unwrap()
                .iter()
                .find(|row| row["email"] == "p3@example.org")
                .unwrap()["pid"]
                .as_str()
                .unwrap()
                .to_owned();
            done(
                &request,
                "POST",
                &format!("{}/invitations/{again}/resend", world.path),
                json!({}),
            )
            .await;
        }
        // One that ended is not sent again while twenty others wait.
        ctx.db
            .execute_unprepared(
                "UPDATE organization_invitations SET ends_at = now() - interval '1 minute' \
                 WHERE email = 'p4@example.org'",
            )
            .await
            .unwrap();
        assert_eq!(world.invite(&request, NEW, "member").await.0, 200);
        let listed = done(
            &request,
            "GET",
            &format!("{}/members", world.path),
            json!({}),
        )
        .await;
        let over = listed["invitations"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["ended"] == true)
            .unwrap();
        assert_eq!(over["email"], "p4@example.org");
        let again = format!(
            "{}/invitations/{}/resend",
            world.path,
            over["pid"].as_str().unwrap()
        );
        assert_eq!(
            refusal(&request, "POST", &again, json!({})).await,
            (409, "too_many_invitations".into())
        );
        // Five mails to one address in a day are enough, from whichever organization.
        an_hour_passes(&ctx).await;
        let organizations = done(
            &request,
            "POST",
            "/organizations",
            json!({ "name": "Second" }),
        )
        .await;
        let second = format!(
            "/organizations/{}/invitations",
            organizations["pid"].as_str().unwrap()
        );
        let body = json!({ "email": "p3@example.org", "role": "member" });
        assert_eq!(
            refusal(&request, "POST", &second, body).await,
            (429, "invitation_limit".into())
        );

        ctx.db
            .execute_unprepared("UPDATE users SET email_verified_at = NULL")
            .await
            .unwrap();
        let body = json!({ "email": NEW, "role": "member" });
        assert_eq!(
            refusal(&request, "POST", &second, body).await,
            (403, "email_not_verified".into())
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn sending_again_and_cancelling_end_the_old_link() {
    environment();
    request::<App, _, _>(|mut request, ctx| async move {
        let world = world(&mut request, &ctx).await;
        world.invite(&request, NEW, "member").await;
        let first = json!({ "token": link_token(&ctx, "join") });
        let invitation = |row: &Value| {
            format!(
                "{}/invitations/{}",
                world.path,
                row["invitations"][0]["pid"].as_str().unwrap()
            )
        };
        let members = format!("{}/members", world.path);
        let path = invitation(&done(&request, "GET", &members, json!({})).await);
        assert_eq!(
            refusal(&request, "POST", &format!("{path}/resend"), json!({})).await,
            (429, "invitation_limit".into())
        );
        an_hour_passes(&ctx).await;
        done(&request, "POST", &format!("{path}/resend"), json!({})).await;
        let second = json!({ "token": link_token(&ctx, "join") });
        assert_ne!(first, second);
        let ended = (400, "invitation_ended".to_owned());
        assert_eq!(
            refusal(&request, "POST", "/invitations/view", first).await,
            ended
        );
        done(&request, "POST", "/invitations/view", second.clone()).await;

        let path = invitation(&done(&request, "GET", &members, json!({})).await);
        done(&request, "DELETE", &path, json!({})).await;
        assert_eq!(
            refusal(&request, "POST", "/invitations/view", second).await,
            ended
        );
        assert_eq!(refusal(&request, "DELETE", &path, json!({})).await.0, 404);
        assert_eq!(world.live(&ctx).await, 0);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn losing_a_role_ends_the_invitations_it_allowed() {
    environment();
    request::<App, _, _>(|mut request, ctx| async move {
        let world = world(&mut request, &ctx).await;
        become_person(&mut request, ADMIN).await;
        world.invite(&request, NEW, "member").await;
        let token = json!({ "token": link_token(&ctx, "join") });
        become_person(&mut request, OWNER).await;
        world.invite(&request, "other@example.org", "admin").await;
        let admin = format!("{}/members/{}", world.path, world.admin.pid);
        done(&request, "PATCH", &admin, json!({ "role": "member" })).await;
        assert_eq!(
            world.role_of(&ctx, &world.admin).await.as_deref(),
            Some("member")
        );
        assert_eq!(world.live(&ctx).await, 1);
        request.clear_cookies();
        assert_eq!(
            refusal(&request, "POST", "/invitations/view", token).await,
            (400, "invitation_ended".into())
        );
        let changed = audit_logs::Entity::find()
            .filter(audit_logs::Column::Action.eq("organization.role_changed"))
            .one(&ctx.db)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(
            changed.target.unwrap(),
            format!("{}; role admin>member", world.admin.pid)
        );
    })
    .await;
}

fn mailed_code(ctx: &AppContext) -> String {
    last_mail_text(ctx)
        .split(|c: char| !c.is_ascii_digit())
        .find(|part| part.len() == 6)
        .expect("a six digit code in the mail")
        .to_owned()
}

#[tokio::test]
#[serial]
async fn an_organization_is_handed_over_with_a_mailed_code() {
    environment();
    request::<App, _, _>(|mut request, ctx| async move {
        let world = world(&mut request, &ctx).await;
        let owner = users::Model::find_by_email(&ctx.db, OWNER).await.unwrap();
        let leave = format!("{}/leave", world.path);
        assert_eq!(
            refusal(&request, "POST", &leave, json!({})).await,
            (409, "last_owner".into())
        );
        let own = format!("{}/members/{}", world.path, owner.pid);
        for (method, path) in [
            ("DELETE", own.clone()),
            ("POST", format!("{own}/owner/code")),
        ] {
            assert_eq!(
                refusal(&request, method, &path, json!({})).await,
                (409, "not_yourself".into())
            );
        }

        let admin = format!("{}/members/{}", world.path, world.admin.pid);
        let member = format!("{}/members/{}", world.path, world.member.pid);
        assert_eq!(
            refusal(&request, "PATCH", &admin, json!({ "role": "owner" })).await,
            (403, "forbidden".into())
        );
        let asked = done(&request, "POST", &format!("{admin}/owner/code"), json!({})).await;
        assert_eq!(asked["email"], "o***@example.org");
        assert!(last_mail_text(&ctx).contains(&world.organization.name));
        let code = mailed_code(&ctx);
        // The code names the person it was asked for, and serves nobody else.
        assert_eq!(
            refusal(
                &request,
                "POST",
                &format!("{member}/owner"),
                json!({ "code": code })
            )
            .await,
            (400, "invalid_code".into())
        );
        let wrong = if code == "000000" { "111111" } else { "000000" };
        assert_eq!(
            refusal(
                &request,
                "POST",
                &format!("{admin}/owner"),
                json!({ "code": wrong })
            )
            .await,
            (400, "invalid_code".into())
        );
        done(
            &request,
            "POST",
            &format!("{admin}/owner"),
            json!({ "code": code }),
        )
        .await;
        assert_eq!(
            world.role_of(&ctx, &world.admin).await.as_deref(),
            Some("owner")
        );
        assert_eq!(
            refusal(&request, "POST", &format!("{admin}/owner/code"), json!({})).await,
            (409, "already_owner".into())
        );

        done(&request, "POST", &leave, json!({})).await;
        assert_eq!(world.role_of(&ctx, &owner).await, None);
        become_person(&mut request, ADMIN).await;
        assert_eq!(
            refusal(&request, "POST", &leave, json!({})).await,
            (409, "last_owner".into())
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn two_owners_leaving_at_once_leave_one_owner() {
    environment();
    request::<App, _, _>(|mut request, ctx| async move {
        let world = world(&mut request, &ctx).await;
        let owner = users::Model::find_by_email(&ctx.db, OWNER).await.unwrap();
        ctx.db
            .execute_unprepared("UPDATE memberships SET role = 'owner'")
            .await
            .unwrap();
        ctx.db
            .execute_unprepared(&format!(
                "DELETE FROM memberships WHERE user_id = {}",
                world.member.id
            ))
            .await
            .unwrap();
        let pid = world.organization.pid;
        let (one, two) = tokio::join!(
            arknox_api::members::leave(&ctx, &owner, pid, None),
            arknox_api::members::leave(&ctx, &world.admin, pid, None),
        );
        assert_ne!(one.is_ok(), two.is_ok());
        let owners = memberships::Entity::find()
            .filter(memberships::Column::OrganizationId.eq(world.organization.id))
            .filter(memberships::Column::Role.eq(Role::Owner.as_str()))
            .count(&ctx.db)
            .await
            .unwrap();
        assert_eq!(owners, 1);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_suspended_organization_invites_nobody() {
    environment();
    request::<App, _, _>(|mut request, ctx| async move {
        let world = world(&mut request, &ctx).await;
        let staff = seed(&ctx, "staff@example.org", StaffRole::Owner).await;
        ctx.db
            .execute_unprepared(&format!(
                "UPDATE organizations SET suspended_at = now(), suspension_reason = 'unpaid', \
                 suspended_by = {}",
                staff.id
            ))
            .await
            .unwrap();
        assert_eq!(
            world.invite(&request, NEW, "member").await,
            (403, "organization_suspended".into())
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn old_invitations_are_deleted_and_an_ended_one_sends_no_mail() {
    environment();
    request::<App, _, _>(|mut request, ctx| async move {
        let world = world(&mut request, &ctx).await;
        world.invite(&request, NEW, "member").await;
        let row = organization_invitations::Entity::find()
            .one(&ctx.db)
            .await
            .unwrap()
            .unwrap();
        let before = sent(&ctx);
        let pid = row.pid;
        // While the organization is suspended its links rest and its mail does not go.
        let token = json!({ "token": link_token(&ctx, "join") });
        let staff = seed(&ctx, "staff@example.org", StaffRole::Owner).await;
        ctx.db
            .execute_unprepared(&format!(
                "UPDATE organizations SET suspended_at = now(), suspension_reason = 'spam', \
                 suspended_by = {}",
                staff.id
            ))
            .await
            .unwrap();
        arknox_api::members::deliver_invitation(&ctx, pid)
            .await
            .unwrap();
        assert_eq!(sent(&ctx), before);
        assert_eq!(
            refusal(&request, "POST", "/invitations/view", token.clone()).await,
            (400, "invitation_ended".into())
        );
        ctx.db
            .execute_unprepared(
                "UPDATE organizations SET suspended_at = NULL, suspension_reason = NULL, \
                 suspended_by = NULL",
            )
            .await
            .unwrap();
        done(&request, "POST", "/invitations/view", token).await;
        row.cancel(&ctx.db).await.unwrap();
        arknox_api::members::deliver_invitation(&ctx, pid)
            .await
            .unwrap();
        assert_eq!(sent(&ctx), before);
        assert_eq!(Invitation::prune(&ctx.db).await.unwrap(), 0);
        ctx.db
            .execute_unprepared(
                "UPDATE organization_invitations SET created_at = now() - interval '38 days'",
            )
            .await
            .unwrap();
        assert_eq!(Invitation::prune(&ctx.db).await.unwrap(), 1);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn names_in_an_invitation_mail_make_no_links() {
    environment();
    request::<App, _, _>(|mut request, ctx| async move {
        let world = world(&mut request, &ctx).await;
        done(
            &request,
            "PATCH",
            &world.path,
            json!({ "name": "Pay at https://evil.example/x" }),
        )
        .await;
        assert_eq!(world.invite(&request, NEW, "member").await.0, 200);
        let mail = last_mail_text(&ctx);
        assert!(!mail.contains("evil.example"), "{mail}");
        assert!(mail.contains("evil. example x"), "{mail}");
        let hidden = json!({ "name": "Good\u{202e}Name" });
        assert_eq!(refusal(&request, "PATCH", &world.path, hidden).await.0, 400);
    })
    .await;
}
