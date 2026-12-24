use arknox_api::{app::App, staff_access::Role};
use axum_test::multipart::MultipartForm;
use loco_rs::testing::prelude::*;
use sea_orm::ConnectionTrait;
use serde_json::{json, Value};
use serial_test::serial;
use uuid::Uuid;

use super::{with_file, PDF};
use crate::requests::{
    admin::support::{environment, sql, Browser},
    billing::support::{admin, audits, count, day, detail, number, ok, owner, staff},
};

async fn company(ctx: &loco_rs::app::AppContext) {
    sql(
        ctx,
        "UPDATE company_profile SET legal_name = 'Sample Company', trade_name = 'Sample Trade', \
         address = 'Agartala', city = 'Agartala', region = '16', postal_code = '799001', \
         country = 'IN', email = 'hello@arknox.example.org'",
    )
    .await;
}

async fn client(server: &loco_rs::TestServer, staff: &mut Browser, state: &str) -> String {
    let created = ok(staff
        .post(
            server,
            &admin("clients"),
            json!({
                "legalName": "Meher Works",
                "contactName": "Meher Das",
                "email": format!("meher{state}@example.org"),
                "phone": "+91 90000 00000",
                "country": "IN",
                "state": state,
                "taxId": "",
                "address": "Agartala",
            }),
        )
        .await);
    created["pid"].as_str().unwrap().to_owned()
}

fn document(client: &str, valid_until: &str) -> Value {
    json!({
        "clientPid": client,
        "title": "School ERP",
        "currency": "INR",
        "validUntil": valid_until,
        "language": "en",
        "lines": [
            { "pid": "a", "name": "Build", "sac": "998314", "quantity": 1.5, "unit": "hour",
              "rate": 33_333, "details": "Design \\input{/etc/passwd} & build" },
            { "pid": "b", "name": "Hosting", "quantity": 12, "unit": "month", "rate": 100_000,
              "details": "<p onclick=\"x()\"><strong>Daily</strong> <em>backups</em></p><ul><li>12 months</li></ul>" },
        ],
        "discount": 0,
        "tax": "auto",
        "stages": [
            { "pid": "s1", "title": "Advance", "basis": "percent", "percent": 40, "due": "acceptance" },
            { "pid": "s2", "title": "Delivery", "basis": "percent", "percent": 60, "due": "milestone" },
        ],
        "sections": [{ "pid": "x", "heading": "Scope", "body": "<p>All <strong>modules</strong></p>" }],
        "terms": "<ol><li>Valid for 30 days</li></ol>",
        "show": { "company": true, "certificates": true, "bank": true, "signature": true },
    })
}

fn path(pid: &str, rest: &str) -> String {
    admin(&format!("quotations/{pid}{rest}"))
}

