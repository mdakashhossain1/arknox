use super::support::{next_ip, PROXY_HEADER, PROXY_SECRET};
use arknox_api::{
    app::App,
    staff_access::{allows, grant, Grant, Permission, Role},
};
use loco_rs::{app::Hooks, testing::prelude::*, TestServer};
use serde_json::{json, Value};
use serial_test::serial;
use std::fs;

use super::support::{environment, password_step, seed, sql, Answer, Browser, OWNER};
use crate::requests::prepare_data;

#[derive(Clone, Copy, PartialEq)]
enum Needs {
    Code,
    Setup,
    TwoFactor,
    Ready,
}

/// Every admin route that is not open to anyone.
const GUARDED: &[(&str, &str, Needs)] = &[
    ("POST", "/api/v1/admin/auth/verify", Needs::Code),
    (
        "POST",
        "/api/v1/admin/auth/two-factor/secret",
        Needs::TwoFactor,
    ),
    (
        "POST",
        "/api/v1/admin/auth/two-factor/confirm",
        Needs::TwoFactor,
    ),
    ("POST", "/api/v1/admin/auth/two-factor/finish", Needs::Setup),
    ("POST", "/api/v1/admin/auth/extend", Needs::Ready),
    ("POST", "/api/v1/admin/staff/invites", Needs::Ready),
    ("GET", "/api/v1/admin/audit", Needs::Ready),
    ("GET", "/api/v1/admin/staff", Needs::Ready),
    (
        "POST",
        "/api/v1/admin/staff/00000000-0000-4000-8000-000000000000/changes",
        Needs::Ready,
    ),
    ("GET", "/api/v1/admin/account", Needs::Ready),
    ("PATCH", "/api/v1/admin/account", Needs::Ready),
    ("POST", "/api/v1/admin/account/password", Needs::Ready),
    ("POST", "/api/v1/admin/account/check-code", Needs::Ready),
    ("POST", "/api/v1/admin/account/backup-codes", Needs::Ready),
];

const PUBLIC: &[(&str, &str)] = &[
    ("GET", "/api/v1/admin/auth/session"),
    ("GET", "/api/v1/admin/auth/bot-check"),
    ("POST", "/api/v1/admin/auth/sign-in"),
    ("POST", "/api/v1/admin/auth/sign-out"),
    ("POST", "/api/v1/admin/auth/invite"),
    ("POST", "/api/v1/admin/auth/invite/accept"),
];

async fn call(browser: &mut Browser, server: &TestServer, method: &str, path: &str) -> Answer {
    match method {
        "GET" => browser.get(server, path).await,
        "PATCH" => browser.patch(server, path, json!({})).await,
        _ => browser.post(server, path, json!({})).await,
    }
}

#[tokio::test]
#[serial]
async fn guarded_routes_are_not_found_without_the_right_session() {
    environment();
    request::<App, _, _>(|mut server, ctx| async move {
        seed(&ctx, OWNER, Role::Owner).await;
        let disabled = seed(&ctx, "off@example.org", Role::Owner).await;
        let ready = seed(&ctx, "ready@example.org", Role::Owner).await;
        let fresh = seed(&ctx, "new@example.org", Role::Owner).await;
        sql(&ctx, &format!("UPDATE staff SET totp_secret = NULL, totp_confirmed_at = NULL, activated_at = NULL WHERE id = {}", fresh.id)).await;

        let pending_code = password_step(&server, OWNER).await;
        let pending_setup = password_step(&server, "new@example.org").await;
        let signed_in = password_step(&server, "ready@example.org").await;
        let mut ready_disabled = password_step(&server, "off@example.org").await;
        sql(&ctx, &format!("UPDATE staff_sessions SET step = 'ready' WHERE staff_id IN ({}, {})", ready.id, disabled.id)).await;
        sql(&ctx, &format!("UPDATE staff SET disabled_at = now() WHERE id = {}", disabled.id)).await;

        prepare_data::sign_in(&mut server, &ctx, "person@example.org").await;
        let mut customer = Browser {
            cookie: Some(
                server
                    .post("/api/v1/auth/login")
                    .json(&json!({ "email": "person@example.org", "password": prepare_data::PASSWORD }))
                    .await
                    .cookie("arknox_session"),
            ),
        };
        server.clear_cookies();

        for &(method, path, needs) in GUARDED {
            let mut anonymous = Browser::default();
            let mut code_step = pending_code.clone();
            let mut setup_step = pending_setup.clone();
            let mut ready_step = signed_in.clone();
            let mut callers = vec![&mut anonymous, &mut customer, &mut ready_disabled];
            if needs != Needs::Code {
                callers.push(&mut code_step);
            }
            if !matches!(needs, Needs::Setup | Needs::TwoFactor) {
                callers.push(&mut setup_step);
            }
            if needs != Needs::Ready {
                callers.push(&mut ready_step);
            }
            for browser in callers {
                call(browser, &server, method, path)
                    .await
                    .refused(404, "not_found");
            }
        }
    })
    .await;
}

