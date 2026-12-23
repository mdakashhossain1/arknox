use arknox_api::{
    app::App,
    email::{self, MailState, Purpose, Route},
    mailers::email::test_template,
    models::{audit_logs, mail_connections, mail_senders, staff},
    staff_access::Role,
};
use loco_rs::{app::AppContext, config, mailer::Args, testing::prelude::*, TestServer};
use sea_orm::{ColumnTrait, ConnectionTrait, EntityTrait, QueryFilter, QueryOrder};
use serde_json::{json, Value};
use serial_test::serial;
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::TcpListener,
};

use super::{
    audit::signed_in,
    support::{code, environment, forget_used_codes, seed, wrong_code, Answer, Browser, OWNER},
};
use crate::requests::public_ids::leaks;

const EMAIL: &str = "/api/v1/admin/settings/email";
const PASSWORD: &str = "server-password-not-for-the-browser";

async fn settings(browser: &mut Browser, server: &TestServer) -> Value {
    let body = browser.get(server, EMAIL).await.ok();
    assert_eq!(leaks(&body), Vec::<String>::new(), "in {body}");
    body
}

/// Sends a change with a fresh code, and makes the code usable again afterwards.
async fn change(
    ctx: &AppContext,
    browser: &mut Browser,
    server: &TestServer,
    method: &str,
    path: &str,
    mut body: Value,
) -> Answer {
    body["code"] = json!(code(0).await);
    let path = format!("{EMAIL}{path}");
    let answer = match method {
        "patch" => browser.patch(server, &path, body).await,
        "put" => browser.put(server, &path, body).await,
        _ => browser.post(server, &path, body).await,
    };
    forget_used_codes(ctx).await;
    answer
}

fn connection(name: &str, host: &str) -> Value {
    json!({
        "name": name,
        "host": host,
        "port": 465,
        "encryption": "ssl",
        "username": format!("user@{host}"),
        "password": PASSWORD,
    })
}

fn sender(address: &str, connection: &str) -> Value {
    json!({
        "fromName": "Arknox",
        "fromAddress": address,
        "replyTo": "",
        "connection": connection,
        "on": true,
    })
}

/// A main and a bulk connection, with no-reply (the default) and news senders on them.
async fn set_up(ctx: &AppContext, browser: &mut Browser, server: &TestServer) -> Value {
    for (name, host) in [
        ("Main server", "smtp.mail.example"),
        ("Bulk server", "smtp.bulk.example"),
    ] {
        change(
            ctx,
            browser,
            server,
            "post",
            "/connections",
            connection(name, host),
        )
        .await
        .ok();
    }
    let body = settings(browser, server).await;
    let main = body["connections"][0]["pid"].as_str().unwrap().to_owned();
    let bulk = body["connections"][1]["pid"].as_str().unwrap().to_owned();
    for (address, via) in [
        ("no-reply@arknox.example", &main),
        ("billing@arknox.example", &main),
        ("news@news.arknox.example", &bulk),
    ] {
        change(
            ctx,
            browser,
            server,
            "post",
            "/senders",
            sender(address, via),
        )
        .await
        .ok();
    }
    settings(browser, server).await
}

fn pid_of(body: &Value, list: &str, field: &str, value: &str) -> String {
    body[list]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row[field] == value)
        .unwrap()["pid"]
        .as_str()
        .unwrap()
        .to_owned()
}

async fn email_events(ctx: &AppContext, action: &str) -> Vec<audit_logs::Model> {
    audit_logs::Entity::find()
        .filter(audit_logs::Column::Action.eq(action))
        .order_by_asc(audit_logs::Column::Id)
        .all(&ctx.db)
        .await
        .unwrap()
}