#[tokio::test]
#[serial]
async fn staff_draft_save_and_issue_a_quotation() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        company(&ctx).await;
        let client = client(&server, &mut owner, "16").await;
        let until = day(&ctx, 30).await;

        let created = ok(owner
            .post_once(
                &server,
                &admin("quotations"),
                Uuid::new_v4(),
                json!({ "document": document(&client, &until) }),
            )
            .await);
        let pid = created["pid"].as_str().unwrap().to_owned();
        assert_eq!(created["status"], json!("draft"));
        assert_eq!(created["revision"], json!(1));
        assert!(created.get("number").is_none());
        // 1.5 x 333.33 = 500.00 (half up), plus 12 x 1,000.00.
        assert_eq!(created["totals"]["subtotal"], json!(1_250_000));
        assert_eq!(created["totals"]["tax"], json!(225_000));
        assert_eq!(created["totals"]["taxes"][0]["kind"], json!("cgst"));
        assert_eq!(created["totals"]["sampleTax"], json!(true));
        assert_eq!(created["draft"]["lines"][0]["quantity"], json!(1.5));
        // Details are rich text, cleaned like the other texts; plain text becomes a paragraph.
        assert_eq!(
            created["draft"]["lines"][0]["details"],
            json!("<p>Design \\input{/etc/passwd} &amp; build</p>")
        );
        assert_eq!(
            created["draft"]["lines"][1]["details"],
            json!("<p><strong>Daily</strong> <em>backups</em></p><ul><li>12 months</li></ul>")
        );

        // Test 6: a stale revision is refused.
        let mut changed = document(&client, &until);
        changed["title"] = json!("School ERP, phase 1");
        let saved = ok(owner
            .put(
                &server,
                &path(&pid, "/draft"),
                json!({ "revision": 1, "document": changed }),
            )
            .await);
        assert_eq!(saved["revision"], json!(2));
        owner
            .put(
                &server,
                &path(&pid, "/draft"),
                json!({ "revision": 1, "document": changed }),
            )
            .await
            .refused(409, "stale");

        let mut bad = document(&client, &until);
        bad["tax"] = json!("none");
        owner
            .post_once(
                &server,
                &admin("quotations"),
                Uuid::new_v4(),
                json!({ "document": bad }),
            )
            .await
            .refused(400, "invalid_request");
        let mut bad = document(&client, &until);
        bad["discount"] = json!(1_250_000);
        owner
            .post_once(
                &server,
                &admin("quotations"),
                Uuid::new_v4(),
                json!({ "document": bad }),
            )
            .await
            .refused(400, "invalid_amount");
        let mut bad = document(&client, &until);
        bad["stages"][1]["percent"] = json!(70);
        owner
            .post_once(
                &server,
                &admin("quotations"),
                Uuid::new_v4(),
                json!({ "document": bad }),
            )
            .await
            .refused(409, "over_total");
        let mut bad = document(&client, &until);
        bad["lines"][0]["quantity"] = json!(1.555);
        owner
            .post_once(
                &server,
                &admin("quotations"),
                Uuid::new_v4(),
                json!({ "document": bad }),
            )
            .await
            .refused(400, "invalid_amount");
        let mut bad = document(&client, &until);
        for (details, fits) in [
            (format!("<p>{}</p>", "<strong>x</strong>".repeat(400)), true),
            (format!("<p>{}</p>", "x".repeat(2_000)), true),
            ("<p>x</p>".repeat(40), true),
            (format!("<p>{}</p>", "x".repeat(2_001)), false),
            (
                format!("<p>{}</p>", "<strong>x</strong>".repeat(500)),
                false,
            ),
            ("<p>x</p>".repeat(41), false),
            (
                format!(
                    "<ul>{}</ul><p>x{}</p>",
                    "<li><p>x</p></li>".repeat(20),
                    "<br>x".repeat(20)
                ),
                false,
            ),
        ] {
            bad["lines"][0]["details"] = json!(details);
            let answer = owner
                .post_once(
                    &server,
                    &admin("quotations"),
                    Uuid::new_v4(),
                    json!({ "document": bad }),
                )
                .await;
            if fits {
                ok(answer);
            } else {
                answer.refused(400, "invalid_description");
            }
        }
        let mut bad = document(&client, &until);
        bad["currency"] = json!("XYZ");
        owner
            .post_once(
                &server,
                &admin("quotations"),
                Uuid::new_v4(),
                json!({ "document": bad }),
            )
            .await
            .refused(400, "invalid_currency");

        let preview = owner
            .post(&server, &path(&pid, "/preview"), json!({}))
            .await;
        assert_eq!(preview.status, 200);
        assert_eq!(preview.headers["content-type"], "application/pdf");

        let issued_before = audits(&ctx, "quotation_issued").await;
        let issued = ok(owner.post(&server, &path(&pid, "/issue"), json!({})).await);
        assert_eq!(issued["number"], json!("Q-0001"));
        assert_eq!(issued["status"], json!("sent"));
        assert_eq!(issued["revision"], json!(0));
        assert_eq!(issued["versions"].as_array().unwrap().len(), 1);
        assert_eq!(issued["activity"][0]["kind"], json!("numbered"));
        assert_eq!(audits(&ctx, "quotation_issued").await, issued_before + 1);

        let url = issued["versions"][0]["pdfUrl"].as_str().unwrap().to_owned();
        let (status, headers, bytes) = owner.download(&server, &url).await;
        assert_eq!(status, 200);
        assert_eq!(headers["content-type"], "application/pdf");
        let source = String::from_utf8_lossy(&bytes);
        assert!(source.starts_with("%PDF"));
        assert!(source.contains("Q-0001"));
        assert!(source.contains("\\textbackslash{}input\\{/etc/passwd\\} \\& build"));
        assert!(!source.contains("\\input{/etc/passwd}"));
        assert!(source.contains(
            "{\\bfseries{}Daily} {\\itshape{}backups}\\par\n\\begin{itemize}\n\\item 12 months"
        ));
        assert!(source.contains("Agartala, Tripura (16), 799001, India"));
        assert!(!source.contains(", IN"));
        assert!(source.contains("CGST 9\\% (sample)"));
        assert!(source.contains("logo.png"));
        assert!(!source.contains("ArknoxStamp{Draft}"));
        // Without a draft, the preview is the stored PDF.
        let stored = owner
            .post(&server, &path(&pid, "/preview"), json!({}))
            .await;
        assert_eq!(stored.status, 200);

        // Issued: nothing to save until a new version is made.
        owner
            .put(
                &server,
                &path(&pid, "/draft"),
                json!({ "revision": 2, "document": changed }),
            )
            .await
            .refused(409, "locked");
        owner
            .delete(&server, &path(&pid, ""))
            .await
            .refused(409, "locked");
        let next = ok(owner
            .post(&server, &path(&pid, "/versions"), json!({}))
            .await);
        assert_eq!(next["revision"], json!(1));
        owner
            .post(&server, &path(&pid, "/versions"), json!({}))
            .await
            .refused(409, "locked");
        let again = ok(owner.post(&server, &path(&pid, "/issue"), json!({})).await);
        assert_eq!(again["number"], json!("Q-0001"));
        assert_eq!(again["versions"].as_array().unwrap().len(), 2);

        // Test 5: an issued version cannot change, even by SQL.
        let changed = ctx
            .db
            .execute_unprepared(
                "UPDATE quotation_versions SET title = 'x' WHERE issued_at IS NOT NULL",
            )
            .await;
        assert!(changed.is_err());

        let copy = ok(owner
            .post(&server, &path(&pid, "/duplicate"), json!({}))
            .await);
        let copy = copy["pid"].as_str().unwrap().to_owned();
        let shown = ok(owner.get(&server, &path(&copy, "")).await);
        assert_eq!(shown["status"], json!("draft"));
        assert!(shown.get("number").is_none());
        ok(owner.delete(&server, &path(&copy, "")).await);

        let withdrawn_before = audits(&ctx, "quotation_withdrawn").await;
        ok(owner
            .post(&server, &path(&pid, "/withdraw"), json!({}))
            .await);
        assert_eq!(
            audits(&ctx, "quotation_withdrawn").await,
            withdrawn_before + 1
        );
        owner
            .post(&server, &path(&pid, "/withdraw"), json!({}))
            .await
            .refused(409, "locked");
        let list = ok(owner.get(&server, &admin("quotations?view=closed")).await);
        assert_eq!(list["total"], json!(1));
        assert_eq!(list["items"][0]["status"], json!("withdrawn"));
        assert_eq!(list["items"][0]["number"], json!("Q-0001"));
        let found = ok(owner.get(&server, &admin("quotations?q=Q-0001")).await);
        assert_eq!(found["total"], json!(1));
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_repeated_key_makes_one_quotation() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let client = client(&server, &mut owner, "16").await;
        let until = day(&ctx, 30).await;
        let quotations = admin("quotations");
        let body = json!({ "document": document(&client, &until) });

        owner
            .post(&server, &quotations, body.clone())
            .await
            .refused(400, "invalid_request");
        assert_eq!(count(&ctx, "quotations").await, 0);

        // A double click: both requests arrive together.
        let key = Uuid::new_v4();
        let mut again = owner.clone();
        let (first, second) = tokio::join!(
            owner.post_once(&server, &quotations, key, body.clone()),
            again.post_once(&server, &quotations, key, body.clone()),
        );
        let (first, second) = (ok(first), ok(second));
        assert_eq!(first["pid"], second["pid"]);
        assert_eq!(count(&ctx, "quotations").await, 1);
        assert_eq!(count(&ctx, "quotation_versions").await, 1);

        let mut other = body.clone();
        other["document"]["title"] = json!("Another title");
        owner
            .post_once(&server, &quotations, key, other.clone())
            .await
            .refused(409, "idempotency_mismatch");

        // A late retry still finds the quotation after its draft was changed.
        let pid = first["pid"].as_str().unwrap();
        ok(owner
            .put(
                &server,
                &path(pid, "/draft"),
                json!({ "revision": 1, "document": other["document"] }),
            )
            .await);
        let late = ok(owner
            .post_once(&server, &quotations, key, body.clone())
            .await);
        assert_eq!(late["pid"], first["pid"]);
        assert_eq!(late["draft"]["title"], json!("Another title"));

        // The same document under another key is another quotation, and copies need no key.
        let new = ok(owner
            .post_once(&server, &quotations, Uuid::new_v4(), body)
            .await);
        assert_ne!(new["pid"], first["pid"]);
        ok(owner
            .post(&server, &path(pid, "/duplicate"), json!({}))
            .await);
        assert_eq!(count(&ctx, "quotations").await, 3);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn issuing_needs_a_complete_quotation_and_numbers_have_no_gaps() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let client = client(&server, &mut owner, "19").await;
        let until = day(&ctx, 30).await;
        let first = ok(owner
            .post_once(
                &server,
                &admin("quotations"),
                Uuid::new_v4(),
                json!({ "document": document(&client, &until) }),
            )
            .await);
        let first = first["pid"].as_str().unwrap().to_owned();

        // No company details yet: nothing is numbered.
        let answer = owner
            .post(&server, &path(&first, "/issue"), json!({}))
            .await;
        answer.refused(409, "incomplete");
        assert_eq!(answer.body["errors"]["missing"], json!(["company"]));
        assert_eq!(
            number(&ctx, "SELECT last::bigint FROM quotation_counter").await,
            0
        );

        company(&ctx).await;
        let mut empty = document(&client, &until);
        empty["lines"] = json!([]);
        empty["stages"] = json!([]);
        empty["title"] = json!("");
        let second = ok(owner
            .post_once(
                &server,
                &admin("quotations"),
                Uuid::new_v4(),
                json!({ "document": empty }),
            )
            .await);
        let second = second["pid"].as_str().unwrap().to_owned();
        let answer = owner
            .post(&server, &path(&second, "/issue"), json!({}))
            .await;
        answer.refused(409, "incomplete");
        assert_eq!(answer.body["errors"]["missing"], json!(["title", "items"]));
        let mut unnamed = document(&client, &until);
        unnamed["stages"][0]["title"] = json!(" ");
        let third = ok(owner
            .post_once(
                &server,
                &admin("quotations"),
                Uuid::new_v4(),
                json!({ "document": unnamed }),
            )
            .await);
        let third = third["pid"].as_str().unwrap().to_owned();
        let answer = owner
            .post(&server, &path(&third, "/issue"), json!({}))
            .await;
        answer.refused(409, "incomplete");
        assert_eq!(answer.body["errors"]["missing"], json!(["stages"]));
        ok(owner.delete(&server, &path(&third, "")).await);
        let mut long = document(&client, &until);
        long["stages"][0]["title"] = json!("a".repeat(121));
        owner
            .post_once(
                &server,
                &admin("quotations"),
                Uuid::new_v4(),
                json!({ "document": long }),
            )
            .await
            .refused(400, "invalid_name");

        // Test 4: a failed issue uses no number; deleting drafts leaves no gap.
        ok(owner.delete(&server, &path(&second, "")).await);
        let issued = ok(owner
            .post(&server, &path(&first, "/issue"), json!({}))
            .await);
        assert_eq!(issued["number"], json!("Q-0001"));
        // Another state: IGST.
        assert_eq!(
            issued["versions"][0]["totals"]["taxes"][0]["kind"],
            json!("igst")
        );
        let third = ok(owner
            .post_once(
                &server,
                &admin("quotations"),
                Uuid::new_v4(),
                json!({ "document": document(&client, &until) }),
            )
            .await);
        let third = third["pid"].as_str().unwrap().to_owned();
        let issued = ok(owner
            .post(&server, &path(&third, "/issue"), json!({}))
            .await);
        assert_eq!(issued["number"], json!("Q-0002"));

        let past = day(&ctx, -1).await;
        let late = ok(owner
            .post_once(
                &server,
                &admin("quotations"),
                Uuid::new_v4(),
                json!({ "document": document(&client, &past) }),
            )
            .await);
        let late = late["pid"].as_str().unwrap().to_owned();
        let answer = owner.post(&server, &path(&late, "/issue"), json!({})).await;
        assert_eq!(answer.body["errors"]["missing"], json!(["valid_until"]));
        assert_eq!(
            number(&ctx, "SELECT last::bigint FROM quotation_counter").await,
            2
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn twenty_parallel_issues_take_consecutive_numbers() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        company(&ctx).await;
        let client = client(&server, &mut owner, "16").await;
        let until = day(&ctx, 30).await;
        let mut pids = Vec::new();
        for _ in 0..20 {
            let created = ok(owner
                .post_once(
                    &server,
                    &admin("quotations"),
                    Uuid::new_v4(),
                    json!({ "document": document(&client, &until) }),
                )
                .await);
            pids.push(created["pid"].as_str().unwrap().to_owned());
        }
        let calls = pids.iter().map(|pid| {
            let mut browser = owner.clone();
            let server = &server;
            let pid = pid.clone();
            async move { browser.post(server, &path(&pid, "/issue"), json!({})).await }
        });
        let answers = futures_util::future::join_all(calls).await;
        let mut numbers: Vec<String> = answers
            .into_iter()
            .map(|answer| answer.ok()["number"].as_str().unwrap().to_owned())
            .collect();
        numbers.sort();
        let expected: Vec<String> = (1..=20).map(|n| format!("Q-{n:04}")).collect();
        assert_eq!(numbers, expected);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn quotations_are_for_billing_staff_only() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut support = staff(&server, &ctx, "support@example.org", Role::Support).await;
        support
            .get(&server, &admin("quotations"))
            .await
            .refused(404, "not_found");
        let unknown = "00000000-0000-4000-8000-000000000000";
        support
            .form(
                &server,
                false,
                &path(unknown, "/acceptance"),
                acceptance("2026-01-01", "PO-1"),
            )
            .await
            .refused(404, "not_found");
        support
            .get(&server, &path(unknown, "/acceptance/proof"))
            .await
            .refused(404, "not_found");
        let mut finance = staff(&server, &ctx, "finance@example.org", Role::Finance).await;
        ok(finance.get(&server, &admin("quotations")).await);
        finance
            .get(&server, &admin("quotations?view=archived"))
            .await
            .refused(400, "invalid_request");
        finance
            .get(&server, &path(unknown, ""))
            .await
            .refused(404, "not_found");
        finance
            .get(&server, &path(unknown, "/acceptance/proof"))
            .await
            .refused(404, "not_found");
    })
    .await;
}

