//! Payment receipts and the client's payment report (`projects-billing.md`, "Receipts and
//! the payment report"). The test renderer writes the LaTeX source after a PDF header.

use arknox_api::{app::App, staff_access::Role};
use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use uuid::Uuid;

use super::support::{
    admin, cash, credit, customer, day, detail, fresh_code, instalment, number, ok, org, owner,
    project, record, staff,
};
use crate::requests::admin::support::environment;

const CLIENT: &str = "client@example.org";

#[tokio::test]
#[serial]
async fn every_payment_has_a_receipt_number_in_order_and_a_reversal_has_none() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (_, organization) = customer(&server, CLIENT).await;
        let site = project(&server, &mut owner, &organization, "Site", "INR", 3_000_000).await;
        let design = instalment(&server, &mut owner, &site, "Design", 1_000_000, None).await;
        let build = instalment(&server, &mut owner, &site, "Build", 2_000_000, None).await;
        ok(record(
            &server,
            &mut owner,
            &site,
            cash(&ctx, &design, 1_000_000).await,
        )
        .await);
        ok(record(
            &server,
            &mut owner,
            &site,
            cash(&ctx, &build, 500_000).await,
        )
        .await);
        let shown = detail(&server, &mut owner, &site).await;
        let first = shown["payments"][0]["pid"].as_str().unwrap().to_owned();
        assert_eq!(shown["payments"][0]["receipt"], json!("RCT-00001"));
        assert_eq!(shown["payments"][1]["receipt"], json!("RCT-00002"));

        let path = admin(&format!("projects/{site}/payments/{first}/reversal"));
        let body = json!({ "reason": "Recorded twice", "code": fresh_code(&ctx).await });
        ok(owner.post_once(&server, &path, Uuid::new_v4(), body).await);
        let shown = detail(&server, &mut owner, &site).await;
        assert!(shown["payments"][2].get("receipt").is_none());
        // A payment that is refused takes no number.
        record(&server, &mut owner, &site, cash(&ctx, &design, 0).await)
            .await
            .refused(400, "invalid_amount");
        ok(record(
            &server,
            &mut owner,
            &site,
            cash(&ctx, &build, 100_000).await,
        )
        .await);
        let shown = detail(&server, &mut owner, &site).await;
        assert_eq!(shown["payments"][3]["receipt"], json!("RCT-00003"));
        assert_eq!(number(&ctx, "SELECT last FROM receipt_counter").await, 3);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_receipt_is_a_pdf_for_the_client_and_for_staff() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (client, organization) = customer(&server, CLIENT).await;
        let site = project(&server, &mut owner, &organization, "Site", "INR", 1_000_000).await;
        let design = instalment(&server, &mut owner, &site, "Design", 1_000_000, None).await;
        ok(record(
            &server,
            &mut owner,
            &site,
            cash(&ctx, &design, 1_000_000).await,
        )
        .await);
        let shown = detail(&server, &mut owner, &site).await;
        let payment = shown["payments"][0]["pid"].as_str().unwrap().to_owned();

        let path = org(
            &organization,
            &format!("projects/{site}/payments/{payment}/receipt"),
        );
        let (status, headers, bytes) = client.download(&server, &path).await;
        assert_eq!(status, 200);
        assert_eq!(headers["content-type"], "application/pdf");
        assert!(headers["content-disposition"]
            .to_str()
            .unwrap()
            .contains("RCT-00001.pdf"));
        let text = String::from_utf8_lossy(&bytes);
        assert!(text.starts_with("%PDF-"));
        for printed in [
            "RCT-00001",
            "Design",
            "Site",
            "10,000.00",
            "11,800.00",
            "Cash",
            "not a tax invoice",
            "sample",
            "Eleven Thousand Eight Hundred Rupees Only",
            "Authorized Signatory",
            "signature.png",
            "support@arknox.in",
            "Scan to verify this document",
            "\\begin{picture}",
        ] {
            assert!(text.contains(printed), "{printed} in {text}");
        }

        let (status, _, bytes) = owner
            .download(
                &server,
                &admin(&format!(
                    "projects/{site}/payments/{payment}/receipt?lang=hi"
                )),
            )
            .await;
        assert_eq!(status, 200);
        assert!(String::from_utf8_lossy(&bytes).contains("भुगतान रसीद"));
        let (status, _, _) = owner
            .download(
                &server,
                &admin(&format!(
                    "projects/{site}/payments/{payment}/receipt?lang=fr"
                )),
            )
            .await;
        assert_eq!(status, 400);

        // Strangers, members of another organization and Support get nothing.
        let (stranger, other) = customer(&server, "stranger@example.org").await;
        let (status, _, _) = stranger.download(&server, &path).await;
        assert_eq!(status, 404);
        let theirs = org(
            &other,
            &format!("projects/{site}/payments/{payment}/receipt"),
        );
        let (status, _, _) = stranger.download(&server, &theirs).await;
        assert_eq!(status, 404);
        let support = staff(&server, &ctx, "support@example.org", Role::Support).await;
        let (status, _, _) = support
            .download(
                &server,
                &admin(&format!("projects/{site}/payments/{payment}/receipt")),
            )
            .await;
        assert_eq!(status, 404);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn the_payment_report_lists_payments_and_money_added() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (mut client, organization) = customer(&server, CLIENT).await;
        let site = project(&server, &mut owner, &organization, "Site", "INR", 1_000_000).await;
        let app = project(&server, &mut owner, &organization, "App", "USD", 50_000).await;
        let design = instalment(&server, &mut owner, &site, "Design", 1_000_000, None).await;
        let pages = instalment(&server, &mut owner, &app, "Pages", 50_000, None).await;
        ok(record(
            &server,
            &mut owner,
            &site,
            cash(&ctx, &design, 1_000_000).await,
        )
        .await);
        ok(record(&server, &mut owner, &app, cash(&ctx, &pages, 50_000).await).await);
        credit(&server, &ctx, &mut owner, &organization, 200_000).await;

        let rows = ok(client.get(&server, &org(&organization, "payments")).await);
        let rows = rows.as_array().unwrap();
        assert_eq!(rows.len(), 2, "{rows:?}");
        let site_row = rows.iter().find(|row| row["project"] == "Site").unwrap();
        assert_eq!(site_row["amount"], json!(1_180_000));
        assert_eq!(site_row["tax"], json!(180_000));
        assert_eq!(site_row["currency"], json!("INR"));
        assert_eq!(site_row["kind"], json!("payment"));
        assert_eq!(site_row["receipt"], json!("RCT-00001"));
        assert_eq!(site_row["projectPid"], json!(site));
        // A staff adjustment is not money the client added.
        assert!(rows.iter().all(|row| row["kind"] != "deposit"));

        let only = ok(client
            .get(
                &server,
                &org(&organization, &format!("payments?project={app}")),
            )
            .await);
        assert_eq!(only.as_array().unwrap().len(), 1);
        assert_eq!(only[0]["currency"], json!("USD"));
        let today = day(&ctx, 0).await;
        let later = day(&ctx, 1).await;
        client
            .get(
                &server,
                &org(&organization, &format!("payments?from={later}")),
            )
            .await
            .refused(400, "range_in_future");
        let yesterday = day(&ctx, -1).await;
        let none = ok(client
            .get(
                &server,
                &org(
                    &organization,
                    &format!("payments?from={yesterday}&to={yesterday}"),
                ),
            )
            .await);
        assert_eq!(none, json!([]));
        let all = ok(client
            .get(
                &server,
                &org(&organization, &format!("payments?from={today}&to={today}")),
            )
            .await);
        assert_eq!(all.as_array().unwrap().len(), 2);
        client
            .get(&server, &org(&organization, "payments?from=yesterday"))
            .await
            .refused(400, "invalid_range");
        let (mut stranger, _) = customer(&server, "stranger@example.org").await;
        stranger
            .get(
                &server,
                &org(&organization, &format!("payments?project={app}")),
            )
            .await
            .refused(404, "not_found");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn the_payment_report_comes_in_pages() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (mut client, organization) = customer(&server, CLIENT).await;
        let site = project(&server, &mut owner, &organization, "Site", "INR", 3_000_000).await;
        for title in ["One", "Two", "Three"] {
            let part = instalment(&server, &mut owner, &site, title, 1_000_000, None).await;
            ok(record(
                &server,
                &mut owner,
                &site,
                cash(&ctx, &part, 1_000_000).await,
            )
            .await);
        }

        let first = client
            .get(&server, &org(&organization, "payments?perPage=2"))
            .await;
        assert_eq!(first.headers["x-has-more"], "true");
        let first = first.ok();
        assert_eq!(first.as_array().unwrap().len(), 2);
        let second = client
            .get(&server, &org(&organization, "payments?perPage=2&page=2"))
            .await;
        assert_eq!(second.headers["x-has-more"], "false");
        let second = second.ok();
        assert_eq!(second.as_array().unwrap().len(), 1);
        let seen: Vec<_> = first
            .as_array()
            .unwrap()
            .iter()
            .chain(second.as_array().unwrap())
            .map(|row| row["receipt"].as_str().unwrap().to_owned())
            .collect();
        assert_eq!(seen.len(), 3);
        assert_eq!(
            seen.iter().collect::<std::collections::HashSet<_>>().len(),
            3,
            "{seen:?}"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_receipt_pdf_is_kept_per_payment_and_language_and_reused() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (client, organization) = customer(&server, CLIENT).await;
        let site = project(&server, &mut owner, &organization, "Site", "INR", 1_000_000).await;
        let design = instalment(&server, &mut owner, &site, "Design", 1_000_000, None).await;
        ok(record(
            &server,
            &mut owner,
            &site,
            cash(&ctx, &design, 1_000_000).await,
        )
        .await);
        let shown = detail(&server, &mut owner, &site).await;
        let payment = shown["payments"][0]["pid"].as_str().unwrap().to_owned();
        let path = org(
            &organization,
            &format!("projects/{site}/payments/{payment}/receipt"),
        );
        let kept = || async {
            ctx.storage
                .list(std::path::Path::new("receipts"), true)
                .await
                .unwrap()
                .into_iter()
                .filter(|entry| !entry.is_dir)
                .map(|entry| entry.path)
                .collect::<Vec<_>>()
        };

        let (_, _, first) = client.download(&server, &path).await;
        assert!(String::from_utf8_lossy(&first).contains("RCT-00001"));
        let files = kept().await;
        assert_eq!(files.len(), 1, "{files:?}");

        ctx.storage
            .upload(
                std::path::Path::new(&files[0]),
                &bytes::Bytes::from_static(b"%PDF kept"),
            )
            .await
            .unwrap();
        let (_, _, again) = client.download(&server, &path).await;
        assert_eq!(again, b"%PDF kept");
    })
    .await;
}
