use arknox_api::app::App;
use axum_test::multipart::MultipartForm;
use loco_rs::testing::prelude::*;
use serde_json::{json, Value};
use serial_test::serial;

use super::{with_file, PDF};
use crate::requests::{
    admin::support::{environment, sql},
    billing::support::{admin, audits, count, ok, owner},
};

const DOCX: &[u8] = b"PK\x03\x04 [Content_Types].xml word/document.xml";

fn lead(title: &str) -> Value {
    json!({
        "title": title,
        "source": "tender",
        "tenderNumber": "GEM/2026/B/1",
        "contactName": "Meher Das",
        "email": "meher@example.org",
        "phone": "+91 90000 00000",
        "country": "in",
        "value": 24_000_000,
        "currency": "INR",
    })
}

#[tokio::test]
#[serial]
async fn staff_track_leads_through_their_statuses() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let created_before = audits(&ctx, "lead_created").await;
        let created = ok(owner.post(&server, &admin("leads"), lead("School ERP")).await);
        let pid = created["pid"].as_str().unwrap().to_owned();
        let path = admin(&format!("leads/{pid}"));
        assert_eq!(audits(&ctx, "lead_created").await, created_before + 1);

        let mut bad = lead("Bad");
        bad["currency"] = json!("XYZ");
        owner.post(&server, &admin("leads"), bad).await.refused(400, "invalid_currency");
        let mut bad = lead("Bad");
        bad["value"] = json!(-5);
        owner.post(&server, &admin("leads"), bad).await.refused(400, "invalid_amount");
        owner
            .post(&server, &admin("leads"), lead("<b>x</b>"))
            .await
            .refused(400, "invalid_name");
        let mut referral = lead("Shop website");
        referral["source"] = json!("referral");
        referral["value"] = json!(0);
        let unpriced = ok(owner.post(&server, &admin("leads"), referral).await);
        // Without a value there is no currency either.
        let unpriced = unpriced["pid"].as_str().unwrap();
        let shown = ok(owner.get(&server, &admin(&format!("leads/{unpriced}"))).await);
        assert_eq!(shown["value"], json!(0));
        assert_eq!(shown.get("currency"), None);
        let listed = ok(owner.get(&server, &admin("leads?q=shop")).await);
        assert_eq!(listed["items"][0]["pid"], json!(unpriced));
        assert_eq!(listed["items"][0].get("currency"), None);

        let shown = ok(owner.get(&server, &path).await);
        assert_eq!(shown["status"], json!("new"));
        assert_eq!(shown["country"], json!("IN"));
        assert_eq!(shown["currency"], json!("INR"));
        assert_eq!(shown["tenderNumber"], json!("GEM/2026/B/1"));
        assert_eq!(shown["quotations"], json!([]));

        let page = ok(owner.get(&server, &admin("leads?tab=open&q=school")).await);
        assert_eq!(page["total"], json!(1));
        assert_eq!(page["counts"]["open"], json!(1));
        assert_eq!(page["items"][0]["contact"], json!("Meher Das"));
        let tender = ok(owner.get(&server, &admin("leads?source=tender")).await);
        assert_eq!(tender["total"], json!(1));
        owner
            .get(&server, &admin("leads?tab=archived"))
            .await
            .refused(400, "invalid_request");

        owner
            .patch(&server, &path, json!({ "status": "lost" }))
            .await
            .refused(400, "lost_reason_required");
        owner
            .patch(&server, &path, json!({ "status": "quoted" }))
            .await
            .refused(400, "invalid_request");
        ok(owner
            .patch(&server, &path, json!({ "status": "lost", "lostReason": "Went with a bigger firm" }))
            .await);
        let lost = ok(owner.get(&server, &admin("leads?tab=lost&q=school")).await);
        assert_eq!(lost["total"], json!(1));
        ok(owner.patch(&server, &path, json!({ "status": "talking" })).await);
        let reopened = ok(owner.get(&server, &path).await);
        assert_eq!(reopened["status"], json!("talking"));
        assert_eq!(reopened.get("lostReason"), None);

        ok(owner
            .patch(
                &server,
                &path,
                json!({ "requirements": "<h2>Scope</h2><p onclick=\"x()\">Fees<script>y()</script></p>" }),
            )
            .await);
        let cleaned = ok(owner.get(&server, &path).await);
        assert_eq!(cleaned["requirements"], json!("<h2>Scope</h2><p>Fees</p>"));
        owner
            .patch(&server, &path, json!({ "status": "new", "requirements": "" }))
            .await
            .refused(400, "invalid_request");

        let mut edited = lead("School ERP, phase 2");
        edited["source"] = json!("website");
        ok(owner.patch(&server, &path, json!({ "details": edited })).await);
        let edited = ok(owner.get(&server, &path).await);
        assert_eq!(edited["title"], json!("School ERP, phase 2"));
        assert_eq!(edited["tenderNumber"], json!(""), "only tenders keep a tender number");

        sql(&ctx, &format!("UPDATE leads SET status = 'won' WHERE pid = '{pid}'")).await;
        owner
            .patch(&server, &path, json!({ "status": "new" }))
            .await
            .refused(409, "locked");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn lead_files_are_checked_counted_and_kept_to_their_lead() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let pid = ok(owner
            .post(&server, &admin("leads"), lead("Hospital site"))
            .await)["pid"]
            .as_str()
            .unwrap()
            .to_owned();
        let other = ok(owner
            .post(&server, &admin("leads"), lead("Other lead"))
            .await)["pid"]
            .as_str()
            .unwrap()
            .to_owned();
        let files = admin(&format!("leads/{pid}/files"));

        let added = ok(owner
            .form(
                &server,
                false,
                &files,
                with_file(MultipartForm::new(), "scope.docx", DOCX.to_vec()),
            )
            .await);
        let file = added["pid"].as_str().unwrap().to_owned();
        owner
            .form(
                &server,
                false,
                &files,
                with_file(MultipartForm::new(), "scope.pdf", b"MZ\x90\0".to_vec()),
            )
            .await
            .refused(400, "file_type");

        let shown = ok(owner.get(&server, &admin(&format!("leads/{pid}"))).await);
        assert_eq!(shown["files"][0]["name"], json!("scope.docx"));
        let url = shown["files"][0]["url"].as_str().unwrap().to_owned();
        let (status, headers, bytes) = owner.download(&server, &url).await;
        assert_eq!((status, bytes.as_slice()), (200, DOCX));
        assert!(headers["content-type"]
            .to_str()
            .unwrap()
            .contains("wordprocessingml"));
        let (status, _, _) = owner
            .download(&server, &admin(&format!("leads/{other}/files/{file}")))
            .await;
        assert_eq!(status, 404, "a file is reached only through its own lead");

        for n in 1..20 {
            ok(owner
                .form(
                    &server,
                    false,
                    &files,
                    with_file(MultipartForm::new(), &format!("{n}.pdf"), PDF.to_vec()),
                )
                .await);
        }
        owner
            .form(
                &server,
                false,
                &files,
                with_file(MultipartForm::new(), "21.pdf", PDF.to_vec()),
            )
            .await
            .refused(409, "file_limit");

        let before = count(&ctx, "files").await;
        let changes = audits(&ctx, "lead_file_changed").await;
        ok(owner
            .delete(&server, &admin(&format!("leads/{pid}/files/{file}")))
            .await);
        assert_eq!(count(&ctx, "files").await, before - 1);
        assert_eq!(audits(&ctx, "lead_file_changed").await, changes + 1);
        let (status, _, _) = owner.download(&server, &url).await;
        assert_eq!(status, 404);
    })
    .await;
}