/// A numbered quotation for a new client, linked to a new lead.
async fn issued(
    server: &loco_rs::TestServer,
    ctx: &loco_rs::app::AppContext,
    owner: &mut Browser,
    state: &str,
) -> (String, String) {
    company(ctx).await;
    let client = client(server, owner, state).await;
    let lead = ok(owner
        .post(
            server,
            &admin("leads"),
            json!({
                "title": "School ERP",
                "source": "referral",
                "contactName": "Meher Das",
                "email": format!("meher{state}@example.org"),
                "country": "in",
            }),
        )
        .await);
    let lead = lead["pid"].as_str().unwrap().to_owned();
    let until = day(ctx, 30).await;
    let created = ok(owner
        .post_once(
            server,
            &admin("quotations"),
            Uuid::new_v4(),
            json!({ "leadPid": lead, "document": document(&client, &until) }),
        )
        .await);
    let pid = created["pid"].as_str().unwrap().to_owned();
    ok(owner.post(server, &path(&pid, "/issue"), json!({})).await);
    (pid, lead)
}

fn acceptance(date: &str, reference: &str) -> MultipartForm {
    MultipartForm::new()
        .add_text("version", "1")
        .add_text("date", date.to_owned())
        .add_text("method", "purchase_order")
        .add_text("reference", reference.to_owned())
        .add_text("note", "Signed by the principal")
        .add_text("projectName", "School ERP")
}

