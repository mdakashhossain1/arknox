//! What is written, what is merged, and what a failed write stops.

use arknox_api::{
    activity::{self, Entry, Event, Person, Place},
    app::App,
    staff_access::Role,
};
use axum::http::StatusCode;
use loco_rs::{app::AppContext, testing::prelude::*, Error, TestServer};
use sea_orm::ConnectionTrait;
use serde_json::{json, Value};
use serial_test::serial;
use uuid::Uuid;

use super::support::{clear, owner_row, text, written, CLIENT};
use crate::requests::{
    admin::support::{environment, sql, wrong_code, Browser},
    billing::support::{
        admin, cash, customer, detail, instalment, number, ok, open_transfers, org, owner, project,
        record, staff,
    },
};

async fn staff_entry(ctx: &AppContext, event: Event) -> Entry {
    Entry::new(
        event,
        Person::staff(&owner_row(ctx).await, &Place::default()),
    )
}

async fn view(ctx: &AppContext, subject: Uuid) {
    let entry = staff_entry(ctx, Event::ClientDataViewed).await;
    activity::record(ctx, entry.about(subject)).await.unwrap();
}

#[tokio::test]
#[serial]
async fn the_same_thing_within_ten_minutes_is_one_row_that_counts() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        owner(&server, &ctx).await;
        clear(&ctx).await;
        let (one, other) = (Uuid::new_v4(), Uuid::new_v4());
        view(&ctx, one).await;
        view(&ctx, one).await;
        view(&ctx, one).await;
        assert_eq!(
            written(&ctx, "client_data_viewed").await,
            [format!("3 {one}")]
        );
        // Another subject is another row.
        view(&ctx, other).await;
        assert_eq!(
            written(&ctx, "client_data_viewed").await,
            [format!("3 {one}"), format!("1 {other}")]
        );
        // The ten minutes run from the first of them, not from the last.
        sql(
            &ctx,
            "UPDATE activity_events SET created_at = now() - interval '11 minutes', \
             last_at = now()",
        )
        .await;
        view(&ctx, one).await;
        assert_eq!(
            written(&ctx, "client_data_viewed").await,
            [format!("3 {one}"), format!("1 {other}"), format!("1 {one}")]
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn views_at_the_same_moment_are_all_counted_in_one_row() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        owner(&server, &ctx).await;
        clear(&ctx).await;
        let client = Uuid::new_v4();
        futures_util::future::join_all((0..8).map(|_| view(&ctx, client))).await;
        assert_eq!(
            written(&ctx, "client_data_viewed").await,
            [format!("8 {client}")]
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn one_person_has_at_most_two_hundred_rows_a_day_and_nothing_is_lost_or_stopped() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        owner(&server, &ctx).await;
        clear(&ctx).await;
        let me = owner_row(&ctx).await.pid;
        sql(
            &ctx,
            &format!(
                "INSERT INTO activity_events (event, actor_kind, actor_pid, subject_pid) \
                 SELECT 'file_downloaded', 'staff', '{me}', gen_random_uuid() \
                 FROM generate_series(1, 189)"
            ),
        )
        .await;
        for _ in 0..25 {
            view(&ctx, Uuid::new_v4()).await;
        }
        let entry = staff_entry(&ctx, Event::DataExported).await;
        activity::record(&ctx, entry).await.unwrap();
        // One more full row fitted; the rest are counted, one row for each event.
        assert_eq!(
            number(&ctx, "SELECT count(*) FROM activity_events").await,
            192
        );
        let views = written(&ctx, "client_data_viewed").await;
        assert_eq!(views.len(), 2);
        assert_eq!(views[1], "24 -");
        assert_eq!(
            text(
                &ctx,
                "SELECT string_agg(over_limit::text, ',') FROM activity_events \
                 WHERE event = 'data_exported'"
            )
            .await,
            "true"
        );
        // Another person, and the next day, start afresh.
        sql(
            &ctx,
            "UPDATE activity_events SET created_at = created_at - interval '1 day'",
        )
        .await;
        view(&ctx, Uuid::new_v4()).await;
        assert_eq!(
            number(
                &ctx,
                "SELECT count(*) FROM activity_events WHERE NOT over_limit \
                 AND created_at > now() - interval '1 hour'"
            )
            .await,
            1
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_row_can_hold_only_ids_fixed_words_and_a_network() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (_, client) = customer(&server, CLIENT).await;
        clear(&ctx).await;
        ok(owner
            .get(&server, &admin(&format!("clients/{client}")))
            .await);
        let row = text(&ctx, "SELECT row_to_json(e)::text FROM activity_events e").await;
        let row: Value = serde_json::from_str(&row).unwrap();
        let mut keys: Vec<&str> = row
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        keys.sort_unstable();
        assert_eq!(
            keys,
            [
                "actor_kind",
                "actor_pid",
                "count",
                "country",
                "created_at",
                "device",
                "event",
                "id",
                "last_at",
                "network",
                "organization_pid",
                "over_limit",
                "pid",
                "subject_pid"
            ]
        );
        assert_eq!(row["subject_pid"], client.as_str());
        let network = row["network"].as_str().unwrap();
        assert!(network.ends_with(".0/24"), "{network}");
        for (column, value) in [
            ("network", "203.0.113.7"),
            ("network", "client@example.org"),
            ("device", "Mozilla/5.0"),
            ("country", "in"),
            ("event", "bill_viewed"),
            ("actor_kind", "robot"),
        ] {
            let refused = ctx
                .db
                .execute_unprepared(&format!("UPDATE activity_events SET {column} = '{value}'"))
                .await;
            assert!(refused.is_err(), "{column} = {value}");
        }
    })
    .await;
}

