//! Bank transfers a client reports and staff approve or reject (`projects-billing.md`,
//! "Reporting a bank transfer").

use arknox_api::{app::App, staff_access::Role};
use axum_test::multipart::{MultipartForm, Part};
use loco_rs::{app::AppContext, testing::prelude::*, TestServer};
use sea_orm::ConnectionTrait;
use serde_json::{json, Value};
use serial_test::serial;
use uuid::Uuid;

use super::support::{
    admin, another_day_than_utc, audits, balance, cash, count, covered, credit, customer, day,
    detail, fresh_code, instalment, line, mail_day, number, ok, open_transfers, org, owner,
    project, record, staff,
};
use crate::requests::{
    admin::support::{environment, Answer, Browser},
    mailbox::{mail_texts, sent},
    sales::PDF,
};

const CLIENT: &str = "client@example.org";

async fn sql(ctx: &AppContext, statement: &str) {
    ctx.db
        .execute_unprepared(statement)
        .await
        .unwrap_or_else(|error| panic!("{statement}: {error}"));
}

fn form(amount: i64, reference: &str) -> MultipartForm {
    MultipartForm::new()
        .add_text("amount", amount.to_string())
        .add_text("reference", reference.to_owned())
}

async fn report(
    server: &TestServer,
    client: &mut Browser,
    organization: &str,
    project: &str,
    form: MultipartForm,
) -> Answer {
    let path = org(organization, &format!("projects/{project}/transfers"));
    client.form_once(server, &path, Uuid::new_v4(), form).await
}

async fn waiting(server: &TestServer, staff: &mut Browser) -> Value {
    ok(staff.get(server, &admin("billing")).await)["transfers"].clone()
}

async fn approve(server: &TestServer, staff: &mut Browser, pid: &str, body: Value) -> Answer {
    staff
        .post(
            server,
            &admin(&format!("bank-transfers/{pid}/approve")),
            body,
        )
        .await
}

async fn verify(ctx: &AppContext, email: &str) {
    sql(
        ctx,
        &format!("UPDATE users SET email_verified_at = now() WHERE email = '{email}'"),
    )
    .await;
}