#[tokio::test]
#[serial]
async fn staff_record_an_acceptance_which_creates_the_project() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (pid, lead) = issued(&server, &ctx, &mut owner, "16").await;
        // A rate change after issue does not reach the project.
        sql(&ctx, "UPDATE billing_settings SET tax_rate_bp = 1200").await;
        ok(owner
            .post(&server, &path(&pid, "/versions"), json!({}))
            .await);
        let today = day(&ctx, 0).await;
        let tomorrow = day(&ctx, 1).await;

        // Test 11: a reference or a proof file is needed.
        owner
            .form(
                &server,
                false,
                &path(&pid, "/acceptance"),
                acceptance(&today, " "),
            )
            .await
            .refused(400, "proof_required");
        owner
            .form(
                &server,
                false,
                &path(&pid, "/acceptance"),
                acceptance(&tomorrow, "PO-7"),
            )
            .await
            .refused(400, "invalid_request");
        // Not before the day it was issued.
        let yesterday = day(&ctx, -1).await;
        owner
            .form(
                &server,
                false,
                &path(&pid, "/acceptance"),
                acceptance(&yesterday, "PO-7"),
            )
            .await
            .refused(400, "invalid_request");
        // Only the version on screen is accepted, and it must be named.
        for (version, status, code) in [("2", 409, "version_changed"), ("", 400, "invalid_request")]
        {
            let form = MultipartForm::new()
                .add_text("version", version)
                .add_text("date", today.clone())
                .add_text("method", "email")
                .add_text("reference", "PO-7")
                .add_text("projectName", "School ERP");
            owner
                .form(&server, false, &path(&pid, "/acceptance"), form)
                .await
                .refused(status, code);
        }
        let bad = MultipartForm::new()
            .add_text("version", "1")
            .add_text("date", today.clone())
            .add_text("method", "phone")
            .add_text("reference", "PO-7")
            .add_text("projectName", "School ERP");
        owner
            .form(&server, false, &path(&pid, "/acceptance"), bad)
            .await
            .refused(400, "invalid_request");
        // Test 9: a billing failure leaves the quotation unaccepted.
        let unnamed = MultipartForm::new()
            .add_text("version", "1")
            .add_text("date", today.clone())
            .add_text("method", "email")
            .add_text("reference", "PO-7")
            .add_text("projectName", "<b>");
        owner
            .form(&server, false, &path(&pid, "/acceptance"), unnamed)
            .await
            .refused(400, "invalid_name");
        assert_eq!(count(&ctx, "projects").await, 0);
        let shown = ok(owner.get(&server, &path(&pid, "")).await);
        assert!(shown.get("acceptance").is_none());

        // Test 7: one project with the taxable amount, the version's rate and the stages.
        let proof = with_file(acceptance(&today, ""), "po.pdf", PDF.to_vec());
        let answer = ok(owner
            .form(&server, false, &path(&pid, "/acceptance"), proof)
            .await);
        let project = answer["projectPid"].as_str().unwrap().to_owned();
        let detail = detail(&server, &mut owner, &project).await;
        assert_eq!(detail["agreedAmount"], json!(1_250_000));
        assert_eq!(detail["taxRate"], json!(1800));
        assert_eq!(detail["instalments"][0]["title"], json!("Advance"));
        assert_eq!(detail["instalments"][0]["amount"], json!(500_000));
        assert_eq!(detail["instalments"][0]["due"], json!(today));
        assert_eq!(detail["instalments"][1]["amount"], json!(750_000));
        assert!(detail["instalments"][1].get("due").is_none());
        assert_eq!(detail["payments"], json!([]));

        let shown = ok(owner.get(&server, &path(&pid, "")).await);
        assert_eq!(shown["status"], json!("accepted"));
        assert_eq!(shown["acceptance"]["how"], json!("purchase_order"));
        assert_eq!(shown["acceptance"]["at"], json!(today));
        assert_eq!(shown["acceptance"]["version"], json!(1));
        assert_eq!(shown["acceptance"]["proof"], json!("po.pdf"));
        assert_eq!(shown["project"]["pid"], json!(project));
        // The unissued second version went.
        assert!(shown.get("draft").is_none());
        assert_eq!(shown["activity"][0]["kind"], json!("accepted"));
        let (status, _, bytes) = owner
            .download(&server, &path(&pid, "/acceptance/proof"))
            .await;
        assert_eq!(status, 200);
        assert_eq!(bytes, PDF);
        let lead = ok(owner.get(&server, &admin(&format!("leads/{lead}"))).await);
        assert_eq!(lead["status"], json!("won"));
        assert_eq!(audits(&ctx, "quotation_accepted").await, 1);
        assert_eq!(
            number(
                &ctx,
                "SELECT amount FROM audit_logs WHERE action = 'quotation_accepted'"
            )
            .await,
            1_475_000
        );

        // Test 8: once only.
        owner
            .form(
                &server,
                false,
                &path(&pid, "/acceptance"),
                acceptance(&today, "PO-8"),
            )
            .await
            .refused(409, "already_accepted");
        owner
            .post(&server, &path(&pid, "/withdraw"), json!({}))
            .await
            .refused(409, "locked");
        assert_eq!(count(&ctx, "projects").await, 1);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn parallel_acceptances_make_one_project() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (pid, _) = issued(&server, &ctx, &mut owner, "19").await;
        let today = day(&ctx, 0).await;
        let calls = (0..5).map(|n| {
            let mut browser = owner.clone();
            let server = &server;
            let path = path(&pid, "/acceptance");
            let form = acceptance(&today, &format!("PO-{n}"));
            async move { browser.form(server, false, &path, form).await }
        });
        let answers = futures_util::future::join_all(calls).await;
        let accepted = answers.iter().filter(|answer| answer.status == 200).count();
        assert_eq!(accepted, 1);
        for answer in answers.into_iter().filter(|answer| answer.status != 200) {
            answer.refused(409, "already_accepted");
        }
        assert_eq!(count(&ctx, "projects").await, 1);

        // An unnumbered quotation cannot be accepted.
        let client = client(&server, &mut owner, "20").await;
        let until = day(&ctx, 30).await;
        let draft = ok(owner
            .post_once(
                &server,
                &admin("quotations"),
                Uuid::new_v4(),
                json!({ "document": document(&client, &until) }),
            )
            .await);
        let draft = draft["pid"].as_str().unwrap().to_owned();
        owner
            .form(
                &server,
                false,
                &path(&draft, "/acceptance"),
                acceptance(&today, "PO-1"),
            )
            .await
            .refused(409, "locked");
    })
    .await;
}

fn sending(to: &str, expires: &str) -> Value {
    json!({
        "to": to,
        "cc": "accounts@example.org; owner@example.org",
        "subject": "Quotation for School ERP",
        "message": "<p>Hello Meher,</p><p>The quotation is <strong>below</strong>.</p><script>alert(1)</script>",
        "attach": true,
        "linkExpiresOn": expires,
    })
}

/// The newest mail written in code, with soft line breaks joined.
async fn last_mail() -> String {
    arknox_api::email::test_outbox()
        .await
        .pop()
        .unwrap()
        .replace("=\r\n", "")
}