#[tokio::test]
#[serial]
async fn only_staff_who_manage_settings_reach_the_email_settings() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        seed(&ctx, OWNER, Role::Owner).await;
        seed(&ctx, "help@example.org", Role::Support).await;
        seed(&ctx, "money@example.org", Role::Finance).await;

        Browser::default()
            .get(&server, EMAIL)
            .await
            .refused(404, "not_found");
        for email in ["help@example.org", "money@example.org"] {
            let mut browser = signed_in(&server, &ctx, email).await;
            browser.get(&server, EMAIL).await.refused(404, "not_found");
            change(
                &ctx,
                &mut browser,
                &server,
                "post",
                "/connections",
                connection("Main", "smtp.mail.example"),
            )
            .await
            .refused(404, "not_found");
        }
        let mut owner = signed_in(&server, &ctx, OWNER).await;
        let body = settings(&mut owner, &server).await;
        assert_eq!(
            body,
            json!({ "connections": [], "senders": [], "purposes": {} })
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_connection_password_is_stored_encrypted_and_never_sent_back() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        seed(&ctx, OWNER, Role::Owner).await;
        let mut browser = signed_in(&server, &ctx, OWNER).await;

        let mut missing = connection("Main", "smtp.mail.example");
        missing["password"] = json!("");
        change(&ctx, &mut browser, &server, "post", "/connections", missing)
            .await
            .refused(400, "password_required");
        change(
            &ctx,
            &mut browser,
            &server,
            "post",
            "/connections",
            connection("Main", "smtp.mail.example"),
        )
        .await
        .ok();

        let body = settings(&mut browser, &server).await;
        let text = body.to_string();
        assert!(!text.contains(PASSWORD), "{text}");
        let row = &body["connections"][0];
        assert_eq!(row["host"], "smtp.mail.example");
        assert_eq!(row["encryption"], "ssl");
        assert_eq!(row["password"]["set"], true);
        assert!(row["password"]["updatedAt"].is_string());
        assert!(row.get("lastSend").is_none());

        let stored = mail_connections::Entity::find()
            .one(&ctx.db)
            .await
            .unwrap()
            .unwrap();
        let sealed = String::from_utf8_lossy(&stored.password_secret);
        assert!(!sealed.contains(PASSWORD));
        assert_eq!(
            mail_connections::Model::password(&ctx, &stored)
                .await
                .unwrap(),
            PASSWORD
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn moving_a_connection_asks_for_its_password_again() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        seed(&ctx, OWNER, Role::Owner).await;
        let mut browser = signed_in(&server, &ctx, OWNER).await;
        change(
            &ctx,
            &mut browser,
            &server,
            "post",
            "/connections",
            connection("Main", "smtp.mail.example"),
        )
        .await
        .ok();
        let pid = settings(&mut browser, &server).await["connections"][0]["pid"]
            .as_str()
            .unwrap()
            .to_owned();
        let path = format!("/connections/{pid}");

        let mut renamed = connection("Renamed", "smtp.mail.example");
        renamed.as_object_mut().unwrap().remove("password");
        change(&ctx, &mut browser, &server, "patch", &path, renamed)
            .await
            .ok();
        assert_eq!(
            settings(&mut browser, &server).await["connections"][0]["name"],
            "Renamed"
        );

        for (field, value) in [
            ("host", json!("smtp.elsewhere.example")),
            ("port", json!(587)),
            ("username", json!("someone-else")),
            ("encryption", json!("tls")),
        ] {
            let mut moved = connection("Renamed", "smtp.mail.example");
            moved.as_object_mut().unwrap().remove("password");
            moved[field] = value.clone();
            change(&ctx, &mut browser, &server, "patch", &path, moved.clone())
                .await
                .refused(400, "password_required");
            moved["password"] = json!("a-new-password");
            change(&ctx, &mut browser, &server, "patch", &path, moved)
                .await
                .ok();
        }
        let stored = mail_connections::Entity::find()
            .one(&ctx.db)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(stored.host, "smtp.mail.example");
        assert_eq!(
            mail_connections::Model::password(&ctx, &stored)
                .await
                .unwrap(),
            "a-new-password"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn connection_details_are_checked() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        seed(&ctx, OWNER, Role::Owner).await;
        let mut browser = signed_in(&server, &ctx, OWNER).await;
        let base = connection("Main", "smtp.mail.example");
        let cases = [
            ("name", json!("  ")),
            ("host", json!("smtp mail example")),
            ("host", json!("smtp.mail.example\r\nX: y")),
            ("port", json!(0)),
            ("port", json!(70_000)),
            ("encryption", json!("starttls")),
            // Cleartext only to a local test server.
            ("encryption", json!("none")),
        ];
        for (field, value) in cases {
            let mut body = base.clone();
            body[field] = value;
            change(&ctx, &mut browser, &server, "post", "/connections", body)
                .await
                .refused(400, "invalid_request");
        }
        let mut local = connection("Mailpit", "localhost");
        local["encryption"] = json!("none");
        local["port"] = json!(1025);
        change(&ctx, &mut browser, &server, "post", "/connections", local)
            .await
            .ok();
    })
    .await;
}