#[tokio::test]
#[serial]
async fn clients_report_transfers_only_while_staff_allow_it() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (mut client, organization) = customer(&server, CLIENT).await;
        let pid = project(&server, &mut owner, &organization, "Site", "INR", 1_000_000).await;

        report(
            &server,
            &mut client,
            &organization,
            &pid,
            form(100_000, "UTR 1"),
        )
        .await
        .refused(409, "bank_transfer_unavailable");
        let bank = ok(client
            .get(&server, &org(&organization, "bank-account"))
            .await);
        assert_eq!(bank["transfers"], json!(false));

        // Only an Owner turns it on, with a fresh code.
        let mut finance = staff(&server, &ctx, "finance@example.org", Role::Finance).await;
        finance
            .put(
                &server,
                &admin("bank-transfers/switch"),
                json!({ "on": true, "code": "000000" }),
            )
            .await
            .refused(404, "not_found");
        owner
            .put(
                &server,
                &admin("bank-transfers/switch"),
                json!({ "on": true, "code": "000000" }),
            )
            .await
            .refused(400, "invalid_code");
        open_transfers(&server, &ctx, &mut owner).await;
        assert_eq!(audits(&ctx, "settings_updated").await, 3);
        let bank = ok(client
            .get(&server, &org(&organization, "bank-account"))
            .await);
        assert_eq!(bank["transfers"], json!(true));

        ok(report(
            &server,
            &mut client,
            &organization,
            &pid,
            form(100_000, "UTR 1"),
        )
        .await);
        assert_eq!(count(&ctx, "bank_transfers").await, 1);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_filled_in_account_still_waits_for_the_switch() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (mut client, organization) = customer(&server, CLIENT).await;
        let pid = project(&server, &mut owner, &organization, "Site", "INR", 1_000_000).await;
        let bank = json!({
            "on": false,
            "holder": "Sample Company",
            "bankName": "State Bank of India",
            "accountNumber": "392100004821",
            "ifsc": "SBIN0001234",
            "upiId": "",
            "swift": "",
            "instructions": "",
            "code": fresh_code(&ctx).await,
        });
        ok(owner
            .put(&server, &admin("settings/bank-transfer"), bank)
            .await);

        report(
            &server,
            &mut client,
            &organization,
            &pid,
            form(100_000, "UTR 1"),
        )
        .await
        .refused(409, "bank_transfer_unavailable");

        ok(owner
            .patch(
                &server,
                &admin("settings/bank-transfer/clients"),
                json!({ "show": true, "code": fresh_code(&ctx).await }),
            )
            .await);
        report(
            &server,
            &mut client,
            &organization,
            &pid,
            form(100_000, "UTR 1"),
        )
        .await
        .refused(409, "transfers_off");
        assert_eq!(count(&ctx, "bank_transfers").await, 0);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn saving_the_bank_account_leaves_the_transfer_switch_alone() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        open_transfers(&server, &ctx, &mut owner).await;
        let switches = audits(&ctx, "settings_updated").await;

        // The account form sends `on: false`; only the audited switch may change it.
        let bank = json!({
            "on": false,
            "holder": "Sample Company Pvt Ltd",
            "bankName": "State Bank of India",
            "accountNumber": "392100004821",
            "ifsc": "SBIN0001234",
            "upiId": "",
            "swift": "",
            "instructions": "",
            "code": fresh_code(&ctx).await,
        });
        ok(owner
            .put(&server, &admin("settings/bank-transfer"), bank)
            .await);
        let saved = ok(owner.get(&server, &admin("settings/bank-transfer")).await);
        assert_eq!(saved["on"], json!(true));
        assert_eq!(saved["holder"], json!("Sample Company Pvt Ltd"));
        assert_eq!(audits(&ctx, "settings_updated").await, switches + 1);

        ok(owner
            .put(
                &server,
                &admin("bank-transfers/switch"),
                json!({ "on": false, "code": fresh_code(&ctx).await }),
            )
            .await);
        let bank = json!({
            "on": true,
            "holder": "Sample Company",
            "bankName": "State Bank of India",
            "accountNumber": "392100004821",
            "ifsc": "SBIN0001234",
            "upiId": "",
            "swift": "",
            "instructions": "",
            "code": fresh_code(&ctx).await,
        });
        ok(owner
            .put(&server, &admin("settings/bank-transfer"), bank)
            .await);
        let saved = ok(owner.get(&server, &admin("settings/bank-transfer")).await);
        assert_eq!(saved["on"], json!(false));
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_report_reserves_its_bills_and_is_checked() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        open_transfers(&server, &ctx, &mut owner).await;
        let (mut client, organization) = customer(&server, CLIENT).await;
        let pid = project(&server, &mut owner, &organization, "Site", "INR", 5_000_000).await;
        let today = day(&ctx, 0).await;
        let design = instalment(&server, &mut owner, &pid, "Design", 2_000_000, Some(&today)).await;
        let build = instalment(&server, &mut owner, &pid, "Build", 2_000_000, None).await;

        // More than is open, nothing, or a bad reference.
        report(
            &server,
            &mut client,
            &organization,
            &pid,
            form(5_000_001, "UTR 1"),
        )
        .await
        .refused(400, "invalid_amount");
        report(&server, &mut client, &organization, &pid, form(0, "UTR 1"))
            .await
            .refused(400, "invalid_amount");
        report(
            &server,
            &mut client,
            &organization,
            &pid,
            form(1_000, " - "),
        )
        .await
        .refused(400, "reference_required");
        // A plain member sees no money; a stranger sees no project.
        let (mut stranger, _) = customer(&server, "stranger@example.org").await;
        report(
            &server,
            &mut stranger,
            &organization,
            &pid,
            form(1_000, "UTR 1"),
        )
        .await
        .refused(404, "not_found");

        // Pays Build first, then Design.
        let key = Uuid::new_v4();
        let path = org(&organization, &format!("projects/{pid}/transfers"));
        let body = || form(2_500_000, "UTR-555 01").add_text("instalment", build.clone());
        let first = ok(client.form_once(&server, &path, key, body()).await);
        let again = ok(client.form_once(&server, &path, key, body()).await);
        assert_eq!(first, again);
        client
            .form_once(&server, &path, key, form(10, "UTR-555 01"))
            .await
            .refused(409, "idempotency_mismatch");
        report(
            &server,
            &mut client,
            &organization,
            &pid,
            form(1_000, "UTR 2"),
        )
        .await
        .refused(409, "transfer_pending");

        let projects = ok(client.get(&server, &org(&organization, "projects")).await);
        let transfer = &projects[0]["transfers"][0];
        assert_eq!(transfer["amount"], json!(2_500_000));
        assert_eq!(transfer["reference"], json!("UTR-555 01"));
        assert_eq!(
            transfer["parts"],
            json!([
                { "instalmentPid": build, "title": "Build", "amount": 2_000_000, "settles": true },
                { "instalmentPid": design, "title": "Design", "amount": 500_000, "settles": false },
            ])
        );

        // Auto-pay leaves the reserved bills alone, even with money in the balance.
        credit(&server, &ctx, &mut owner, &organization, 5_000_000).await;
        assert_eq!(balance(&ctx, &organization, "INR").await, 5_000_000);
        assert_eq!(count(&ctx, "project_payments").await, 0);

        let staff_view = waiting(&server, &mut owner).await;
        let row = line(&staff_view, "status", "pending");
        // Tax is worked out per instalment: 18% of 2,000,000 and of 500,000.
        assert_eq!(row["amount"], json!(2_500_000));
        assert_eq!(row["tax"], json!(450_000));
        assert_eq!(row["instalmentPid"], json!(build));
        assert_eq!(row["duplicate"], json!(false));
        assert!(row.get("file").is_none());
        assert_eq!(
            number(
                &ctx,
                "SELECT count(*) FROM audit_logs WHERE action = 'billing.transfer_reported'"
            )
            .await,
            1
        );
        // The client's activity names the project and the reference, with the money apart.
        let activity = ok(owner
            .get(&server, &admin(&format!("clients/{organization}/activity")))
            .await);
        let row = line(&activity, "action", "transfer_reported");
        assert_eq!(row["target"], json!("Site; reference UTR-555 01"));
        assert_eq!(
            row["amount"],
            json!({ "amount": 2_950_000, "currency": "INR" })
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn approval_pays_the_project_once_and_mails_the_client() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        open_transfers(&server, &ctx, &mut owner).await;
        let (mut client, organization) = customer(&server, CLIENT).await;
        verify(&ctx, CLIENT).await;
        let pid = project(&server, &mut owner, &organization, "Site", "INR", 2_000_000).await;
        let design = instalment(&server, &mut owner, &pid, "Design", 2_000_000, None).await;
        let with_file = form(2_000_000, "UTR 777")
            .add_part("file", Part::bytes(PDF.to_vec()).file_name("proof.pdf"));
        let created = ok(report(&server, &mut client, &organization, &pid, with_file).await);
        let transfer = created["pid"].as_str().unwrap().to_owned();

        let mut finance = staff(&server, &ctx, "finance@example.org", Role::Finance).await;
        let listed = waiting(&server, &mut finance).await;
        assert_eq!(listed[0]["file"]["name"], json!("proof.pdf"));
        let (status, headers, bytes) = finance
            .download(&server, &admin(&format!("bank-transfers/{transfer}/file")))
            .await;
        assert_eq!(status, 200);
        assert_eq!(headers["content-type"], "application/pdf");
        assert_eq!(bytes, PDF);

        // More than claimed needs an Owner and a code.
        approve(
            &server,
            &mut finance,
            &transfer,
            json!({ "received": 2_360_001 }),
        )
        .await
        .refused(403, "owner_only");

        let before = sent(&ctx);
        ok(approve(
            &server,
            &mut finance,
            &transfer,
            json!({ "received": 2_360_000 }),
        )
        .await);
        let mails = mail_texts(&ctx, before);
        assert_eq!(mails.len(), 1, "{mails:?}");
        assert!(
            mails[0].contains("Payment received for Site"),
            "{}",
            mails[0]
        );
        assert!(mails[0].contains("Bank transfer"), "{}", mails[0]);

        // Again with the same money: nothing more. With other money: refused.
        ok(approve(
            &server,
            &mut finance,
            &transfer,
            json!({ "received": 2_360_000 }),
        )
        .await);
        approve(&server, &mut finance, &transfer, json!({ "received": 100 }))
            .await
            .refused(409, "already_decided");
        finance
            .post(
                &server,
                &admin(&format!("bank-transfers/{transfer}/reject")),
                json!({ "reason": "Not seen in the bank" }),
            )
            .await
            .refused(409, "already_decided");

        let shown = detail(&server, &mut finance, &pid).await;
        let payment = &shown["payments"][0];
        assert_eq!(payment["method"], json!("bank_transfer"));
        assert_eq!(payment["reference"], json!("UTR 777"));
        assert_eq!(payment["amount"], json!(2_000_000));
        assert_eq!(payment["by"], json!("Test Person"));
        assert_eq!(shown["applications"][0]["instalmentPid"], json!(design));
        assert_eq!(count(&ctx, "project_payments").await, 1);
        // The deposit and the payment net to nothing in the balance.
        assert_eq!(balance(&ctx, &organization, "INR").await, 0);
        assert_eq!(audits(&ctx, "transfer_approved").await, 1);
        let decided = waiting(&server, &mut finance).await;
        assert_eq!(decided[0]["status"], json!("approved"));
        assert_eq!(decided[0]["received"], json!(2_360_000));
        let projects = ok(client.get(&server, &org(&organization, "projects")).await);
        assert_eq!(projects[0]["transfers"], json!([]));
        // The report shows the project payment once, not also as money added.
        let report = ok(client.get(&server, &org(&organization, "payments")).await);
        assert_eq!(report.as_array().unwrap().len(), 1, "{report}");
        assert_eq!(report[0]["method"], json!("bank_transfer"));
        assert_eq!(report[0]["amount"], json!(2_360_000));
        // The reference is used for good; recording it again is refused.
        assert_eq!(
            number(
                &ctx,
                "SELECT count(*) FROM bank_references WHERE reference_key = 'UTR777'"
            )
            .await,
            1
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn an_owner_may_approve_more_than_claimed_and_the_rest_is_kept() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        open_transfers(&server, &ctx, &mut owner).await;
        let (mut client, organization) = customer(&server, CLIENT).await;
        let pid = project(&server, &mut owner, &organization, "Site", "INR", 2_000_000).await;
        instalment(&server, &mut owner, &pid, "Design", 1_000_000, None).await;
        let created = ok(report(
            &server,
            &mut client,
            &organization,
            &pid,
            form(1_000_000, "AB1"),
        )
        .await);
        let transfer = created["pid"].as_str().unwrap().to_owned();

        approve(
            &server,
            &mut owner,
            &transfer,
            json!({ "received": 1_500_000, "code": "000000" }),
        )
        .await
        .refused(400, "invalid_code");
        let code = fresh_code(&ctx).await;
        ok(approve(
            &server,
            &mut owner,
            &transfer,
            json!({ "received": 1_500_000, "code": code }),
        )
        .await);
        // 1,180,000 paid Design; 320,000 stays in the balance.
        assert_eq!(balance(&ctx, &organization, "INR").await, 320_000);
        let row = &waiting(&server, &mut owner).await[0];
        assert_eq!(row["received"], json!(1_500_000));
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_reused_reference_is_flagged_and_refused() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        open_transfers(&server, &ctx, &mut owner).await;
        let (mut client, organization) = customer(&server, CLIENT).await;
        let first = project(&server, &mut owner, &organization, "Site", "INR", 1_000_000).await;
        let second = project(&server, &mut owner, &organization, "App", "INR", 1_000_000).await;
        // Staff recorded this bank money already.
        let path = admin(&format!("projects/{first}/payments"));
        ok(owner
            .post_once(
                &server,
                &path,
                Uuid::new_v4(),
                json!({
                    "amount": 100_000,
                    "date": day(&ctx, 0).await,
                    "method": "bank_transfer",
                    "reference": "UTR-42",
                    "title": "Advance",
                }),
            )
            .await);
        let created = ok(report(
            &server,
            &mut client,
            &organization,
            &second,
            form(100_000, "utr 42"),
        )
        .await);
        let transfer = created["pid"].as_str().unwrap().to_owned();
        let listed = waiting(&server, &mut owner).await;
        assert_eq!(listed[0]["duplicate"], json!(true));
        approve(
            &server,
            &mut owner,
            &transfer,
            json!({ "received": 118_000 }),
        )
        .await
        .refused(409, "reference_used");
        assert_eq!(count(&ctx, "balance_entries").await, 0);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_rejection_tells_the_client_why() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        open_transfers(&server, &ctx, &mut owner).await;
        let (mut client, organization) = customer(&server, CLIENT).await;
        verify(&ctx, CLIENT).await;
        let pid = project(&server, &mut owner, &organization, "Site", "INR", 1_000_000).await;
        let created = ok(report(
            &server,
            &mut client,
            &organization,
            &pid,
            form(100_000, "UTR 9"),
        )
        .await);
        let transfer = created["pid"].as_str().unwrap().to_owned();
        let path = admin(&format!("bank-transfers/{transfer}/reject"));
        owner
            .post(&server, &path, json!({ "reason": "x" }))
            .await
            .refused(400, "invalid_request");
        let before = sent(&ctx);
        ok(owner
            .post(&server, &path, json!({ "reason": "No such money arrived" }))
            .await);
        let mails = mail_texts(&ctx, before);
        assert_eq!(mails.len(), 1, "{mails:?}");
        assert!(mails[0].contains("No such money arrived"), "{}", mails[0]);
        assert!(mails[0].contains("not accepted"), "{}", mails[0]);
        // Again: nothing more.
        ok(owner
            .post(&server, &path, json!({ "reason": "No such money arrived" }))
            .await);
        assert_eq!(sent(&ctx), before + 1);

        let notices = ok(client
            .get(&server, &org(&organization, "notifications"))
            .await);
        let notice = line(&notices, "kind", "transferRejected");
        assert_eq!(notice["amount"], json!(118_000));
        assert_eq!(notice["reason"], json!("No such money arrived"));
        assert_eq!(notice["reference"], json!("UTR 9"));
        assert_eq!(audits(&ctx, "transfer_rejected").await, 1);
        // The project can be reported again.
        ok(report(
            &server,
            &mut client,
            &organization,
            &pid,
            form(100_000, "UTR 10"),
        )
        .await);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn money_for_the_balance_is_credited_on_approval() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        open_transfers(&server, &ctx, &mut owner).await;
        another_day_than_utc(&ctx).await;
        let (mut client, organization) = customer(&server, CLIENT).await;
        verify(&ctx, CLIENT).await;
        let path = org(&organization, "balance/transfers");
        let body = form(500_000, "NEFT 1").add_text("currency", "INR");
        let created = ok(client.form_once(&server, &path, Uuid::new_v4(), body).await);
        let transfer = created["pid"].as_str().unwrap().to_owned();
        client
            .form_once(
                &server,
                &path,
                Uuid::new_v4(),
                form(1, "NEFT 2").add_text("currency", "XXX"),
            )
            .await
            .refused(400, "invalid_currency");
        client
            .form_once(
                &server,
                &path,
                Uuid::new_v4(),
                form(1, "NEFT 2").add_text("currency", "INR"),
            )
            .await
            .refused(409, "transfer_pending");

        let wallet = ok(client.get(&server, &org(&organization, "balance")).await);
        assert_eq!(wallet["deposits"][0]["status"], json!("pending"));
        assert_eq!(wallet["deposits"][0]["amount"], json!(500_000));
        let deposits = ok(owner.get(&server, &admin("bank-transfers/deposits")).await);
        assert_eq!(deposits[0]["client"]["pid"], json!(organization));

        // Money only for the balance credits it, so it needs a code, Finance included.
        let mut finance = staff(&server, &ctx, "finance@example.org", Role::Finance).await;
        approve(
            &server,
            &mut finance,
            &transfer,
            json!({ "received": 400_000 }),
        )
        .await
        .refused(400, "invalid_code");
        let before = sent(&ctx);
        let code = fresh_code(&ctx).await;
        let body = json!({ "received": 400_000, "code": code });
        ok(approve(&server, &mut finance, &transfer, body).await);
        assert_eq!(balance(&ctx, &organization, "INR").await, 400_000);
        let mails = mail_texts(&ctx, before);
        assert_eq!(mails.len(), 1, "{mails:?}");
        assert!(mails[0].contains("₹4,000.00"), "{}", mails[0]);
        // Days are the company's.
        let today = day(&ctx, 0).await;
        assert!(mails[0].contains(&mail_day(&today)), "{}", mails[0]);
        let wallet = ok(client.get(&server, &org(&organization, "balance")).await);
        assert_eq!(wallet["deposits"], json!([]));
        assert_eq!(wallet["entries"][0]["method"], json!("bank_transfer"));
        let report = ok(client.get(&server, &org(&organization, "payments")).await);
        assert_eq!(report[0]["kind"], json!("deposit"));
        assert_eq!(report[0]["amount"], json!(400_000));
        assert_eq!(report[0]["date"], json!(today));
        assert_eq!(report[0]["method"], json!("bank_transfer"));
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_file_must_be_an_image_or_a_pdf() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        open_transfers(&server, &ctx, &mut owner).await;
        let (mut client, organization) = customer(&server, CLIENT).await;
        let pid = project(&server, &mut owner, &organization, "Site", "INR", 1_000_000).await;
        let text = form(1_000, "UTR 1")
            .add_part("file", Part::bytes(b"hello".to_vec()).file_name("a.pdf"));
        report(&server, &mut client, &organization, &pid, text)
            .await
            .refused(400, "file_type");
        assert_eq!(count(&ctx, "bank_transfers").await, 0);
    })
    .await;
}