#[tokio::test]
#[serial]
async fn staff_send_a_quotation_by_mail_with_its_pdf_and_link() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        company(&ctx).await;
        let client = client(&server, &mut owner, "16").await;
        let until = day(&ctx, 30).await;
        let created = ok(owner
            .post_once(
                &server,
                &admin("quotations"),
                Uuid::new_v4(),
                json!({ "document": document(&client, &until) }),
            )
            .await);
        let pid = created["pid"].as_str().unwrap().to_owned();
        let send = path(&pid, "/send");
        let key = Uuid::new_v4();
        let before = arknox_api::email::test_outbox().await.len();

        owner
            .post_once(&server, &send, key, sending("not an address", &until))
            .await
            .refused(400, "invalid_email");
        let yesterday = day(&ctx, -1).await;
        owner
            .post_once(
                &server,
                &send,
                key,
                sending("meher16@example.org", &yesterday),
            )
            .await
            .refused(400, "invalid_request");

        // Sending issues the draft, makes the link and queues the mail, which the test
        // queue sends at once.
        let sent = ok(owner
            .post_once(&server, &send, key, sending("meher16@example.org", &until))
            .await);
        assert_eq!(sent["number"], json!("Q-0001"));
        assert_eq!(sent["status"], json!("sent"));
        let url = sent["link"]["url"].as_str().unwrap().to_owned();
        let (page, token) = url.split_once("/q#").unwrap();
        assert!(page.starts_with("http"));
        assert_eq!(token.len(), 43);
        assert_eq!(sent["link"]["expiresAt"], json!(until));
        let mailed = sent["activity"]
            .as_array()
            .unwrap()
            .iter()
            .find(|item| item["kind"] == json!("sent"))
            .unwrap()
            .clone();
        assert_eq!(mailed["to"], json!("meher16@example.org"));
        assert_eq!(mailed["delivery"], json!("sent"));
        assert_eq!(mailed["version"], json!(1));
        assert_eq!(arknox_api::email::test_outbox().await.len(), before + 1);
        let mail = last_mail().await;
        assert!(mail.contains("To: meher16@example.org"));
        assert!(mail.contains("accounts@example.org"));
        assert!(mail.contains("Subject: Quotation for School ERP"));
        assert!(mail.contains("Q-0001-v1.pdf"));
        assert!(mail.contains(token));
        assert!(mail.contains("<strong>below</strong>"));
        assert!(!mail.contains("<script"));
        assert!(mail.contains("Hello Meher,"));
        // The job names the activity row only: no address or token waits in it.
        assert_eq!(
            number(
                &ctx,
                "SELECT count(*) FROM jobs WHERE kind = 'mail.quotation' \
                 AND args::text NOT LIKE '%@%' AND args ? 'activity'"
            )
            .await,
            1
        );
        assert_eq!(audits(&ctx, "quotation_sent").await, 1);

        // The same key sends nothing new.
        ok(owner
            .post_once(&server, &send, key, sending("meher16@example.org", &until))
            .await);
        assert_eq!(arknox_api::email::test_outbox().await.len(), before + 1);

        // A failed mail can be sent again, as it was written.
        let activity = mailed["pid"].as_str().unwrap().to_owned();
        sql(
            &ctx,
            "UPDATE quotation_activity SET mail_state = 'failed' WHERE kind = 'email'",
        )
        .await;
        let resent = ok(owner
            .post(
                &server,
                &path(&pid, &format!("/activity/{activity}/resend")),
                json!({}),
            )
            .await);
        assert_eq!(arknox_api::email::test_outbox().await.len(), before + 2);
        assert!(resent["activity"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item["pid"] == json!(activity) && item["delivery"] == json!("sent")));
        owner
            .post(
                &server,
                &path(&pid, &format!("/activity/{activity}/resend")),
                json!({}),
            )
            .await
            .refused(409, "locked");

        // A stored mail that cannot be read fails with a fixed code: serde's text, which
        // can quote the address, stays in the log.
        sql(
            &ctx,
            "UPDATE quotation_activity SET mail_state = 'queued', \
             mail = (mail - 'cc') || jsonb_build_object('kept_cc', mail->'cc', 'cc', 'accounts@example.org') \
             WHERE kind = 'email'",
        )
        .await;
        let broken = arknox_api::sales::mail::deliver(&ctx, uuid::Uuid::parse_str(&activity).unwrap())
            .await
            .unwrap_err();
        assert_eq!(broken.to_string(), "mail_payload_invalid");
        assert_eq!(arknox_api::jobs::error_code(&broken), "mail_payload_invalid");
        sql(
            &ctx,
            "UPDATE quotation_activity SET mail_state = 'sent', \
             mail = (mail - 'cc' - 'kept_cc') || jsonb_build_object('cc', mail->'kept_cc') \
             WHERE kind = 'email'",
        )
        .await;

        // Revoking ends the link; a new one has another token.
        ok(owner.delete(&server, &path(&pid, "/link")).await);
        let shown = ok(owner.get(&server, &path(&pid, "")).await);
        assert!(shown.get("link").is_none());
        assert_eq!(shown["activity"][0]["kind"], json!("link_revoked"));
        owner
            .delete(&server, &path(&pid, "/link"))
            .await
            .refused(409, "locked");
        let linked = ok(owner.post(&server, &path(&pid, "/link"), json!({})).await);
        let again = linked["link"]["url"].as_str().unwrap();
        assert_ne!(again, url);
        let copied = ok(owner.post(&server, &path(&pid, "/link"), json!({})).await);
        assert_eq!(copied["link"]["url"].as_str().unwrap(), again);
        assert_eq!(audits(&ctx, "quotation_link_changed").await, 2);

        // With senders set up but none on for sales mail, nothing is sent.
        sql(
            &ctx,
            "INSERT INTO mail_connections (pid, name, host, port, encryption, username, \
             password_secret, password_updated_at) VALUES (gen_random_uuid(), 'Local', \
             'localhost', 1025, 'none', '', '\\x00', now()); \
             INSERT INTO mail_senders (pid, from_name, from_address, connection_id, enabled) \
             SELECT gen_random_uuid(), 'Off', 'off@example.org', id, false FROM mail_connections",
        )
        .await;
        owner
            .post_once(
                &server,
                &send,
                Uuid::new_v4(),
                sending("meher16@example.org", &until),
            )
            .await
            .refused(409, "no_sender");
    })
    .await;
}

async fn resend(
    server: &loco_rs::TestServer,
    owner: &mut Browser,
    pid: &str,
    to: &str,
) -> crate::requests::admin::support::Answer {
    let shown = ok(owner.get(server, &path(pid, "")).await);
    let activity = shown["activity"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["to"] == json!(to))
        .unwrap()["pid"]
        .as_str()
        .unwrap()
        .to_owned();
    owner
        .post(
            server,
            &path(pid, &format!("/activity/{activity}/resend")),
            json!({}),
        )
        .await
}