#[tokio::test]
#[serial]
async fn every_change_asks_for_a_code_and_is_audited() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let owner = seed(&ctx, OWNER, Role::Owner).await;
        let mut browser = signed_in(&server, &ctx, OWNER).await;

        let mut body = connection("Main", "smtp.mail.example");
        body["code"] = json!(wrong_code());
        browser
            .post(&server, &format!("{EMAIL}/connections"), body)
            .await
            .refused(400, "invalid_code");
        let mut body = connection("Main", "smtp.mail.example");
        body["code"] = json!("123");
        browser
            .post(&server, &format!("{EMAIL}/connections"), body)
            .await
            .refused(400, "invalid_code");
        assert!(mail_connections::Entity::find()
            .all(&ctx.db)
            .await
            .unwrap()
            .is_empty());

        let state = set_up(&ctx, &mut browser, &server).await;
        let billing = pid_of(&state, "senders", "fromAddress", "billing@arknox.example");
        change(
            &ctx,
            &mut browser,
            &server,
            "put",
            "/purposes",
            json!({ "purposes": { "billing": billing } }),
        )
        .await
        .ok();

        let events = email_events(&ctx, "settings_updated").await;
        let targets: Vec<_> = events.iter().filter_map(|row| row.target.clone()).collect();
        assert_eq!(
            targets,
            [
                "email: connection Main server added",
                "email: connection Bulk server added",
                "email: sender no-reply@arknox.example added",
                "email: sender billing@arknox.example added",
                "email: sender news@news.arknox.example added",
                "email: what is sent from where updated",
            ]
        );
        assert!(events.iter().all(|row| row.staff_id == Some(owner.id)));
    })
    .await;
}

#[tokio::test]
#[serial]
async fn the_first_sender_cannot_start_switched_off_and_a_removed_one_says_so() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        seed(&ctx, OWNER, Role::Owner).await;
        let mut browser = signed_in(&server, &ctx, OWNER).await;
        change(
            &ctx,
            &mut browser,
            &server,
            "post",
            "/connections",
            connection("Main", "smtp.mail.example"),
        )
        .await
        .ok();
        let main = settings(&mut browser, &server).await["connections"][0]["pid"]
            .as_str()
            .unwrap()
            .to_owned();
        let mut off = sender("no-reply@arknox.example", &main);
        off["on"] = json!(false);
        change(&ctx, &mut browser, &server, "post", "/senders", off)
            .await
            .refused(409, "sender_must_stay_on");

        let gone = uuid::Uuid::new_v4();
        for (method, path, body) in [
            (
                "patch",
                format!("/senders/{gone}"),
                sender("x@arknox.example", &main),
            ),
            ("post", format!("/senders/{gone}/default"), json!({})),
            ("post", format!("/senders/{gone}/delete"), json!({})),
            (
                "patch",
                format!("/connections/{gone}"),
                connection("Main", "smtp.mail.example"),
            ),
            ("post", format!("/connections/{gone}/delete"), json!({})),
        ] {
            change(&ctx, &mut browser, &server, method, &path, body)
                .await
                .refused(409, "already_removed");
        }
        // Still signed in.
        settings(&mut browser, &server).await;
    })
    .await;
}

