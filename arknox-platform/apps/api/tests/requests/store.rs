//! The store: catalog, orders paid through billing, and counted downloads (`store.md`).

use arknox_api::app::App;
use axum_test::multipart::{MultipartForm, Part};
use loco_rs::{app::AppContext, testing::prelude::*, TestServer};
use sea_orm::ConnectionTrait;
use serde_json::{json, Value};
use serial_test::serial;
use uuid::Uuid;

use crate::requests::{
    admin::support::{environment, Browser},
    billing::support::{
        admin, audits, balance, cash, credit, customer, number, ok, org, owner, record,
    },
    mailbox::{mail_texts, sent},
};

const CLIENT: &str = "client@example.org";
const ZIP: &[u8] = b"PK\x03\x04 the theme files";
const PNG: &[u8] =
    b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\0\x10\0\0\0\x10\x08\x02\0\0\0\0\0\0\0\0\0\0\0IEND\0\0\0\0";

/// A 16 by 16 PNG whose pixel data is `size` bytes, to send files larger than a form.
fn large_png(size: usize) -> Vec<u8> {
    let mut png = PNG[..33].to_vec();
    png.extend(u32::try_from(size).unwrap().to_be_bytes());
    png.extend(b"IDAT");
    png.extend(vec![0; size]);
    png.extend([0; 4]);
    png.extend(&PNG[33..]);
    png
}

fn store(rest: &str) -> String {
    admin(&format!("store/{rest}"))
}

fn upload(name: &str, bytes: &[u8]) -> MultipartForm {
    MultipartForm::new().add_part(
        "file",
        Part::bytes(bytes.to_vec()).file_name(name.to_owned()),
    )
}

fn product_body(slug: &str, price: i64) -> Value {
    json!({
        "slug": slug,
        "title": { "en": "SEO starter kit", "hi": "SEO स्टार्टर किट" },
        "summary": { "en": "Templates and checklists" },
        "description": { "en": "<p>Ready <script>alert(1)</script>to use</p>" },
        "currency": "INR",
        "price": price,
        "downloadLimit": 2,
        "downloadDays": 30,
    })
}

/// A product on sale with one file; answers its pid and the file's pid.
async fn on_sale(
    server: &TestServer,
    staff: &mut Browser,
    slug: &str,
    price: i64,
) -> (String, String) {
    let created = ok(staff
        .post(server, &store("products"), product_body(slug, price))
        .await);
    let pid = created["pid"].as_str().unwrap().to_owned();
    staff
        .post(
            server,
            &store(&format!("products/{pid}/status")),
            json!({ "status": "active" }),
        )
        .await
        .refused(409, "no_files");
    let file = ok(staff
        .form(
            server,
            false,
            &store(&format!("products/{pid}/files")),
            upload("theme.zip", ZIP),
        )
        .await);
    ok(staff
        .form(
            server,
            false,
            &store(&format!("products/{pid}/images")),
            upload("cover.png", PNG),
        )
        .await);
    ok(staff
        .post(
            server,
            &store(&format!("products/{pid}/status")),
            json!({ "status": "active" }),
        )
        .await);
    (pid, file["pid"].as_str().unwrap().to_owned())
}

async fn verify(ctx: &AppContext, email: &str) {
    ctx.db
        .execute_unprepared(&format!(
            "UPDATE users SET email_verified_at = now() WHERE email = '{email}'"
        ))
        .await
        .unwrap();
}

async fn place(
    server: &TestServer,
    client: &mut Browser,
    organization: &str,
    products: &[&str],
    pay: &str,
) -> crate::requests::admin::support::Answer {
    client
        .post_once(
            server,
            &org(organization, "store/orders"),
            Uuid::new_v4(),
            json!({ "products": products, "pay": pay }),
        )
        .await
}