#[tokio::test]
#[serial]
async fn sending_again_follows_the_version_and_the_address() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (pid, token) = mailed(&server, &ctx, &mut owner, "16").await;
        let until = day(&ctx, 30).await;
        ok(owner
            .post_once(
                &server,
                &path(&pid, "/send"),
                Uuid::new_v4(),
                sending("other@example.org", &until),
            )
            .await);
        ok(ask_code(&server, &token).await);
        let code = mailed_code().await;
        sql(
            &ctx,
            "UPDATE quotation_activity SET mail_state = 'failed' WHERE kind = 'email'",
        )
        .await;

        // The address mailed last again gets the codes; one mailed to the other address ends.
        assert_eq!(code.len(), 6);
        ok(resend(&server, &mut owner, &pid, "meher16@example.org").await);
        assert_eq!(
            number(
                &ctx,
                "SELECT count(*) FROM quotations WHERE sent_to = 'meher16@example.org'"
            )
            .await,
            1
        );
        assert_eq!(
            number(
                &ctx,
                "SELECT count(*) FROM quotation_codes WHERE used_at IS NULL AND expires_at > now()"
            )
            .await,
            0
        );

        // A mail with an older version's PDF is not sent again.
        ok(owner
            .post(&server, &path(&pid, "/versions"), json!({}))
            .await);
        ok(owner.post(&server, &path(&pid, "/issue"), json!({})).await);
        let before = arknox_api::email::test_outbox().await.len();
        resend(&server, &mut owner, &pid, "other@example.org")
            .await
            .refused(409, "locked");
        assert_eq!(arknox_api::email::test_outbox().await.len(), before);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_link_no_key_opens_any_more_is_replaced() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (pid, old) = mailed(&server, &ctx, &mut owner, "16").await;
        ok(ask_code(&server, &old).await);
        // As after the key that sealed it was dropped.
        sql(&ctx, "UPDATE quotations SET token_sealed = 'AAAA'").await;
        let linked = ok(owner.post(&server, &path(&pid, "/link"), json!({})).await);
        let url = linked["link"]["url"].as_str().unwrap();
        let token = url.split_once('#').unwrap().1;
        assert_ne!(token, old);
        Browser::default()
            .post(&server, &format!("{LINK}/view"), json!({ "token": old }))
            .await
            .refused(404, "link_unavailable");
        ok(Browser::default()
            .post(&server, &format!("{LINK}/view"), json!({ "token": token }))
            .await);
        assert_eq!(
            number(
                &ctx,
                "SELECT count(*) FROM quotation_codes WHERE used_at IS NULL AND expires_at > now()"
            )
            .await,
            0
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_quoted_lead_stays_with_its_client() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (_, lead) = issued(&server, &ctx, &mut owner, "16").await;
        let other = client(&server, &mut owner, "19").await;
        let path = admin(&format!("leads/{lead}"));
        let shown = ok(owner.get(&server, &path).await);
        let kept = shown["client"]["pid"].clone();
        assert!(kept.is_string());

        let mut details = json!({
            "title": "School ERP, phase 2",
            "source": "referral",
            "contactName": "Meher Das",
            "email": "new@example.org",
            "country": "in",
        });
        ok(owner
            .patch(&server, &path, json!({ "details": details }))
            .await);
        let shown = ok(owner.get(&server, &path).await);
        assert_eq!(shown["title"], json!("School ERP, phase 2"));
        assert_eq!(shown["client"]["pid"], kept);
        details["clientPid"] = json!(other);
        owner
            .patch(&server, &path, json!({ "details": details }))
            .await
            .refused(409, "locked");
    })
    .await;
}

const LINK: &str = "/api/v1/sales/quotation-link";

/// A quotation mailed to the client, with its view link token.
async fn mailed(
    server: &loco_rs::TestServer,
    ctx: &loco_rs::app::AppContext,
    owner: &mut Browser,
    state: &str,
) -> (String, String) {
    let (pid, _) = issued(server, ctx, owner, state).await;
    let until = day(ctx, 30).await;
    let sent = ok(owner
        .post_once(
            server,
            &path(&pid, "/send"),
            Uuid::new_v4(),
            sending(&format!("meher{state}@example.org"), &until),
        )
        .await);
    let url = sent["link"]["url"].as_str().unwrap();
    (pid, url.split_once('#').unwrap().1.to_owned())
}

/// The code in the newest code mail.
async fn mailed_code() -> String {
    let mail = last_mail().await;
    let (_, rest) = mail.split_once(" is ").expect("a code mail");
    rest.chars().take(6).collect()
}

async fn ask_code(
    server: &loco_rs::TestServer,
    token: &str,
) -> crate::requests::admin::support::Answer {
    Browser::default()
        .post(server, &format!("{LINK}/code"), json!({ "token": token }))
        .await
}

fn accepting(token: &str, version: i32, code: &str, ticket: &str) -> Value {
    json!({
        "token": token,
        "version": version,
        "code": code,
        "ticket": ticket,
        "name": "Meher Das",
        "designation": "Principal",
        "agreed": true,
    })
}