#[tokio::test]
#[serial]
async fn the_first_sender_is_the_default_and_the_rules_hold() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        seed(&ctx, OWNER, Role::Owner).await;
        let mut browser = signed_in(&server, &ctx, OWNER).await;
        let state = set_up(&ctx, &mut browser, &server).await;
        let senders = state["senders"].as_array().unwrap();
        assert_eq!(senders[0]["isDefault"], true);
        assert!(senders[1..].iter().all(|row| row["isDefault"] == false));
        let main = pid_of(&state, "connections", "name", "Main server");
        let bulk = pid_of(&state, "connections", "name", "Bulk server");
        let no_reply = pid_of(&state, "senders", "fromAddress", "no-reply@arknox.example");
        let billing = pid_of(&state, "senders", "fromAddress", "billing@arknox.example");
        let news = pid_of(&state, "senders", "fromAddress", "news@news.arknox.example");

        // In use: the default sender and a connection with senders.
        change(
            &ctx,
            &mut browser,
            &server,
            "post",
            &format!("/senders/{no_reply}/delete"),
            json!({}),
        )
        .await
        .refused(409, "sender_in_use");
        change(
            &ctx,
            &mut browser,
            &server,
            "post",
            &format!("/connections/{main}/delete"),
            json!({}),
        )
        .await
        .refused(409, "connection_in_use");

        // The default and the account sender stay on.
        let mut off = sender("no-reply@arknox.example", &main);
        off["on"] = json!(false);
        change(
            &ctx,
            &mut browser,
            &server,
            "patch",
            &format!("/senders/{no_reply}"),
            off,
        )
        .await
        .refused(409, "sender_must_stay_on");
        change(
            &ctx,
            &mut browser,
            &server,
            "put",
            "/purposes",
            json!({ "purposes": { "account": billing } }),
        )
        .await
        .ok();
        let mut off = sender("billing@arknox.example", &main);
        off["on"] = json!(false);
        change(
            &ctx,
            &mut browser,
            &server,
            "patch",
            &format!("/senders/{billing}"),
            off,
        )
        .await
        .refused(409, "sender_must_stay_on");

        // Marketing needs its own sender, connection and domain.
        change(
            &ctx,
            &mut browser,
            &server,
            "put",
            "/purposes",
            json!({ "purposes": { "marketing": billing } }),
        )
        .await
        .refused(409, "marketing_not_separate");
        change(
            &ctx,
            &mut browser,
            &server,
            "patch",
            &format!("/senders/{news}"),
            sender("news@news.arknox.example", &main),
        )
        .await
        .ok();
        change(
            &ctx,
            &mut browser,
            &server,
            "put",
            "/purposes",
            json!({ "purposes": { "marketing": news } }),
        )
        .await
        .refused(409, "marketing_not_separate");
        change(
            &ctx,
            &mut browser,
            &server,
            "patch",
            &format!("/senders/{news}"),
            sender("news@news.arknox.example", &bulk),
        )
        .await
        .ok();
        change(
            &ctx,
            &mut browser,
            &server,
            "put",
            "/purposes",
            json!({ "purposes": { "marketing": news, "billing": billing } }),
        )
        .await
        .ok();

        // Moving the default to another sender frees the first one.
        change(
            &ctx,
            &mut browser,
            &server,
            "post",
            &format!("/senders/{billing}/default"),
            json!({}),
        )
        .await
        .ok();
        let state = settings(&mut browser, &server).await;
        assert_eq!(
            state["purposes"],
            json!({ "billing": billing, "marketing": news })
        );
        let defaults: Vec<_> = state["senders"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|row| row["isDefault"] == true)
            .map(|row| row["pid"].clone())
            .collect();
        assert_eq!(defaults, [json!(billing)]);
        change(
            &ctx,
            &mut browser,
            &server,
            "post",
            &format!("/senders/{no_reply}/delete"),
            json!({}),
        )
        .await
        .ok();

        // Bad references are refused without a change.
        change(
            &ctx,
            &mut browser,
            &server,
            "put",
            "/purposes",
            json!({ "purposes": { "invoices": billing } }),
        )
        .await
        .refused(400, "invalid_request");
        change(
            &ctx,
            &mut browser,
            &server,
            "put",
            "/purposes",
            json!({ "purposes": { "billing": no_reply } }),
        )
        .await
        .refused(400, "invalid_request");
        change(
            &ctx,
            &mut browser,
            &server,
            "post",
            "/senders",
            sender("x@arknox.example", "not-a-uuid"),
        )
        .await
        .refused(400, "invalid_request");
        let mut bad = sender("not an address", &main);
        bad["fromName"] = json!("Name\r\nBcc: someone@example.org");
        change(&ctx, &mut browser, &server, "post", "/senders", bad)
            .await
            .refused(400, "invalid_request");
        assert_eq!(
            settings(&mut browser, &server).await["senders"]
                .as_array()
                .unwrap()
                .len(),
            2
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_test_goes_only_to_the_signed_in_staff_member() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        seed(&ctx, OWNER, Role::Owner).await;
        let mut browser = signed_in(&server, &ctx, OWNER).await;
        let state = set_up(&ctx, &mut browser, &server).await;
        let news = pid_of(&state, "senders", "fromAddress", "news@news.arknox.example");
        let main = pid_of(&state, "connections", "name", "Main server");

        // A switched-off sender can still be tested.
        let mut off = sender("billing@arknox.example", &main);
        off["on"] = json!(false);
        let billing = pid_of(&state, "senders", "fromAddress", "billing@arknox.example");
        change(
            &ctx,
            &mut browser,
            &server,
            "patch",
            &format!("/senders/{billing}"),
            off,
        )
        .await
        .ok();
        let before = ctx.mailer.as_ref().unwrap().deliveries().count;
        browser
            .post(
                &server,
                &format!("{EMAIL}/senders/{billing}/test"),
                json!({ "to": "someone@example.org" }),
            )
            .await
            .ok();
        let deliveries = ctx.mailer.as_ref().unwrap().deliveries();
        assert_eq!(deliveries.count, before + 1);
        let message = deliveries.messages.last().unwrap();
        assert!(message.contains(&format!("To: {OWNER}")), "{message}");
        assert!(
            message.contains("From: Arknox <billing@arknox.example>"),
            "{message}"
        );
        assert!(!message.contains("someone@example.org"), "{message}");

        let state = settings(&mut browser, &server).await;
        assert_eq!(state["connections"][0]["lastSend"]["ok"], true);
        assert!(state["connections"][1].get("lastSend").is_none());
        let events = email_events(&ctx, "test_email_sent").await;
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].target.as_deref(), Some(OWNER));

        browser
            .post(&server, &format!("{EMAIL}/senders/{news}/test"), json!({}))
            .await
            .ok();
        browser
            .post(
                &server,
                &format!("{EMAIL}/senders/{}/test", uuid::Uuid::new_v4()),
                json!({}),
            )
            .await
            .refused(409, "already_removed");

        // Ten tests in ten minutes, then the next one waits.
        for _ in 2..10 {
            browser
                .post(&server, &format!("{EMAIL}/senders/{news}/test"), json!({}))
                .await
                .ok();
        }
        browser
            .post(&server, &format!("{EMAIL}/senders/{news}/test"), json!({}))
            .await
            .refused(429, "too_many_attempts");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn account_mail_goes_from_its_sender_and_mail_for_an_off_sender_is_not_sent() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        seed(&ctx, OWNER, Role::Owner).await;
        let mut browser = signed_in(&server, &ctx, OWNER).await;

        // With no sender set up, the server's own mailer still sends account mail.
        assert!(matches!(
            MailState::load(&ctx.db)
                .await
                .unwrap()
                .route(Purpose::Account),
            Route::AppMailer
        ));

        let state = set_up(&ctx, &mut browser, &server).await;
        let main = pid_of(&state, "connections", "name", "Main server");
        let billing = pid_of(&state, "senders", "fromAddress", "billing@arknox.example");
        let mut off = sender("billing@arknox.example", &main);
        off["on"] = json!(false);
        change(
            &ctx,
            &mut browser,
            &server,
            "patch",
            &format!("/senders/{billing}"),
            off,
        )
        .await
        .ok();
        change(
            &ctx,
            &mut browser,
            &server,
            "put",
            "/purposes",
            json!({ "purposes": { "billing": billing } }),
        )
        .await
        .ok();

        let routes = MailState::load(&ctx.db).await.unwrap();
        let from = |purpose| match routes.route(purpose) {
            Route::Through { sender, .. } => Some(sender.from_address),
            Route::Off => None,
            Route::AppMailer => Some("app".to_owned()),
        };
        assert_eq!(
            from(Purpose::Account).as_deref(),
            Some("no-reply@arknox.example")
        );
        assert_eq!(
            from(Purpose::General).as_deref(),
            Some("no-reply@arknox.example")
        );
        assert_eq!(from(Purpose::Billing), None);
        // Marketing has no fallback to the default sender.
        assert_eq!(from(Purpose::Marketing), None);

        let before = ctx.mailer.as_ref().unwrap().deliveries().count;
        let invite =
            json!({ "email": "new@example.org", "role": "support", "code": code(0).await });
        browser
            .post(&server, "/api/v1/admin/staff/invites", invite)
            .await
            .ok();
        forget_used_codes(&ctx).await;
        let deliveries = ctx.mailer.as_ref().unwrap().deliveries();
        assert_eq!(deliveries.count, before + 1);
        assert!(deliveries
            .messages
            .last()
            .unwrap()
            .contains("From: Arknox <no-reply@arknox.example>"));
        let sent = email::send(
            &ctx,
            Purpose::Billing,
            test_template(),
            OWNER,
            json!({ "fromAddress": "x", "connection": "y" }),
        )
        .await
        .unwrap();
        assert!(!sent);
        assert_eq!(ctx.mailer.as_ref().unwrap().deliveries().count, before + 1);
        assert_eq!(staff::Entity::find().all(&ctx.db).await.unwrap().len(), 2);
    })
    .await;
}