/// A client with a paid instalment: its project and payment.
async fn paid(
    server: &TestServer,
    ctx: &AppContext,
    owner: &mut Browser,
    client: &str,
) -> (String, String) {
    let site = project(server, owner, client, "Site", "INR", 1_000_000).await;
    let design = instalment(server, owner, &site, "Design", 1_000_000, None).await;
    ok(record(server, owner, &site, cash(ctx, &design, 1_000_000).await).await);
    let shown = detail(server, owner, &site).await;
    let payment = shown["payments"][0]["pid"].as_str().unwrap().to_owned();
    (site, payment)
}

#[tokio::test]
#[serial]
async fn staff_and_clients_leave_a_row_where_the_plan_says() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (mut client, organization) = customer(&server, CLIENT).await;
        let (site, payment) = paid(&server, &ctx, &mut owner, &organization).await;
        open_transfers(&server, &ctx, &mut owner).await;
        clear(&ctx).await;

        let receipt = format!("projects/{site}/payments/{payment}/receipt");
        assert_eq!(
            client
                .download(&server, &org(&organization, &receipt))
                .await
                .0,
            200
        );
        assert_eq!(owner.download(&server, &admin(&receipt)).await.0, 200);
        assert_eq!(
            written(&ctx, "receipt_downloaded").await,
            [format!("1 {payment}"), format!("1 {payment}")]
        );

        ok(client
            .get(&server, &org(&organization, "bank-account"))
            .await);
        ok(owner.get(&server, &admin("settings/bank-transfer")).await);
        assert_eq!(written(&ctx, "bank_details_viewed").await, ["1 -", "1 -"]);

        // Reading the report leaves nothing; taking it out does.
        ok(client.get(&server, &org(&organization, "payments")).await);
        assert_eq!(written(&ctx, "data_exported").await, Vec::<String>::new());
        let export = ok(client
            .get(&server, &org(&organization, "payments/export"))
            .await);
        assert_eq!(export.as_array().unwrap().len(), 1);
        assert_eq!(written(&ctx, "data_exported").await, ["1 -"]);

        clear(&ctx).await;
        for page in ["", "/account", "/activity", "/projects"] {
            ok(owner
                .get(&server, &admin(&format!("clients/{organization}{page}")))
                .await);
        }
        ok(owner
            .get(&server, &admin(&format!("balances/{organization}")))
            .await);
        ok(owner
            .get(&server, &admin(&format!("projects/{site}")))
            .await);
        assert_eq!(
            written(&ctx, "client_data_viewed").await,
            [format!("6 {organization}")]
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_client_file_that_staff_download_is_written_down() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let form = axum_test::multipart::MultipartForm::new().add_part(
            "file",
            axum_test::multipart::Part::bytes(crate::requests::sales::PDF.to_vec())
                .file_name("tender.pdf")
                .mime_type("application/pdf"),
        );
        let lead = json!({ "title": "ERP", "source": "tender", "contactName": "Meher Das",
            "email": "meher@example.org", "phone": "", "country": "in", "value": 0,
            "currency": "INR" });
        let lead = ok(owner.post(&server, &admin("leads"), lead).await);
        let lead = lead["pid"].as_str().unwrap().to_owned();
        let files = admin(&format!("leads/{lead}/files"));
        let file = ok(owner.form(&server, false, &files, form).await);
        let file = file["pid"].as_str().unwrap().to_owned();
        clear(&ctx).await;
        let (status, ..) = owner.download(&server, &format!("{files}/{file}")).await;
        assert_eq!(status, 200);
        assert_eq!(
            written(&ctx, "file_downloaded").await,
            [format!("1 {file}")]
        );
    })
    .await;
}

fn unavailable(err: &Error) -> bool {
    matches!(err, Error::CustomError(StatusCode::SERVICE_UNAVAILABLE, detail)
        if detail.error.as_deref() == Some("activity_unavailable"))
}