#[tokio::test]
#[serial]
async fn the_client_views_and_accepts_with_an_emailed_code() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (pid, token) = mailed(&server, &ctx, &mut owner, "16").await;
        let mut visitor = Browser::default();

        // Test 17: the page shows what the client needs and nothing else.
        let page = ok(visitor
            .post(&server, &format!("{LINK}/view"), json!({ "token": token }))
            .await);
        assert_eq!(page["state"], json!("open"));
        assert_eq!(page["number"], json!("Q-0001"));
        assert_eq!(page["client"], json!("Meher Works"));
        assert_eq!(page["lines"][0]["amount"], json!(50_000));
        assert_eq!(page["stages"][0]["amount"], json!(500_000));
        assert_eq!(page["totals"]["total"], json!(1_475_000));
        assert_eq!(
            crate::requests::public_ids::leaks(&page),
            Vec::<String>::new()
        );
        assert_eq!(
            page["company"]["lines"][2],
            json!("Agartala, Tripura (16), 799001, India")
        );
        let text = page.to_string();
        assert!(!text.contains("meher16@"), "no client email: {text}");
        assert!(!text.contains("pid"), "no public ids either: {text}");
        assert!(!text.contains("Owner"), "no staff name: {text}");
        assert_eq!(
            number(&ctx, "SELECT view_count::bigint FROM quotations").await,
            1
        );
        assert_eq!(
            number(
                &ctx,
                "SELECT count(*) FROM quotation_activity WHERE kind = 'opened'"
            )
            .await,
            1
        );
        let (status, headers, bytes) = {
            let response = server
                .post(&format!("{LINK}/pdf"))
                .add_header("x-test-client-ip", "10.9.9.1")
                .json(&json!({ "token": token }))
                .await;
            (
                response.status_code().as_u16(),
                response.headers().clone(),
                response.as_bytes().to_vec(),
            )
        };
        assert_eq!(status, 200);
        assert!(bytes.starts_with(b"%PDF"));
        assert_eq!(headers["referrer-policy"], "no-referrer");

        visitor
            .post(
                &server,
                &format!("{LINK}/view"),
                json!({ "token": "not-a-token" }),
            )
            .await
            .refused(404, "link_unavailable");
        // No code asked for yet.
        visitor
            .post(
                &server,
                &format!("{LINK}/accept"),
                accepting(&token, 1, "123456", ""),
            )
            .await
            .refused(400, "invalid_code");

        let asked = ok(ask_code(&server, &token).await);
        assert_eq!(asked["email"], json!("m***@example.org"));
        let ticket = asked["ticket"].as_str().unwrap().to_owned();
        assert_eq!(ticket.len(), 43);
        let code = mailed_code().await;
        assert_eq!(code.len(), 6);
        ask_code(&server, &token)
            .await
            .refused(429, "too_many_attempts");

        visitor
            .post(
                &server,
                &format!("{LINK}/accept"),
                accepting(&token, 2, &code, &ticket),
            )
            .await
            .refused(409, "version_changed");
        let wrong = if code == "000000" { "000001" } else { "000000" };
        visitor
            .post(
                &server,
                &format!("{LINK}/accept"),
                accepting(&token, 1, wrong, &ticket),
            )
            .await
            .refused(400, "invalid_code");
        // The right code without this browser's ticket counts for nothing.
        Browser::default()
            .post(
                &server,
                &format!("{LINK}/accept"),
                accepting(&token, 1, &code, "another-ticket"),
            )
            .await
            .refused(400, "invalid_code");
        for name in ["<b>", "Meher \u{202e}saD"] {
            let mut unnamed = accepting(&token, 1, &code, &ticket);
            unnamed["name"] = json!(name);
            visitor
                .post(&server, &format!("{LINK}/accept"), unnamed)
                .await
                .refused(400, "invalid_name");
        }

        let before = arknox_api::email::test_outbox().await.len();
        ok(visitor
            .post(
                &server,
                &format!("{LINK}/accept"),
                accepting(&token, 1, &code, &ticket),
            )
            .await);
        assert_eq!(count(&ctx, "projects").await, 1);
        let shown = ok(owner.get(&server, &path(&pid, "")).await);
        assert_eq!(shown["status"], json!("accepted"));
        assert_eq!(shown["acceptance"]["how"], json!("link"));
        assert_eq!(shown["acceptance"]["by"], json!("Meher Das"));
        assert_eq!(shown["acceptance"]["designation"], json!("Principal"));
        assert_eq!(
            number(
                &ctx,
                "SELECT count(*) FROM audit_logs WHERE action = 'quotation_accepted' \
                 AND staff_id IS NULL AND reason = 'Meher Das'"
            )
            .await,
            1
        );
        // The confirmation goes to the client and to the company.
        let outbox = arknox_api::email::test_outbox().await;
        assert_eq!(outbox.len(), before + 2);
        assert!(outbox[before].contains("To: meher16@example.org"));
        // The date is written out in the document language, not as 2026-12-19.
        let today = day(&ctx, 0).await;
        assert!(!outbox[before].contains(&today), "{}", outbox[before]);
        assert!(outbox[before + 1].contains("To: hello@arknox.example.org"));

        let page = ok(visitor
            .post(&server, &format!("{LINK}/view"), json!({ "token": token }))
            .await);
        assert_eq!(page["state"], json!("accepted"));
        assert_eq!(page["accepted"]["name"], json!("Meher Das"));
        visitor
            .post(
                &server,
                &format!("{LINK}/accept"),
                accepting(&token, 1, &code, &ticket),
            )
            .await
            .refused(409, "already_accepted");
        ask_code(&server, &token)
            .await
            .refused(409, "already_accepted");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn codes_allow_five_tries_and_links_end() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (pid, token) = mailed(&server, &ctx, &mut owner, "19").await;
        let first_ticket = ok(ask_code(&server, &token).await)["ticket"]
            .as_str()
            .unwrap()
            .to_owned();
        let first = mailed_code().await;
        // Sending again ends the code mailed before.
        let until = day(&ctx, 30).await;
        ok(owner
            .post_once(
                &server,
                &path(&pid, "/send"),
                Uuid::new_v4(),
                sending("meher19@example.org", &until),
            )
            .await);
        Browser::default()
            .post(
                &server,
                &format!("{LINK}/accept"),
                accepting(&token, 1, &first, &first_ticket),
            )
            .await
            .refused(400, "invalid_code");
        sql(
            &ctx,
            "UPDATE quotation_codes SET created_at = created_at - interval '2 minutes'",
        )
        .await;
        let ticket = ok(ask_code(&server, &token).await)["ticket"]
            .as_str()
            .unwrap()
            .to_owned();
        let code = mailed_code().await;
        let wrong = if code == "000000" { "000001" } else { "000000" };

        // Test 10: twenty parallel guesses use at most the five tries.
        let calls = (0..20).map(|_| {
            let server = &server;
            let body = accepting(&token, 1, wrong, &ticket);
            async move {
                Browser::default()
                    .post(server, &format!("{LINK}/accept"), body)
                    .await
            }
        });
        let answers = futures_util::future::join_all(calls).await;
        assert!(answers
            .iter()
            .all(|answer| answer.status == 400 || answer.status == 429));
        assert_eq!(
            number(&ctx, "SELECT max(attempts)::bigint FROM quotation_codes").await,
            5
        );
        Browser::default()
            .post(
                &server,
                &format!("{LINK}/accept"),
                accepting(&token, 1, &code, &ticket),
            )
            .await
            .refused(429, "too_many_attempts");
        assert_eq!(count(&ctx, "projects").await, 0);

        // An expired link shows the page without accepting.
        sql(
            &ctx,
            "UPDATE quotations SET link_expires_on = current_date - 2",
        )
        .await;
        let page = ok(Browser::default()
            .post(&server, &format!("{LINK}/view"), json!({ "token": token }))
            .await);
        assert_eq!(page["state"], json!("expired"));
        ask_code(&server, &token).await.refused(409, "expired");
        Browser::default()
            .post(&server, &format!("{LINK}/pdf"), json!({ "token": token }))
            .await
            .refused(409, "expired");

        // Revoked and withdrawn links answer the same.
        ok(owner.delete(&server, &path(&pid, "/link")).await);
        Browser::default()
            .post(&server, &format!("{LINK}/view"), json!({ "token": token }))
            .await
            .refused(404, "link_unavailable");
        let linked = ok(owner.post(&server, &path(&pid, "/link"), json!({})).await);
        let token = linked["link"]["url"]
            .as_str()
            .unwrap()
            .split_once('#')
            .unwrap()
            .1
            .to_owned();
        ok(owner
            .post(&server, &path(&pid, "/withdraw"), json!({}))
            .await);
        Browser::default()
            .post(&server, &format!("{LINK}/view"), json!({ "token": token }))
            .await
            .refused(404, "link_unavailable");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_new_version_restarts_the_link_and_a_suspended_client_cannot_accept() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (pid, token) = mailed(&server, &ctx, &mut owner, "20").await;
        // The link sent with version 1 has run out, two days ago on the company's calendar.
        let expired_on = day(&ctx, -2).await;
        sql(
            &ctx,
            &format!("UPDATE quotations SET link_expires_on = '{expired_on}'"),
        )
        .await;
        let page = ok(Browser::default()
            .post(&server, &format!("{LINK}/view"), json!({ "token": token }))
            .await);
        assert_eq!(page["state"], json!("expired"));
        // The list shows the same day that made it expire, as the quotation page does.
        let list = ok(owner.get(&server, &admin("quotations?view=closed")).await);
        assert_eq!(list["items"][0]["validUntil"], json!(expired_on), "{list}");

        let shown = ok(owner.get(&server, &path(&pid, "")).await);
        assert_eq!(shown["opened"]["count"], json!(1));
        assert!(shown["opened"]["at"].is_string());

        // Version 2 is issued: the same link shows it until its own valid-until date.
        ok(owner
            .post(&server, &path(&pid, "/versions"), json!({}))
            .await);
        ok(owner.post(&server, &path(&pid, "/issue"), json!({})).await);
        assert_eq!(
            number(
                &ctx,
                "SELECT count(*) FROM quotations q JOIN quotation_versions v \
                 ON v.quotation_id = q.id AND v.n = q.current_version \
                 WHERE q.current_version = 2 AND q.link_expires_on = v.valid_until"
            )
            .await,
            1
        );
        // Nobody opened version 2 yet, and only version 1's issue gave the number.
        let shown = ok(owner.get(&server, &path(&pid, "")).await);
        assert_eq!(shown["opened"], json!({ "count": 0 }));
        let issues: Vec<_> = shown["activity"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|row| row["kind"] == "issued" || row["kind"] == "numbered")
            .map(|row| (row["kind"].clone(), row["version"].clone()))
            .collect();
        assert_eq!(
            issues,
            [(json!("issued"), json!(2)), (json!("numbered"), json!(1))]
        );
        let page = ok(Browser::default()
            .post(&server, &format!("{LINK}/view"), json!({ "token": token }))
            .await);
        assert_eq!(page["state"], json!("open"));
        let shown = ok(owner.get(&server, &path(&pid, "")).await);
        assert_ne!(shown["status"], json!("expired"));
        assert_eq!(shown["opened"]["count"], json!(1));
        assert!(shown["opened"]["at"].is_string());

        // A suspended client's link still opens, but accepts nothing.
        let ticket = ok(ask_code(&server, &token).await)["ticket"]
            .as_str()
            .unwrap()
            .to_owned();
        let code = mailed_code().await;
        sql(
            &ctx,
            "UPDATE organizations SET suspended_at = now(), suspension_reason = 'test', \
             suspended_by = (SELECT min(id) FROM staff)",
        )
        .await;
        Browser::default()
            .post(
                &server,
                &format!("{LINK}/accept"),
                accepting(&token, 2, &code, &ticket),
            )
            .await
            .refused(404, "link_unavailable");
        assert_eq!(count(&ctx, "projects").await, 0);
        assert_eq!(
            number(
                &ctx,
                "SELECT count(*) FROM quotations WHERE accepted_at IS NOT NULL"
            )
            .await,
            0
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn the_builder_defaults_carry_the_billing_day_and_company() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        company(&ctx).await;
        let defaults = ok(owner.get(&server, &admin("quotations/defaults")).await);
        assert_eq!(defaults["today"], json!(day(&ctx, 0).await));
        assert_eq!(defaults["companyName"], json!("Sample Trade"));
        assert_eq!(defaults["seller"]["country"], json!("IN"));
        assert_eq!(
            crate::requests::public_ids::leaks(&defaults),
            Vec::<String>::new()
        );
        Browser::default()
            .get(&server, &admin("quotations/defaults"))
            .await
            .refused(404, "not_found");
    })
    .await;
}