#[tokio::test]
#[serial]
async fn nothing_under_admin_answers_without_the_proxy_header() {
    environment();
    request::<App, _, _>(|server, _ctx| async move {
        let guarded = GUARDED.iter().map(|&(method, path, _)| (method, path));
        for (method, path) in PUBLIC.iter().copied().chain(guarded) {
            for secret in [None, Some("not-the-proxy-secret")] {
                let mut request = match method {
                    "GET" => server.get(path),
                    "PATCH" => server.patch(path).json(&json!({})),
                    _ => server.post(path).json(&json!({})),
                };
                if let Some(secret) = secret {
                    request = request.add_header(PROXY_HEADER, secret);
                }
                let response = request.await;
                response.assert_status_not_found();
                assert_eq!(response.json::<Value>()["error"], "not_found", "{path}");
            }
        }
    })
    .await;
}

/// Every registered admin route, so one added without a gate fails here.
#[tokio::test]
#[serial]
async fn every_admin_route_but_the_open_ones_needs_a_session() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let parameter = regex::Regex::new(r"\{[^}]+\}").unwrap();
        let mut walked = 0;
        for route in App::routes(&ctx).collect() {
            if !route.uri.starts_with("/api/v1/admin") {
                continue;
            }
            assert!(!route.actions.is_empty(), "{} has no method", route.uri);
            let path = parameter.replace_all(&route.uri, "00000000-0000-4000-8000-000000000000");
            for method in route.actions {
                if PUBLIC.contains(&(method.as_str(), route.uri.as_str())) {
                    continue;
                }
                let response = server
                    .method(method.clone(), &path)
                    .add_header(PROXY_HEADER, PROXY_SECRET)
                    .add_header("x-test-client-ip", next_ip())
                    .await;
                assert_eq!(response.status_code(), 404, "{method} {path}");
                assert_eq!(
                    response.json::<Value>()["error"],
                    "not_found",
                    "{method} {path}"
                );
                walked += 1;
            }
        }
        assert!(walked > 100, "only {walked} routes were walked");
    })
    .await;
}

#[test]
fn the_permission_table_matches_the_admin_app() {
    let source = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../admin/src/permissions.ts"
    ))
    .unwrap();
    let rows: Vec<&str> = source
        .lines()
        .filter(|line| line.trim_start().starts_with("{ id: '"))
        .collect();
    assert_eq!(rows.len(), Permission::ALL.len());
    for (row, permission) in rows.iter().zip(Permission::ALL) {
        assert!(
            row.contains(&format!("id: '{}'", permission.as_str())),
            "{row}"
        );
        for role in [Role::Owner, Role::Support, Role::Finance] {
            let cell = match grant(role, permission) {
                Grant::Yes => "yes",
                Grant::No => "no",
                Grant::All => "all",
                Grant::Own => "own",
            };
            assert!(
                row.contains(&format!("{}: '{cell}'", role.as_str())),
                "{row}: {}",
                role.as_str()
            );
            assert_eq!(allows(role, permission), cell != "no");
        }
    }
}
