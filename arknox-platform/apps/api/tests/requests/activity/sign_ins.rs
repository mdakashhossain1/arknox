//! New devices and countries, the mail about them, and the client's own list.

use arknox_api::{
    account_deletion, app::App, models::users, settings::Settings, staff_access::Role,
};
use loco_rs::testing::prelude::*;
use sea_orm::TransactionTrait;
use serde_json::{json, Value};
use serial_test::serial;

use super::support::{clear, written, Visitor, CHROME, CLIENT, IPHONE};
use crate::requests::{
    admin::support::{environment, seed, sql, Browser},
    billing::support::{count, customer, number, ok},
    mailbox::{mail_texts, sent},
};

const MINE: &str = "/api/v1/auth/sign-ins";

async fn verified(ctx: &loco_rs::app::AppContext) {
    sql(ctx, "UPDATE users SET email_verified_at = now()").await;
}

#[tokio::test]
#[serial]
async fn a_new_device_and_a_new_country_are_written_once_the_usual_ones_are_known() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        customer(&server, CLIENT).await;
        sql(&ctx, "TRUNCATE known_sign_ins").await;
        clear(&ctx).await;
        let mut laptop = Visitor::new("IN", CHROME);
        laptop.sign_in(&server, CLIENT).await;
        laptop.sign_in(&server, CLIENT).await;
        assert_eq!(count(&ctx, "activity_events").await, 0);

        let mut phone = Visitor::new("IN", IPHONE);
        phone.sign_in(&server, CLIENT).await;
        assert_eq!(written(&ctx, "sign_in_new_device").await.len(), 1);
        assert_eq!(written(&ctx, "sign_in_new_country").await.len(), 0);

        laptop.country = Some("DE");
        laptop.sign_in(&server, CLIENT).await;
        assert_eq!(written(&ctx, "sign_in_new_device").await.len(), 1);
        assert_eq!(written(&ctx, "sign_in_new_country").await.len(), 1);
        // Known from now on, both of them.
        clear(&ctx).await;
        phone.country = Some("DE");
        phone.sign_in(&server, CLIENT).await;
        laptop.sign_in(&server, CLIENT).await;
        assert_eq!(count(&ctx, "activity_events").await, 0);
        // The cookie's value is not kept, only its hash.
        let token = laptop.device.unwrap().value().to_owned();
        assert_eq!(
            number(
                &ctx,
                &format!("SELECT count(*) FROM known_sign_ins WHERE value = '{token}'")
            )
            .await,
            0
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn only_the_fifty_latest_devices_of_a_person_are_remembered() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        customer(&server, CLIENT).await;
        sql(&ctx, "TRUNCATE known_sign_ins").await;
        let mut laptop = Visitor::new("IN", CHROME);
        laptop.sign_in(&server, CLIENT).await;
        sql(
            &ctx,
            "INSERT INTO known_sign_ins (person_pid, kind, value, last_seen_at) \
             SELECT person_pid, 'device', 'old' || n, now() - make_interval(days => n) \
             FROM known_sign_ins, generate_series(1, 60) AS n WHERE kind = 'device'",
        )
        .await;
        let mut phone = Visitor::new("IN", IPHONE);
        phone.sign_in(&server, CLIENT).await;
        let devices = "SELECT count(*) FROM known_sign_ins WHERE kind = 'device'";
        assert_eq!(number(&ctx, devices).await, 50);
        let oldest = "SELECT count(*) FROM known_sign_ins WHERE value = 'old60'";
        assert_eq!(number(&ctx, oldest).await, 0);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn staff_sign_ins_are_watched_too() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        seed(&ctx, "owner@example.org", Role::Owner).await;
        let mut desk = Visitor::new("IN", CHROME);
        desk.staff_sign_in(&server, &ctx, "owner@example.org").await;
        assert_eq!(count(&ctx, "activity_events").await, 0);
        let before = sent(&ctx);
        let mut away = Visitor::new("DE", IPHONE);
        away.staff_sign_in(&server, &ctx, "owner@example.org").await;
        assert_eq!(written(&ctx, "sign_in_new_device").await.len(), 1);
        assert_eq!(written(&ctx, "sign_in_new_country").await.len(), 1);
        assert_eq!(sent(&ctx), before);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_new_country_is_mailed_in_the_clients_language() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        customer(&server, CLIENT).await;
        verified(&ctx).await;
        Visitor::new("IN", CHROME).sign_in(&server, CLIENT).await;
        for (language, country, name, words) in [
            ("en", "DE", "Germany", "Time:"),
            ("hi", "FR", "फ़्रांस", "समय:"),
            ("ar", "JP", "اليابان", "الوقت:"),
        ] {
            sql(&ctx, &format!("UPDATE users SET language = '{language}'")).await;
            let before = sent(&ctx);
            Visitor::new(country, IPHONE).sign_in(&server, CLIENT).await;
            let mails = mail_texts(&ctx, before);
            assert_eq!(mails.len(), 1, "{language}");
            for part in [name, words, "Safari, iOS", " UTC", "/account\""] {
                assert!(mails[0].contains(part), "{part} in {}", mails[0]);
            }
            assert!(!mails[0].contains("10.0."), "an address in {}", mails[0]);
            // The same country again is no news.
            let before = sent(&ctx);
            Visitor::new(country, IPHONE).sign_in(&server, CLIENT).await;
            assert_eq!(sent(&ctx), before);
        }
    })
    .await;
}