#[tokio::test]
#[serial]
async fn the_catalog_shows_only_products_on_sale_in_the_language_asked() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        ok(owner
            .post(
                &server,
                &store("products"),
                product_body("draft-kit", 50_000),
            )
            .await);
        let (pid, _) = on_sale(&server, &mut owner, "seo-kit", 100_000).await;
        let anyone = Browser::default();
        let mut anyone = anyone;
        let listed = ok(anyone.get(&server, "/api/v1/store/products?lang=hi").await);
        assert_eq!(listed.as_array().unwrap().len(), 1, "{listed}");
        assert_eq!(listed[0]["title"], "SEO स्टार्टर किट");
        assert_eq!(listed[0]["summary"], "Templates and checklists");
        assert_eq!(listed[0]["gross"], 118_000);
        assert!(listed[0].get("description").is_none());
        let one = ok(anyone.get(&server, "/api/v1/store/products/seo-kit").await);
        let description = one["description"].as_str().unwrap();
        assert!(!description.contains("script"), "{description}");
        anyone
            .get(&server, "/api/v1/store/products/draft-kit")
            .await
            .refused(404, "not_found");
        anyone
            .get(&server, "/api/v1/store/products?lang=fr")
            .await
            .refused(400, "invalid_request");

        let image = one["images"][0].as_str().unwrap().to_owned();
        let (status, headers, bytes) = anyone.download(&server, &image).await;
        assert_eq!(status, 200);
        assert_eq!(headers["content-type"], "image/png");
        assert_eq!(bytes, PNG);
        // Off sale: its picture is gone from the public too.
        ok(owner
            .post(
                &server,
                &store(&format!("products/{pid}/status")),
                json!({ "status": "inactive" }),
            )
            .await);
        assert_eq!(anyone.download(&server, &image).await.0, 404);
        assert_eq!(
            ok(anyone.get(&server, "/api/v1/store/products").await),
            json!([])
        );
        // Staff still see it, at their own address.
        let detail = ok(owner.get(&server, &store(&format!("products/{pid}"))).await);
        let staff_image = detail["images"][0]["url"].as_str().unwrap().to_owned();
        assert!(staff_image.starts_with("/api/v1/admin/store/images/"));
        assert_eq!(owner.download(&server, &staff_image).await.0, 200);
        assert_eq!(anyone.download(&server, &staff_image).await.0, 404);

        // Slugs are unique and plain.
        owner
            .post(&server, &store("products"), product_body("seo-kit", 1))
            .await
            .refused(409, "slug_taken");
        owner
            .post(&server, &store("products"), product_body("SEO Kit", 1))
            .await
            .refused(400, "invalid_slug");
        // A client cannot change the catalog.
        let (mut client, _) = customer(&server, CLIENT).await;
        client
            .post(&server, &store("products"), product_body("mine", 1))
            .await
            .refused(404, "not_found");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn an_order_paid_from_the_balance_is_mailed_and_its_files_download_a_limited_number_of_times()
{
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (product, file) = on_sale(&server, &mut owner, "seo-kit", 100_000).await;
        let (mut client, organization) = customer(&server, CLIENT).await;
        verify(&ctx, CLIENT).await;

        place(&server, &mut client, &organization, &[&product], "balance")
            .await
            .refused(409, "insufficient_balance");
        assert_eq!(number(&ctx, "SELECT count(*) FROM store_orders").await, 0);

        credit(&server, &ctx, &mut owner, &organization, 500_000).await;
        let before = sent(&ctx);
        let placed = ok(place(&server, &mut client, &organization, &[&product], "balance").await);
        let order = placed["pid"].as_str().unwrap().to_owned();
        assert_eq!(balance(&ctx, &organization, "INR").await, 500_000 - 118_000);
        let mails = mail_texts(&ctx, before);
        let mail = mails
            .iter()
            .find(|mail| mail.contains("Thank you for your order SO-"))
            .unwrap_or_else(|| panic!("{mails:?}"));
        assert!(mail.contains("It is paid"), "{mail}");
        assert!(
            mail.contains(&format!("/o/{organization}/store/orders/{order}")),
            "{mail}"
        );

        let shown = ok(client
            .get(
                &server,
                &org(&organization, &format!("store/orders/{order}")),
            )
            .await);
        assert_eq!(shown["state"], "paid");
        assert_eq!(shown["total"], 118_000);
        assert_eq!(shown["receipts"].as_array().unwrap().len(), 1);
        assert!(shown.get("client").is_none());
        let item = shown["items"][0]["pid"].as_str().unwrap().to_owned();

        // Owned already: not sold twice.
        place(&server, &mut client, &organization, &[&product], "later")
            .await
            .refused(409, "already_owned");

        let link_path = org(
            &organization,
            &format!("store/orders/{order}/items/{item}/files/{file}/link"),
        );
        for _ in 0..2 {
            let link = ok(client.post(&server, &link_path, json!({})).await);
            let url = link["url"].as_str().unwrap().to_owned();
            let anyone = Browser::default();
            let (status, headers, bytes) = anyone.download(&server, &url).await;
            assert_eq!(status, 200);
            assert_eq!(bytes, ZIP);
            assert!(headers["content-disposition"]
                .to_str()
                .unwrap()
                .contains("theme.zip"));
            // A link works once.
            assert_eq!(anyone.download(&server, &url).await.0, 404);
        }
        client
            .post(&server, &link_path, json!({}))
            .await
            .refused(409, "download_limit");
        let shown = ok(client
            .get(
                &server,
                &org(&organization, &format!("store/orders/{order}")),
            )
            .await);
        assert_eq!(shown["items"][0]["files"][0]["downloads"], 2);

        // Staff can still download it, logged and not counted.
        let staff_path = store(&format!(
            "orders/{order}/items/{item}/files/{file}/download"
        ));
        assert_eq!(owner.download(&server, &staff_path).await.0, 200);
        assert_eq!(audits(&ctx, "store_file_downloaded").await, 1);
        let detail = ok(owner.get(&server, &store(&format!("orders/{order}"))).await);
        assert_eq!(detail["downloadLog"].as_array().unwrap().len(), 3);
        assert_eq!(detail["client"]["pid"], organization.as_str());

        // Refunded is a record only, and stops downloads.
        ok(owner
            .post(
                &server,
                &store(&format!("orders/{order}/status")),
                json!({ "status": "refunded", "note": "Asked within 7 days" }),
            )
            .await);
        assert_eq!(balance(&ctx, &organization, "INR").await, 500_000 - 118_000);
        assert_eq!(owner.download(&server, &staff_path).await.0, 409);
        assert_eq!(
            number(
                &ctx,
                "SELECT count(*) FROM audit_logs WHERE action = 'store_order_status_changed'"
            )
            .await,
            1
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn order_lines_show_the_product_title_in_the_client_language() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (product, _) = on_sale(&server, &mut owner, "seo-kit", 100_000).await;
        let (mut client, organization) = customer(&server, CLIENT).await;
        verify(&ctx, CLIENT).await;
        ctx.db
            .execute_unprepared(&format!(
                "UPDATE users SET language = 'hi' WHERE email = '{CLIENT}'"
            ))
            .await
            .unwrap();
        let before = sent(&ctx);
        let placed = ok(place(&server, &mut client, &organization, &[&product], "later").await);
        let order = placed["pid"].as_str().unwrap().to_owned();
        let mails = mail_texts(&ctx, before);
        let mail = mails
            .iter()
            .find(|mail| mail.contains("SO-"))
            .unwrap_or_else(|| panic!("{mails:?}"));
        assert!(mail.contains("SEO स्टार्टर किट"), "{mail}");

        // Renamed later: the order keeps the titles it was placed with.
        let mut renamed = product_body("seo-kit", 100_000);
        renamed["title"] = json!({ "en": "SEO kit 2", "hi": "नया नाम" });
        ok(owner
            .put(&server, &store(&format!("products/{product}")), renamed)
            .await);

        let path = org(&organization, &format!("store/orders/{order}"));
        let title = |shown: &Value| shown["items"][0]["title"].clone();
        let hindi = ok(client.get(&server, &format!("{path}?lang=hi")).await);
        assert_eq!(title(&hindi), "SEO स्टार्टर किट");
        let listed = ok(client
            .get(&server, &org(&organization, "store/orders?lang=hi"))
            .await);
        assert_eq!(title(&listed[0]), "SEO स्टार्टर किट");
        // No Arabic title: English.
        let arabic = ok(client.get(&server, &format!("{path}?lang=ar")).await);
        assert_eq!(title(&arabic), "SEO starter kit");
        let plain = ok(client.get(&server, &path).await);
        assert_eq!(title(&plain), "SEO starter kit");
        client
            .get(&server, &format!("{path}?lang=fr"))
            .await
            .refused(400, "invalid_request");
        // Staff read the order as it was recorded, in English.
        let staff_view = ok(owner.get(&server, &store(&format!("orders/{order}"))).await);
        assert_eq!(title(&staff_view), "SEO starter kit");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn an_unpaid_order_waits_on_its_bill_and_can_be_paid_or_cancelled() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (first, file) = on_sale(&server, &mut owner, "seo-kit", 100_000).await;
        let (second, _) = on_sale(&server, &mut owner, "ads-kit", 50_000).await;
        let (mut client, organization) = customer(&server, CLIENT).await;
        let (mut other, elsewhere) = customer(&server, "other@example.org").await;

        let placed = ok(place(
            &server,
            &mut client,
            &organization,
            &[&first, &second],
            "later",
        )
        .await);
        let order = placed["pid"].as_str().unwrap().to_owned();
        let shown = ok(client
            .get(
                &server,
                &org(&organization, &format!("store/orders/{order}")),
            )
            .await);
        assert_eq!(shown["state"], "awaiting_payment");
        assert_eq!(shown["subtotal"], 150_000);
        assert_eq!(shown["items"].as_array().unwrap().len(), 2);
        let item = shown["items"][0]["pid"].as_str().unwrap().to_owned();
        // The bill is an instalment of its own project, open in the panel's projects.
        let projects = ok(client.get(&server, &org(&organization, "projects")).await);
        assert!(projects
            .to_string()
            .contains(shown["projectPid"].as_str().unwrap()));

        place(&server, &mut client, &organization, &[&first], "later")
            .await
            .refused(409, "order_open");
        client
            .post(
                &server,
                &org(
                    &organization,
                    &format!("store/orders/{order}/items/{item}/files/{file}/link"),
                ),
                json!({}),
            )
            .await
            .refused(409, "not_paid");
        // Another organization sees nothing of it.
        other
            .get(&server, &org(&elsewhere, &format!("store/orders/{order}")))
            .await
            .refused(404, "not_found");
        other
            .get(
                &server,
                &org(&organization, &format!("store/orders/{order}")),
            )
            .await
            .refused(404, "not_found");

        // Staff record a payment on the bill: the order is paid.
        let project = shown["projectPid"].as_str().unwrap().to_owned();
        let instalment = shown["instalmentPid"].as_str().unwrap().to_owned();
        ok(record(
            &server,
            &mut owner,
            &project,
            cash(&ctx, &instalment, 150_000).await,
        )
        .await);
        let shown = ok(client
            .get(
                &server,
                &org(&organization, &format!("store/orders/{order}")),
            )
            .await);
        assert_eq!(shown["state"], "paid");
        assert!(shown["downloadsUntil"].is_string());
        owner
            .post(
                &server,
                &store(&format!("orders/{order}/status")),
                json!({ "status": "cancelled", "note": "Changed their mind" }),
            )
            .await
            .refused(409, "already_paid");

        // A second, unpaid order is cancelled: nothing is owed on its project afterwards.
        let placed = ok(place(&server, &mut other, &elsewhere, &[&second], "later").await);
        let unpaid = placed["pid"].as_str().unwrap().to_owned();
        ok(owner
            .post(
                &server,
                &store(&format!("orders/{unpaid}/status")),
                json!({ "status": "cancelled", "note": "Asked to cancel" }),
            )
            .await);
        let shown = ok(owner
            .get(&server, &store(&format!("orders/{unpaid}")))
            .await);
        assert_eq!(shown["state"], "cancelled");
        // Its bill is gone and the client's panel no longer lists its project.
        let projects = ok(other.get(&server, &org(&elsewhere, "projects")).await);
        assert!(!projects
            .to_string()
            .contains(shown["projectPid"].as_str().unwrap()));
        assert_eq!(
            number(
                &ctx,
                &format!(
                "SELECT count(*) FROM instalments i JOIN store_orders o ON o.instalment_id = i.id \
                 WHERE o.pid = '{unpaid}' AND i.removed_at IS NULL"
            )
            )
            .await,
            0
        );
        other
            .post(
                &server,
                &org(&elsewhere, &format!("store/orders/{unpaid}/pay")),
                json!({}),
            )
            .await
            .refused(409, "order_closed");
        owner
            .post(
                &server,
                &store(&format!("orders/{unpaid}/status")),
                json!({ "status": "open", "note": "Reopen" }),
            )
            .await
            .refused(409, "order_closed");

        // Placing needs products on sale, each once.
        place(&server, &mut client, &organization, &[], "later")
            .await
            .refused(400, "invalid_request");
        place(
            &server,
            &mut client,
            &organization,
            &[&second, &second],
            "later",
        )
        .await
        .refused(400, "invalid_request");
        place(
            &server,
            &mut client,
            &organization,
            &[&Uuid::new_v4().to_string()],
            "later",
        )
        .await
        .refused(404, "not_found");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn product_files_are_private_and_checked() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (product, _) = on_sale(&server, &mut owner, "seo-kit", 100_000).await;
        owner
            .form(
                &server,
                false,
                &store(&format!("products/{product}/files")),
                upload("run.exe", b"MZ\x90\0"),
            )
            .await
            .refused(400, "file_type");
        owner
            .form(
                &server,
                false,
                &store(&format!("products/{product}/images")),
                upload("theme.zip", ZIP),
            )
            .await
            .refused(400, "file_type");
        let detail = ok(owner
            .get(&server, &store(&format!("products/{product}")))
            .await);
        let file = detail["files"][0]["pid"].as_str().unwrap().to_owned();
        // The last file of a product on sale stays.
        owner
            .delete(&server, &store(&format!("products/{product}/files/{file}")))
            .await
            .refused(409, "no_files");
        // Nothing serves a product file but a download link.
        let anyone = Browser::default();
        let stored: String = ctx
            .db
            .query_one_raw(sea_orm::Statement::from_string(
                ctx.db.get_database_backend(),
                "SELECT pid::text FROM files WHERE kind = 'product_file'",
            ))
            .await
            .unwrap()
            .unwrap()
            .try_get_by_index(0)
            .unwrap();
        assert_eq!(
            anyone
                .download(&server, &format!("/api/v1/store/images/{stored}"))
                .await
                .0,
            404
        );
        assert_eq!(
            anyone
                .download(
                    &server,
                    &format!("/api/v1/store/downloads/{}", "0".repeat(64))
                )
                .await
                .0,
            404
        );
        assert_eq!(audits(&ctx, "store_product_created").await, 1);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn pictures_and_files_larger_than_a_form_are_taken() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (product, _) = on_sale(&server, &mut owner, "big-kit", 100_000).await;
        // Both were refused as not found above 64 KB, the gate's limit for a form.
        let mut zip = ZIP.to_vec();
        zip.resize(2 * 1024 * 1024, b'.');
        ok(owner
            .form(
                &server,
                false,
                &store(&format!("products/{product}/files")),
                upload("big.zip", &zip),
            )
            .await);
        ok(owner
            .form(
                &server,
                false,
                &store(&format!("products/{product}/images")),
                upload("big.png", &large_png(300 * 1024)),
            )
            .await);
        let detail = ok(owner
            .get(&server, &store(&format!("products/{product}")))
            .await);
        assert_eq!(detail["files"].as_array().unwrap().len(), 2);
        assert_eq!(detail["images"].as_array().unwrap().len(), 2);
        // Above the purpose's own size the answer says so.
        let mut huge = ZIP.to_vec();
        huge.resize(30 * 1024 * 1024, b'.');
        owner
            .form(
                &server,
                false,
                &store(&format!("products/{product}/files")),
                upload("huge.zip", &huge),
            )
            .await
            .refused(413, "file_too_large");
    })
    .await;
}