/// Answers just enough SMTP to take one message, and returns what it was given.
async fn one_message(listener: TcpListener) -> String {
    let (socket, _) = listener.accept().await.unwrap();
    let (read, mut write) = socket.into_split();
    let mut lines = BufReader::new(read).lines();
    let mut seen = String::new();
    write.write_all(b"220 test ESMTP\r\n").await.unwrap();
    let mut in_data = false;
    while let Some(line) = lines.next_line().await.unwrap() {
        seen.push_str(&line);
        seen.push('\n');
        if in_data {
            if line == "." {
                in_data = false;
                write.write_all(b"250 queued\r\n").await.unwrap();
            }
            continue;
        }
        let verb = line.split_whitespace().next().unwrap_or("").to_uppercase();
        let reply: &[u8] = match verb.as_str() {
            "EHLO" | "HELO" => b"250 test\r\n",
            "DATA" => {
                in_data = true;
                b"354 go on\r\n"
            }
            "QUIT" => {
                write.write_all(b"221 bye\r\n").await.unwrap();
                break;
            }
            _ => b"250 ok\r\n",
        };
        write.write_all(reply).await.unwrap();
    }
    seen
}

#[tokio::test]
#[serial]
async fn a_local_test_server_gets_the_mail_without_the_password() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        seed(&ctx, OWNER, Role::Owner).await;
        let mut browser = signed_in(&server, &ctx, OWNER).await;
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let mut local = connection("Mailpit", "127.0.0.1");
        local["encryption"] = json!("none");
        local["port"] = json!(port);
        change(&ctx, &mut browser, &server, "post", "/connections", local)
            .await
            .ok();
        let main = settings(&mut browser, &server).await["connections"][0]["pid"]
            .as_str()
            .unwrap()
            .to_owned();
        change(
            &ctx,
            &mut browser,
            &server,
            "post",
            "/senders",
            sender("no-reply@arknox.example", &main),
        )
        .await
        .ok();

        // Send for real, as development does, instead of recording.
        let mut live = ctx.clone();
        live.config.mailer = Some(config::Mailer {
            smtp: None,
            stub: false,
        });
        let row = mail_senders::Entity::find()
            .one(&ctx.db)
            .await
            .unwrap()
            .unwrap();
        let connection = mail_connections::Entity::find()
            .one(&ctx.db)
            .await
            .unwrap()
            .unwrap();
        let catcher = tokio::spawn(one_message(listener));
        let args = Args {
            to: OWNER.to_owned(),
            locals: json!({ "fromAddress": row.from_address, "connection": connection.name }),
            ..Default::default()
        };
        email::send_through(&live, &row, &connection, test_template(), args)
            .await
            .unwrap();
        let seen = catcher.await.unwrap();
        assert!(seen.contains("RCPT TO:<owner@example.org>"), "{seen}");
        assert!(
            seen.contains("From: Arknox <no-reply@arknox.example>"),
            "{seen}"
        );
        assert!(!seen.contains("AUTH"), "{seen}");
        assert!(!seen.contains(PASSWORD), "{seen}");
        let state = settings(&mut browser, &server).await;
        assert_eq!(state["connections"][0]["lastSend"]["ok"], true);

        // The server took the mail but the note of it fails: it counts as sent, so a job does
        // not send it again.
        ctx.db
            .execute_unprepared(
                "ALTER TABLE mail_connections RENAME COLUMN last_send_ok TO last_send_was_ok",
            )
            .await
            .unwrap();
        let args = Args {
            to: OWNER.to_owned(),
            locals: json!({ "fromAddress": row.from_address, "connection": connection.name }),
            ..Default::default()
        };
        email::send_through(&ctx, &row, &connection, test_template(), args)
            .await
            .unwrap();
    })
    .await;
}