/// Asks for a code from one fixed address.
async fn ask_code_from(server: &loco_rs::TestServer, token: &str, ip: &str) -> (u16, Value) {
    let response = server
        .post(&format!("{LINK}/code"))
        .add_header("x-test-client-ip", ip)
        .json(&json!({ "token": token }))
        .await;
    (
        response.status_code().as_u16(),
        serde_json::from_str(&response.text()).unwrap_or(Value::Null),
    )
}

#[tokio::test]
#[serial]
async fn another_holder_of_the_link_cannot_end_or_use_up_the_clients_code() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (_, token) = mailed(&server, &ctx, &mut owner, "21").await;
        let (status, asked) = ask_code_from(&server, &token, "10.20.0.1").await;
        assert_eq!(status, 200);
        let ticket = asked["ticket"].as_str().unwrap().to_owned();
        let code = mailed_code().await;
        let wrong = if code == "000000" { "000001" } else { "000000" };

        // A minute later someone with a forwarded link asks for a code of their own and
        // tries it again and again: the client's code is neither ended nor tried.
        sql(
            &ctx,
            "UPDATE quotation_codes SET created_at = created_at - interval '2 minutes'",
        )
        .await;
        let (status, theirs) = ask_code_from(&server, &token, "10.20.0.2").await;
        assert_eq!(status, 200);
        let their_ticket = theirs["ticket"].as_str().unwrap().to_owned();
        assert_ne!(their_ticket, ticket);
        for _ in 0..6 {
            Browser::default()
                .post(
                    &server,
                    &format!("{LINK}/accept"),
                    accepting(&token, 1, wrong, &their_ticket),
                )
                .await;
        }
        assert_eq!(
            number(
                &ctx,
                "SELECT attempts::bigint FROM quotation_codes WHERE requested_from = '10.20.0.1'"
            )
            .await,
            0
        );
        ok(Browser::default()
            .post(
                &server,
                &format!("{LINK}/accept"),
                accepting(&token, 1, &code, &ticket),
            )
            .await);
        assert_eq!(count(&ctx, "projects").await, 1);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn one_address_may_ask_for_three_codes_an_hour() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (_, token) = mailed(&server, &ctx, &mut owner, "22").await;
        // Each code is tried once and a minute old, so neither the kept-code rule nor the
        // one-a-minute rule decides; only the address limit does.
        let age = "UPDATE quotation_codes SET attempts = 1, \
                   created_at = created_at - interval '2 minutes'";
        for _ in 0..3 {
            assert_eq!(
                ask_code_from(&server, &token, "2001:db8:1:2::5").await.0,
                200
            );
            sql(&ctx, age).await;
        }
        // Another address in the same IPv6 /64 counts as the same client.
        let (status, body) = ask_code_from(&server, &token, "2001:db8:1:2::99").await;
        assert_eq!(
            (status, body["error"].clone()),
            (429, json!("too_many_attempts"))
        );
        assert_eq!(ask_code_from(&server, &token, "10.30.0.1").await.0, 200);
        assert_eq!(
            number(
                &ctx,
                "SELECT count(*) FROM quotation_codes WHERE requested_from = '2001:db8:1:2::'"
            )
            .await,
            3
        );
    })
    .await;
}
