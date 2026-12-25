use arknox_api::app::App;
use axum_test::multipart::MultipartForm;
use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;

use super::{png, with_file, PDF};
use crate::requests::{
    admin::support::environment,
    billing::support::{admin, audits, count, customer, fresh_code, number, ok, org, owner},
};

fn details() -> serde_json::Value {
    json!({
        "legalName": "Sample Company",
        "tradeName": "Sample Trade",
        "businessType": "proprietorship",
        "website": "https://arknox.example.org",
        "email": "Hello@Arknox.example.org",
        "phone": "+91 90000 00000",
        "address": "Agartala\nTripura",
        "city": "Agartala",
        "state": "16",
        "postalCode": "799001",
        "country": "IN",
    })
}

#[tokio::test]
#[serial]
async fn company_details_need_a_fresh_code() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let empty = ok(owner.get(&server, &admin("settings/company")).await);
        assert_eq!(empty["details"]["legalName"], json!(""));
        assert_eq!(empty["registrations"], json!([]));
        assert_eq!(empty["bank"]["show"], json!(true));

        owner
            .put(
                &server,
                &admin("settings/company"),
                json!({ "details": details(), "code": "000000" }),
            )
            .await
            .refused(400, "invalid_code");
        let unchanged = ok(owner.get(&server, &admin("settings/company")).await);
        assert_eq!(unchanged["details"]["legalName"], json!(""));

        let before = audits(&ctx, "settings_updated").await;
        ok(owner
            .put(
                &server,
                &admin("settings/company"),
                json!({ "details": details(), "code": fresh_code(&ctx).await }),
            )
            .await);
        assert_eq!(audits(&ctx, "settings_updated").await, before + 1);
        let saved = ok(owner.get(&server, &admin("settings/company")).await);
        assert_eq!(saved["details"]["legalName"], json!("Sample Company"));
        assert_eq!(saved["details"]["email"], json!("hello@arknox.example.org"));

        let mut wrong = details();
        wrong["website"] = json!("javascript:alert(1)");
        owner
            .put(
                &server,
                &admin("settings/company"),
                json!({ "details": wrong, "code": fresh_code(&ctx).await }),
            )
            .await
            .refused(400, "invalid_request");

        ok(owner
            .put(
                &server,
                &admin("settings/company/terms"),
                json!({ "terms": "<p>Pay in <strong>15</strong> days<script>x()</script></p>" }),
            )
            .await);
        let terms = ok(owner.get(&server, &admin("settings/company")).await);
        assert_eq!(
            terms["defaultTerms"],
            json!("<p>Pay in <strong>15</strong> days</p>")
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn logo_signature_and_certificates_are_private_checked_files() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let image = png(400, 120);
        ok(owner
            .form(
                &server,
                true,
                &admin("settings/company/logo"),
                with_file(MultipartForm::new(), "../../logo.png", image.clone()),
            )
            .await);
        let company = ok(owner.get(&server, &admin("settings/company")).await);
        assert_eq!(company["logo"]["name"], json!("logo.png"));
        let url = company["logo"]["url"].as_str().unwrap().to_owned();
        let (status, headers, bytes) = owner.download(&server, &url).await;
        assert_eq!(status, 200);
        assert_eq!(bytes, image);
        assert_eq!(headers["content-type"], "image/png");
        assert_eq!(headers["x-content-type-options"], "nosniff");
        assert!(headers["content-disposition"]
            .to_str()
            .unwrap()
            .starts_with("attachment;"));

        // Refused by content, whatever the name says.
        for (name, bytes) in [
            ("logo.png", PDF.to_vec()),
            (
                "logo.png",
                b"<svg xmlns='http://www.w3.org/2000/svg'/>".to_vec(),
            ),
            ("logo.png", b"MZ\x90\0".to_vec()),
        ] {
            owner
                .form(
                    &server,
                    true,
                    &admin("settings/company/logo"),
                    with_file(MultipartForm::new(), name, bytes),
                )
                .await
                .refused(400, "file_type");
        }
        owner
            .form(
                &server,
                true,
                &admin("settings/company/logo"),
                with_file(MultipartForm::new(), "big.png", png(4001, 10)),
            )
            .await
            .refused(413, "file_too_large");
        // Above the route's limit, a body is refused before it is read in full, and
        // without a session it is not read at all. Windows resets the connection while the
        // client is still sending, so the answer cannot be read there.
        #[cfg(not(windows))]
        {
            let over = vec![0_u8; 12 * 1024 * 1024];
            owner
                .form(
                    &server,
                    true,
                    &admin("settings/company/logo"),
                    with_file(MultipartForm::new(), "over.png", over.clone()),
                )
                .await
                .refused(413, "file_too_large");
            crate::requests::admin::support::Browser::default()
                .form(
                    &server,
                    true,
                    &admin("settings/company/logo"),
                    with_file(MultipartForm::new(), "over.png", over),
                )
                .await
                .refused(404, "not_found");
        }
        let mut huge = png(10, 10);
        huge.resize(10 * 1024 * 1024 + 1, 0);
        owner
            .form(
                &server,
                true,
                &admin("settings/company/logo"),
                with_file(MultipartForm::new(), "huge.png", huge),
            )
            .await
            .refused(413, "file_too_large");

        let files = count(&ctx, "files").await;
        ok(owner
            .form(
                &server,
                true,
                &admin("settings/company/logo"),
                with_file(MultipartForm::new(), "new.png", png(10, 10)),
            )
            .await);
        assert_eq!(count(&ctx, "files").await, files, "the old logo is removed");
        let (status, _, _) = owner.download(&server, &url).await;
        assert_eq!(status, 200);

        let signature = |code: String| {
            with_file(
                MultipartForm::new()
                    .add_text("name", "Sample Owner")
                    .add_text("role", "Proprietor")
                    .add_text("show", "true")
                    .add_text("code", code),
                "sign.png",
                png(300, 100),
            )
        };
        owner
            .form(
                &server,
                true,
                &admin("settings/company/signature"),
                signature("000000".to_owned()),
            )
            .await
            .refused(400, "invalid_code");
        ok(owner
            .form(
                &server,
                true,
                &admin("settings/company/signature"),
                signature(fresh_code(&ctx).await),
            )
            .await);
        let company = ok(owner.get(&server, &admin("settings/company")).await);
        assert_eq!(company["signature"]["name"], json!("Sample Owner"));
        assert_eq!(company["signature"]["show"], json!(true));
        assert_eq!(company["signature"]["image"]["name"], json!("sign.png"));

        let certificate = |name: &str| {
            with_file(
                MultipartForm::new()
                    .add_text("name", name.to_owned())
                    .add_text("number", "ISO-0000001")
                    .add_text("from", "2024-09-13")
                    .add_text("until", "2027-09-12")
                    .add_text("show", "true"),
                "iso.pdf",
                PDF.to_vec(),
            )
        };
        let created = ok(owner
            .form(
                &server,
                false,
                &admin("settings/certificates"),
                certificate("ISO 9001"),
            )
            .await);
        let pid = created["pid"].as_str().unwrap().to_owned();
        let list = ok(owner.get(&server, &admin("settings/certificates")).await);
        assert_eq!(list[0]["name"], json!("ISO 9001"));
        assert_eq!(list[0]["until"], json!("2027-09-12"));
        let file_url = list[0]["file"]["url"].as_str().unwrap().to_owned();
        let (status, headers, bytes) = owner.download(&server, &file_url).await;
        assert_eq!((status, bytes.as_slice()), (200, PDF));
        assert_eq!(headers["content-type"], "application/pdf");

        let changed = MultipartForm::new()
            .add_text("name", "ISO 9001:2015")
            .add_text("number", "ISO-0000001")
            .add_text("from", "2024-09-13")
            .add_text("until", "2024-01-01")
            .add_text("show", "false");
        owner
            .form(
                &server,
                true,
                &admin(&format!("settings/certificates/{pid}")),
                changed,
            )
            .await
            .refused(400, "invalid_request");
        let changed = MultipartForm::new()
            .add_text("name", "ISO 9001:2015")
            .add_text("show", "false");
        ok(owner
            .form(
                &server,
                true,
                &admin(&format!("settings/certificates/{pid}")),
                changed,
            )
            .await);
        let list = ok(owner.get(&server, &admin("settings/certificates")).await);
        assert_eq!(list[0]["name"], json!("ISO 9001:2015"));
        assert_eq!(list[0]["show"], json!(false));
        assert_eq!(list[0]["file"]["name"], json!("iso.pdf"), "the file stays");

        let files = count(&ctx, "files").await;
        ok(owner
            .delete(&server, &admin(&format!("settings/certificates/{pid}")))
            .await);
        assert_eq!(count(&ctx, "files").await, files - 1);
        let (status, _, _) = owner.download(&server, &file_url).await;
        assert_eq!(status, 404);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn the_bank_account_needs_a_code_and_shows_only_its_ending() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let bank = json!({
            "on": false,
            "holder": "Sample Company",
            "bankName": "State Bank of India",
            "accountNumber": "3921 0000 4821",
            "ifsc": "sbin0001234",
            "upiId": "arknox@sbi",
            "swift": "",
            "instructions": "Write the quotation number.",
        });
        let mut wrong = bank.clone();
        wrong["code"] = json!("000000");
        owner
            .put(&server, &admin("settings/bank-transfer"), wrong)
            .await
            .refused(400, "invalid_code");
        let mut bad_ifsc = bank.clone();
        bad_ifsc["ifsc"] = json!("SBIN1001234");
        bad_ifsc["code"] = json!(fresh_code(&ctx).await);
        owner
            .put(&server, &admin("settings/bank-transfer"), bad_ifsc)
            .await
            .refused(400, "invalid_request");

        let mut good = bank.clone();
        good["code"] = json!(fresh_code(&ctx).await);
        ok(owner
            .put(&server, &admin("settings/bank-transfer"), good)
            .await);
        let saved = ok(owner.get(&server, &admin("settings/bank-transfer")).await);
        assert_eq!(saved["accountNumber"], json!("392100004821"));
        assert_eq!(saved["ifsc"], json!("SBIN0001234"));

        let company = owner.get(&server, &admin("settings/company")).await;
        assert!(!company.body.to_string().contains("392100004821"));
        let company = company.ok();
        assert_eq!(company["bank"]["accountEnding"], json!("4821"));
        assert_eq!(company["bank"]["code"], json!("SBIN0001234"));

        owner
            .patch(
                &server,
                &admin("settings/bank-transfer"),
                json!({ "show": false, "code": "000000" }),
            )
            .await
            .refused(400, "invalid_code");
        ok(owner
            .patch(
                &server,
                &admin("settings/bank-transfer"),
                json!({ "show": false, "code": fresh_code(&ctx).await }),
            )
            .await);
        let company = ok(owner.get(&server, &admin("settings/company")).await);
        assert_eq!(company["bank"]["show"], json!(false));
        // Bank numbers never reach the audit log.
        assert_eq!(
            crate::requests::billing::support::number(
                &ctx,
                "SELECT count(*) FROM audit_logs WHERE coalesce(target, '') LIKE '%4821%'"
            )
            .await,
            0
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn clients_see_the_bank_account_only_once_it_is_shown_to_them() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (mut client, organization) = customer(&server, "client@example.org").await;
        let path = org(&organization, "bank-account");
        let switch = |show: bool, code: String| json!({ "show": show, "code": code });

        // Nothing is filled in and nothing is shown yet.
        assert_eq!(
            ok(client.get(&server, &path).await),
            json!({ "on": false, "transfers": false })
        );
        let company = ok(owner.get(&server, &admin("settings/company")).await);
        assert_eq!(company["bank"]["clients"], json!(false));

        // The switch needs a fresh code, like the bank account itself.
        owner
            .patch(
                &server,
                &admin("settings/bank-transfer/clients"),
                switch(true, "000000".to_owned()),
            )
            .await
            .refused(400, "invalid_code");
        ok(owner
            .patch(
                &server,
                &admin("settings/bank-transfer/clients"),
                switch(true, fresh_code(&ctx).await),
            )
            .await);
        // Shown, but no account number yet: still nothing.
        assert_eq!(
            ok(client.get(&server, &path).await),
            json!({ "on": false, "transfers": false })
        );

        let bank = json!({
            "on": false,
            "holder": "Sample Company",
            "bankName": "State Bank of India",
            "accountNumber": "392100004821",
            "ifsc": "SBIN0001234",
            "upiId": "arknox@sbi",
            "swift": "",
            "instructions": "Write the project name.",
            "code": fresh_code(&ctx).await,
        });
        ok(owner
            .put(&server, &admin("settings/bank-transfer"), bank)
            .await);
        let shown = ok(client.get(&server, &path).await);
        assert_eq!(
            shown,
            json!({
                "on": true,
                "transfers": false,
                "holder": "Sample Company",
                "bankName": "State Bank of India",
                "accountNumber": "392100004821",
                "ifsc": "SBIN0001234",
                "upiId": "arknox@sbi",
                "swift": "",
                "instructions": "Write the project name.",
            })
        );
        let company = ok(owner.get(&server, &admin("settings/company")).await);
        assert_eq!(company["bank"]["clients"], json!(true));
        // Saving the account kept the switch as it was.
        assert_eq!(
            number(
                &ctx,
                "SELECT count(*) FROM bank_account WHERE show_to_clients"
            )
            .await,
            1
        );

        ok(owner
            .patch(
                &server,
                &admin("settings/bank-transfer/clients"),
                switch(false, fresh_code(&ctx).await),
            )
            .await);
        let hidden = client.get(&server, &path).await;
        assert!(!hidden.body.to_string().contains("4821"));
        assert_eq!(hidden.ok(), json!({ "on": false, "transfers": false }));
        // Both changes are audited, and no number is.
        assert_eq!(
            number(
                &ctx,
                "SELECT count(*) FROM audit_logs WHERE target LIKE '%_to_clients' \
                 OR target LIKE '%_from_clients'"
            )
            .await,
            2
        );
        assert_eq!(
            number(
                &ctx,
                "SELECT count(*) FROM audit_logs WHERE coalesce(target, '') LIKE '%4821%'"
            )
            .await,
            0
        );
    })
    .await;
}