#[tokio::test]
#[serial]
async fn an_unknown_country_and_an_unchecked_address_get_no_mail() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        customer(&server, CLIENT).await;
        verified(&ctx).await;
        Visitor::new("IN", CHROME).sign_in(&server, CLIENT).await;
        clear(&ctx).await;
        let before = sent(&ctx);
        for unknown in ["XX", "T1"] {
            Visitor::new(unknown, CHROME).sign_in(&server, CLIENT).await;
        }
        let mut silent = Visitor::default();
        silent.sign_in(&server, CLIENT).await;
        assert_eq!(written(&ctx, "sign_in_new_country").await.len(), 0);
        assert_eq!(sent(&ctx), before);

        // Written down, but not mailed to an address that may be somebody else's.
        sql(&ctx, "UPDATE users SET email_verified_at = NULL").await;
        Visitor::new("DE", CHROME).sign_in(&server, CLIENT).await;
        assert_eq!(written(&ctx, "sign_in_new_country").await.len(), 1);
        assert_eq!(sent(&ctx), before);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_client_sees_only_their_own_sign_ins_and_no_address() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        assert_eq!(Browser::default().get(&server, MINE).await.status, 401);
        customer(&server, "other@example.org").await;
        customer(&server, CLIENT).await;
        sql(&ctx, "DELETE FROM client_sign_ins").await;
        let mut phone = Visitor::new("DE", IPHONE);
        phone.sign_in(&server, "other@example.org").await;
        let mut mine = Visitor::new("IN", CHROME).sign_in(&server, CLIENT).await;
        let listed = ok(mine.get(&server, MINE).await);
        let at = listed[0]["at"].clone();
        assert!(at.is_string());
        assert_eq!(
            listed,
            json!([{ "at": at, "country": "IN",
                "device": { "browser": "chrome", "system": "windows" } }])
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn the_list_holds_ninety_days_and_thirty_sign_ins_whatever_the_log_keeps() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let (mut client, _) = customer(&server, CLIENT).await;
        sql(&ctx, "DELETE FROM client_sign_ins").await;
        let add = |days: &str| {
            format!(
                "INSERT INTO client_sign_ins (user_id, created_at, country) \
                 SELECT u.id, now() - {days} * interval '1 day', 'IN' \
                 FROM users u, generate_series(0, 39) AS n"
            )
        };
        sql(&ctx, "UPDATE activity_settings SET keep_days = 30").await;
        sql(&ctx, &add("(70 + n)")).await;
        let listed = ok(client.get(&server, MINE).await);
        assert_eq!(listed.as_array().unwrap().len(), 20);
        sql(&ctx, &add("n")).await;
        let listed = ok(client.get(&server, MINE).await);
        let listed: Vec<&str> = listed
            .as_array()
            .unwrap()
            .iter()
            .map(|item: &Value| item["at"].as_str().unwrap())
            .collect();
        assert_eq!(listed.len(), 30);
        assert!(listed.is_sorted_by(|a, b| a >= b), "newest first");

        arknox_api::activity::cleanup(&ctx.db).await.unwrap();
        assert_eq!(
            number(
                &ctx,
                "SELECT count(*) FROM client_sign_ins WHERE created_at < now() - interval '90 days'"
            )
            .await,
            0
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_country_header_needs_the_address_header_of_a_trusted_proxy() {
    environment();
    request::<App, _, _>(|_server, ctx| async move {
        let checked = |edit: fn(&mut Value)| {
            let mut settings = ctx.config.settings.clone().unwrap();
            edit(&mut settings);
            let settings: Settings = serde_json::from_value(settings).unwrap();
            settings.check(&ctx.environment)
        };
        checked(|_| ()).unwrap();
        let refused = checked(|settings| {
            settings["auth_rate_limit"]["client_ip_header"] = json!("");
        });
        assert!(refused
            .unwrap_err()
            .to_string()
            .contains("CLIENT_COUNTRY_HEADER"));
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_deleted_account_leaves_no_devices_countries_or_sign_ins() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        customer(&server, "other@example.org").await;
        customer(&server, CLIENT).await;
        Visitor::new("IN", CHROME).sign_in(&server, CLIENT).await;
        let user = users::Model::find_by_email(&ctx.db, CLIENT).await.unwrap();
        let mine = format!(
            "SELECT count(*) FROM known_sign_ins WHERE person_pid = '{}'",
            user.pid
        );
        assert!(number(&ctx, &mine).await >= 2);
        let others = count(&ctx, "known_sign_ins").await - number(&ctx, &mine).await;
        let txn = ctx.db.begin().await.unwrap();
        account_deletion::erase_locked(&txn, &user, None)
            .await
            .unwrap();
        txn.commit().await.unwrap();
        assert_eq!(number(&ctx, &mine).await, 0);
        assert_eq!(count(&ctx, "known_sign_ins").await, others);
        assert_eq!(count(&ctx, "client_sign_ins").await, 1);
    })
    .await;
}