#[tokio::test]
#[serial]
async fn a_failed_write_stops_exports_and_client_data_and_nothing_else() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (mut client, organization) = customer(&server, CLIENT).await;
        let (site, payment) = paid(&server, &ctx, &mut owner, &organization).await;
        open_transfers(&server, &ctx, &mut owner).await;
        let summary = ok(owner.get(&server, &admin("jobs/summary")).await);
        assert_eq!(
            summary["activity"],
            json!({ "writeFailures": 0, "failedMonths": 0 })
        );
        sql(
            &ctx,
            "ALTER TABLE activity_events RENAME TO activity_events_away",
        )
        .await;

        let receipt = format!("projects/{site}/payments/{payment}/receipt");
        client
            .get(&server, &org(&organization, "payments/export"))
            .await
            .refused(503, "activity_unavailable");
        for path in [
            format!("clients/{organization}"),
            format!("clients/{organization}/account"),
            format!("projects/{site}"),
            receipt.clone(),
        ] {
            owner
                .get(&server, &admin(&path))
                .await
                .refused(503, "activity_unavailable");
        }
        let entry = staff_entry(&ctx, Event::FileDownloaded).await;
        let refused = activity::record(&ctx, entry).await.unwrap_err();
        assert!(unavailable(&refused), "{refused:?}");

        // Everything else goes on.
        ok(client.get(&server, &org(&organization, "payments")).await);
        ok(client
            .get(&server, &org(&organization, "bank-account"))
            .await);
        assert_eq!(
            client
                .download(&server, &org(&organization, &receipt))
                .await
                .0,
            200
        );
        ok(owner.get(&server, &admin("clients/list")).await);
        ok(client
            .post(
                &server,
                "/api/v1/auth/login",
                json!({ "email": CLIENT, "password": crate::requests::prepare_data::PASSWORD }),
            )
            .await);

        // Operations says so.
        let summary = ok(owner.get(&server, &admin("jobs/summary")).await);
        assert_eq!(summary["activity"]["writeFailures"], json!(9));
        assert!(summary["activity"]["lastFailureAt"].is_string());
        sql(
            &ctx,
            "ALTER TABLE activity_events_away RENAME TO activity_events",
        )
        .await;
    })
    .await;
}

#[tokio::test]
#[serial]
async fn repeated_refusals_are_written_from_the_fifth_on() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut support = staff(&server, &ctx, "support@example.org", Role::Support).await;
        let (mut client, _) = customer(&server, CLIENT).await;
        clear(&ctx).await;
        let away = org(&Uuid::new_v4().to_string(), "balance");
        for _ in 0..4 {
            support
                .get(&server, &admin("activity"))
                .await
                .refused(404, "not_found");
            client.get(&server, &away).await;
        }
        assert_eq!(
            written(&ctx, "access_denied_repeated").await,
            Vec::<String>::new()
        );
        for _ in 0..2 {
            support
                .get(&server, &admin("activity"))
                .await
                .refused(404, "not_found");
        }
        client.get(&server, &away).await;
        // The first row stands for all five; each later one counts once.
        assert_eq!(
            written(&ctx, "access_denied_repeated").await,
            ["6 -", "5 -"]
        );

        for _ in 0..5 {
            let body = json!({ "email": CLIENT, "password": "not-the-password-at-all" });
            let answer = Browser::default()
                .post(&server, "/api/v1/auth/login", body)
                .await;
            assert_eq!(answer.status, 401);
        }
        assert_eq!(written(&ctx, "sign_in_failed_repeated").await, ["5 -"]);
        // An address nobody has cannot be anyone's row.
        for _ in 0..5 {
            let body = json!({ "email": "nobody@example.org", "password": "not-the-password" });
            Browser::default()
                .post(&server, "/api/v1/auth/login", body)
                .await;
        }
        assert_eq!(written(&ctx, "sign_in_failed_repeated").await, ["5 -"]);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn repeated_wrong_codes_and_staff_passwords_are_written() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        clear(&ctx).await;
        for _ in 0..5 {
            let body = json!({ "keepDays": 90, "archiveKeepMonths": null,
                "auditKeepYears": null, "code": wrong_code() });
            let answer = owner.put(&server, &admin("activity/settings"), body).await;
            assert_ne!(answer.status, 200);
        }
        assert_eq!(written(&ctx, "code_failed_repeated").await, ["5 -"]);
        for _ in 0..5 {
            let body = json!({ "email": "owner@example.org", "password": "not-the-password" });
            Browser::default()
                .post(&server, &admin("auth/sign-in"), body)
                .await;
        }
        assert_eq!(written(&ctx, "sign_in_failed_repeated").await, ["5 -"]);
    })
    .await;
}