async fn stored(ctx: &AppContext) -> usize {
    ctx.storage
        .list(std::path::Path::new("files"), true)
        .await
        .map_or(0, |entries| entries.len())
}

#[tokio::test]
#[serial]
async fn a_refused_report_keeps_no_file() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        open_transfers(&server, &ctx, &mut owner).await;
        let (mut client, organization) = customer(&server, CLIENT).await;
        let pid = project(&server, &mut owner, &organization, "Site", "INR", 1_000_000).await;
        let before = stored(&ctx).await;
        let rows = count(&ctx, "files").await;

        // More than is open: refused after the file was read, and its bytes go.
        let too_much = form(1_000_001, "UTR 9")
            .add_part("file", Part::bytes(PDF.to_vec()).file_name("proof.pdf"));
        report(&server, &mut client, &organization, &pid, too_much)
            .await
            .refused(400, "invalid_amount");
        assert_eq!(stored(&ctx).await, before);
        assert_eq!(count(&ctx, "files").await, rows);

        // One waiting already: the second report's file goes too.
        ok(report(
            &server,
            &mut client,
            &organization,
            &pid,
            form(1_000, "UTR 10"),
        )
        .await);
        let second = form(1_000, "UTR 11")
            .add_part("file", Part::bytes(PDF.to_vec()).file_name("proof.pdf"));
        report(&server, &mut client, &organization, &pid, second)
            .await
            .refused(409, "transfer_pending");
        assert_eq!(stored(&ctx).await, before);

        // An accepted report keeps its file.
        let mut finance = staff(&server, &ctx, "finance@example.org", Role::Finance).await;
        let listed = waiting(&server, &mut finance).await;
        let first = listed[0]["pid"].as_str().unwrap().to_owned();
        ok(finance
            .post(
                &server,
                &admin(&format!("bank-transfers/{first}/reject")),
                json!({ "reason": "Not in our account" }),
            )
            .await);
        let with_file = form(1_000, "UTR 12")
            .add_part("file", Part::bytes(PDF.to_vec()).file_name("proof.pdf"));
        ok(report(&server, &mut client, &organization, &pid, with_file).await);
        assert_eq!(stored(&ctx).await, before + 1);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_reversal_leaves_alone_a_later_payment_that_brought_its_own_money() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        open_transfers(&server, &ctx, &mut owner).await;
        let (mut client, organization) = customer(&server, CLIENT).await;
        let site = project(&server, &mut owner, &organization, "Site", "INR", 100_000).await;
        let app = project(&server, &mut owner, &organization, "App", "INR", 100_000).await;
        let wrong = instalment(&server, &mut owner, &site, "Wrong", 1_000, None).await;
        let older = instalment(
            &server,
            &mut owner,
            &site,
            "Older",
            1_000,
            Some(&day(&ctx, -1).await),
        )
        .await;
        let design = instalment(&server, &mut owner, &app, "Design", 5_000, None).await;

        // 1,180 too much was recorded, and auto-pay spent it on the older bill.
        let mut body = cash(&ctx, &wrong, 2_000).await;
        body["code"] = json!(fresh_code(&ctx).await);
        ok(record(&server, &mut owner, &site, body).await);
        assert_eq!(balance(&ctx, &organization, "INR").await, 0);
        // Then a bank transfer paid the other project.
        let sent = ok(report(
            &server,
            &mut client,
            &organization,
            &app,
            form(5_000, "UTR 5"),
        )
        .await);
        let transfer = sent["pid"].as_str().unwrap();
        ok(approve(&server, &mut owner, transfer, json!({ "received": 5_900 })).await);

        let books = detail(&server, &mut owner, &site).await;
        let first = line(&books["payments"], "method", "cash")["pid"]
            .as_str()
            .unwrap()
            .to_owned();
        ok(owner
            .post_once(
                &server,
                &admin(&format!("projects/{site}/payments/{first}/reversal")),
                Uuid::new_v4(),
                json!({ "reason": "Recorded twice", "code": fresh_code(&ctx).await }),
            )
            .await);

        let books = detail(&server, &mut owner, &site).await;
        assert_eq!(covered(&books, &wrong), 0);
        assert_eq!(covered(&books, &older), 0);
        let books = detail(&server, &mut owner, &app).await;
        assert_eq!(covered(&books, &design), 5_000);
        assert_eq!(balance(&ctx, &organization, "INR").await, 0);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn one_reference_recorded_and_approved_at_once_counts_once() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        open_transfers(&server, &ctx, &mut owner).await;
        let mut finance = staff(&server, &ctx, "finance@example.org", Role::Finance).await;
        let (mut client, organization) = customer(&server, CLIENT).await;
        let (_, elsewhere) = customer(&server, "other@example.org").await;
        for round in 1..=6 {
            let site = project(&server, &mut owner, &organization, "Site", "INR", 9_000).await;
            let app = project(&server, &mut owner, &elsewhere, "App", "INR", 9_000).await;
            instalment(&server, &mut owner, &site, "Design", 9_000, None).await;
            let due = instalment(&server, &mut owner, &app, "Design", 9_000, None).await;
            let reference = format!("UTR {round}");
            let sent = ok(report(
                &server,
                &mut client,
                &organization,
                &site,
                form(9_000, &reference),
            )
            .await);
            let transfer = sent["pid"].as_str().unwrap();
            let mut body = cash(&ctx, &due, 9_000).await;
            body["method"] = json!("bank_transfer");
            body["reference"] = json!(reference);
            let (approved, recorded) = tokio::join!(
                approve(
                    &server,
                    &mut finance,
                    transfer,
                    json!({ "received": 10_620 })
                ),
                record(&server, &mut owner, &app, body)
            );
            let (won, lost) = if approved.status == 200 {
                (approved, recorded)
            } else {
                (recorded, approved)
            };
            ok(won);
            lost.refused(409, "reference_used");
        }
        assert_eq!(count(&ctx, "bank_references").await, 6);
        assert_eq!(count(&ctx, "project_payments").await, 6);
    })
    .await;
}
