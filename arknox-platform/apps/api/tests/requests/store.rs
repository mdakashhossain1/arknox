//! The store: catalog, orders paid through billing, and counted downloads (`store.md`).

use arknox_api::{
    account_deletion,
    app::App,
    jobs,
    models::{files, users},
    store::orders,
};
use axum_test::multipart::{MultipartForm, Part};
use loco_rs::{app::AppContext, testing::prelude::*, TestServer};
use migration::{Migrator, MigratorTrait};
use sea_orm::{
    ColumnTrait, ConnectionTrait, EntityTrait, QueryFilter, Statement, TransactionTrait,
};
use serde_json::{json, Value};
use serial_test::serial;
use uuid::Uuid;

use crate::requests::{
    admin::support::{environment, Browser},
    billing::support::{
        admin, another_day_than_utc, audits, balance, cash, change_balance, credit, customer, day,
        detail, fresh_code, instalment, line, mail_day, number, ok, open_transfers, org, owner,
        project, record, set_auto_pay,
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
        assert_eq!(listed[0]["taxRateBp"], 1_800);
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
        // Kept by browsers and caches, as the website's other pictures are.
        assert!(headers["cache-control"]
            .to_str()
            .unwrap()
            .starts_with("public, max-age="));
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
        another_day_than_utc(&ctx).await;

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
        let today = mail_day(&day(&ctx, 0).await);
        assert!(mail.contains(&today), "{mail}");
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
            let (status, headers, bytes) = client.download(&server, &url).await;
            assert_eq!(status, 200);
            assert_eq!(bytes, ZIP);
            assert!(headers["content-disposition"]
                .to_str()
                .unwrap()
                .contains("theme.zip"));
            // A link works once.
            assert_eq!(client.download(&server, &url).await.0, 404);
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
        verify(&ctx, "other@example.org").await;
        let before_cancel = sent(&ctx);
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
        let cancelled = mail_texts(&ctx, before_cancel);
        assert_eq!(cancelled.len(), 1);
        assert!(cancelled[0].contains("was cancelled"));
        assert!(cancelled[0].contains("stays in your Arknox balance"));
        assert!(!cancelled[0].to_lowercase().contains("will refund"));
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
        let (client, _) = customer(&server, CLIENT).await;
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
            client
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

async fn sql(ctx: &AppContext, statement: &str) {
    ctx.db
        .execute_unprepared(statement)
        .await
        .unwrap_or_else(|error| panic!("{statement}: {error}"));
}

async fn text(ctx: &AppContext, query: &str) -> Option<String> {
    ctx.db
        .query_one_raw(Statement::from_string(ctx.db.get_database_backend(), query))
        .await
        .unwrap_or_else(|error| panic!("{query}: {error}"))
        .unwrap_or_else(|| panic!("no row: {query}"))
        .try_get_by_index(0)
        .unwrap()
}

/// Places an order and answers it as staff see it.
async fn ordered(
    server: &TestServer,
    staff: &mut Browser,
    client: &mut Browser,
    organization: &str,
    products: &[&str],
    pay: &str,
) -> Value {
    let placed = ok(place(server, client, organization, products, pay).await);
    seen(server, staff, placed["pid"].as_str().unwrap()).await
}

/// The order as staff see it now.
async fn seen(server: &TestServer, staff: &mut Browser, order: &str) -> Value {
    ok(staff.get(server, &store(&format!("orders/{order}"))).await)
}

async fn change(
    server: &TestServer,
    staff: &mut Browser,
    order: &Value,
    status: &str,
) -> crate::requests::admin::support::Answer {
    let pid = order["pid"].as_str().unwrap();
    staff
        .post(
            server,
            &store(&format!("orders/{pid}/status")),
            json!({ "status": status, "note": "Asked by the client" }),
        )
        .await
}

/// Reverses the oldest payment of the order's project that still stands.
async fn reverse(server: &TestServer, ctx: &AppContext, staff: &mut Browser, order: &Value) {
    let project = order["projectPid"].as_str().unwrap();
    let books = detail(server, staff, project).await;
    let payment = books["payments"]
        .as_array()
        .unwrap()
        .iter()
        .find(|payment| payment.get("reverses").is_none() && payment.get("reversedBy").is_none())
        .unwrap()["pid"]
        .as_str()
        .unwrap();
    ok(staff
        .post_once(
            server,
            &admin(&format!("projects/{project}/payments/{payment}/reversal")),
            Uuid::new_v4(),
            json!({ "reason": "Money returned", "code": fresh_code(ctx).await }),
        )
        .await);
}

#[tokio::test]
#[serial]
async fn the_bill_of_an_order_is_changed_only_through_the_order() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (product, _) = on_sale(&server, &mut owner, "seo-kit", 100_000).await;
        let (mut client, organization) = customer(&server, CLIENT).await;
        set_auto_pay(&server, &mut client, &organization, false).await;
        let order = ordered(
            &server,
            &mut owner,
            &mut client,
            &organization,
            &[&product],
            "later",
        )
        .await;
        let pid = order["pid"].as_str().unwrap();
        let bill = order["instalmentPid"].as_str().unwrap();
        let project = admin(&format!(
            "projects/{}",
            order["projectPid"].as_str().unwrap()
        ));
        let terms = json!({ "title": "Part", "amount": 40_000, "due": null });
        for (path, body) in [
            (
                "amount-changes".to_owned(),
                json!({ "delta": 1_000, "reason": "More" }),
            ),
            ("instalments".to_owned(), terms.clone()),
            (format!("instalments/{bill}/split"), terms.clone()),
        ] {
            owner
                .post_once(&server, &format!("{project}/{path}"), Uuid::new_v4(), body)
                .await
                .refused(409, "store_order_bill");
        }
        let one = format!("{project}/instalments/{bill}");
        owner
            .put(&server, &one, terms)
            .await
            .refused(409, "store_order_bill");
        owner
            .delete(&server, &one)
            .await
            .refused(409, "store_order_bill");

        // An order whose bill was cut before that was refused: the small part does not open
        // its downloads.
        sql(&ctx, "UPDATE instalments SET amount = 40000").await;
        sql(
            &ctx,
            "INSERT INTO instalments (project_id, title, amount, due_on) \
             SELECT project_id, 'Rest', 60000, due_on FROM instalments",
        )
        .await;
        ok(record(
            &server,
            &mut owner,
            order["projectPid"].as_str().unwrap(),
            cash(&ctx, bill, 40_000).await,
        )
        .await);
        let shown = seen(&server, &mut owner, pid).await;
        assert_eq!(shown["state"], "awaiting_payment");
        change(&server, &mut owner, &order, "cancelled")
            .await
            .refused(409, "already_paid");

        // The part returned, and the first instalment taken off already: the order cannot be
        // paid from the balance, and cancelling leaves nothing for auto-pay to take.
        reverse(&server, &ctx, &mut owner, &order).await;
        sql(
            &ctx,
            "UPDATE instalments SET removed_at = now() WHERE title <> 'Rest'",
        )
        .await;
        credit(&server, &ctx, &mut owner, &organization, 500_000).await;
        client
            .post(
                &server,
                &org(&organization, &format!("store/orders/{pid}/pay")),
                json!({}),
            )
            .await
            .refused(409, "order_closed");
        ok(change(&server, &mut owner, &order, "cancelled").await);
        set_auto_pay(&server, &mut client, &organization, true).await;
        assert_eq!(balance(&ctx, &organization, "INR").await, 500_000);
        assert_eq!(
            number(
                &ctx,
                "SELECT count(*) FROM instalments WHERE removed_at IS NULL"
            )
            .await,
            0
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_refunded_order_whose_money_was_returned_owes_nothing() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (first, _) = on_sale(&server, &mut owner, "seo-kit", 100_000).await;
        let (second, _) = on_sale(&server, &mut owner, "ads-kit", 50_000).await;
        let (mut client, organization) = customer(&server, CLIENT).await;
        set_auto_pay(&server, &mut client, &organization, false).await;
        credit(&server, &ctx, &mut owner, &organization, 177_000).await;

        // Marked refunded first, then its payment reversed.
        let one = ordered(
            &server,
            &mut owner,
            &mut client,
            &organization,
            &[&first],
            "balance",
        )
        .await;
        ok(change(&server, &mut owner, &one, "refunded").await);
        let projects = ok(client.get(&server, &org(&organization, "projects")).await);
        assert_eq!(projects.as_array().unwrap().len(), 1);
        reverse(&server, &ctx, &mut owner, &one).await;
        assert_eq!(balance(&ctx, &organization, "INR").await, 177_000);

        // The payment reversed first, then marked refunded.
        let two = ordered(
            &server,
            &mut owner,
            &mut client,
            &organization,
            &[&second],
            "later",
        )
        .await;
        change(&server, &mut owner, &two, "refunded")
            .await
            .refused(409, "not_paid");
        ok(client
            .post(
                &server,
                &org(
                    &organization,
                    &format!("store/orders/{}/pay", two["pid"].as_str().unwrap()),
                ),
                json!({}),
            )
            .await);
        reverse(&server, &ctx, &mut owner, &two).await;
        ok(change(&server, &mut owner, &two, "refunded").await);

        for order in [&one, &two] {
            let shown = seen(&server, &mut owner, order["pid"].as_str().unwrap()).await;
            assert_eq!(shown["state"], "refunded");
            let books = detail(&server, &mut owner, order["projectPid"].as_str().unwrap()).await;
            assert_eq!(books["status"], "completed");
            assert_eq!(books["instalments"], json!([]));
            // Nobody could pay it again, and its project is not opened apart from it.
            owner
                .post(
                    &server,
                    &admin(&format!(
                        "projects/{}/status",
                        order["projectPid"].as_str().unwrap()
                    )),
                    json!({ "status": "ongoing" }),
                )
                .await
                .refused(409, "store_order_bill");
            change(&server, &mut owner, order, "open")
                .await
                .refused(409, "order_closed");
        }
        set_auto_pay(&server, &mut client, &organization, true).await;
        assert_eq!(balance(&ctx, &organization, "INR").await, 177_000);
        let projects = ok(client.get(&server, &org(&organization, "projects")).await);
        assert_eq!(projects, json!([]));
        let billing = ok(owner.get(&server, &admin("billing")).await);
        assert_eq!(billing["due"], json!([]));

        // Money returned from the balance instead: the bill stays paid, so it can be reopened.
        let three = ordered(
            &server,
            &mut owner,
            &mut client,
            &organization,
            &[&first],
            "balance",
        )
        .await;
        ok(change(&server, &mut owner, &three, "refunded").await);
        ok(change_balance(
            &server,
            &ctx,
            &mut owner,
            &organization,
            "refund",
            "INR",
            59_000,
        )
        .await);
        ok(change(&server, &mut owner, &three, "open").await);
        let shown = seen(&server, &mut owner, three["pid"].as_str().unwrap()).await;
        assert_eq!(shown["state"], "paid");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_refunded_order_returned_in_parts_is_never_owed_again() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (product, _) = on_sale(&server, &mut owner, "seo-kit", 100_000).await;
        let (mut client, organization) = customer(&server, CLIENT).await;
        open_transfers(&server, &ctx, &mut owner).await;
        let order = ordered(
            &server,
            &mut owner,
            &mut client,
            &organization,
            &[&product],
            "later",
        )
        .await;
        let project = order["projectPid"].as_str().unwrap();
        let bill = order["instalmentPid"].as_str().unwrap();
        assert_eq!(pending(&server, &mut owner, project).await, 100_000);
        for part in [40_000, 60_000] {
            ok(record(&server, &mut owner, project, cash(&ctx, bill, part).await).await);
        }
        ok(change(&server, &mut owner, &order, "refunded").await);

        // The first payment returned: only what the other one still covers is left of the bill.
        reverse(&server, &ctx, &mut owner, &order).await;
        let books = detail(&server, &mut owner, project).await;
        assert_eq!(books["instalments"][0]["amount"], 60_000);
        let billing = ok(owner.get(&server, &admin("billing")).await);
        assert_eq!(billing["due"], json!([]));
        change(&server, &mut owner, &order, "open")
            .await
            .refused(409, "order_closed");
        // The money returned is owed nowhere, and nobody can pay it again.
        assert_eq!(pending(&server, &mut owner, project).await, 0);
        assert_eq!(
            ok(client.get(&server, &org(&organization, "projects")).await),
            json!([])
        );
        transfer(&server, &mut client, &organization, project)
            .await
            .refused(409, "project_closed");
        // Then the other: no bill is left.
        reverse(&server, &ctx, &mut owner, &order).await;
        let books = detail(&server, &mut owner, project).await;
        assert_eq!(books["instalments"], json!([]));
        assert_eq!(books["status"], "completed");
        assert_eq!(pending(&server, &mut owner, project).await, 0);
        transfer(&server, &mut client, &organization, project)
            .await
            .refused(409, "project_closed");
    })
    .await;
}

/// What staff see as still to be paid on the client's only project: on its own page, in the
/// list, on the client's page and in the list of clients, which all agree.
async fn pending(server: &TestServer, staff: &mut Browser, project: &str) -> i64 {
    let books = detail(server, staff, project).await;
    let pending = books["pending"].as_i64().unwrap();
    let status = books["status"].as_str().unwrap();
    let client = books["client"]["pid"].as_str().unwrap();
    for path in [
        format!("projects?status={status}&sort=pending"),
        format!("clients/{client}/projects"),
    ] {
        let listed = ok(staff.get(server, &admin(&path)).await);
        let rows = listed.get("items").unwrap_or(&listed);
        assert_eq!(line(rows, "pid", project)["pending"], pending, "{path}");
    }
    let clients = ok(staff.get(server, &admin("clients/list")).await);
    let owed = if pending == 0 {
        json!([])
    } else {
        json!([{ "currency": "INR", "amount": pending }])
    };
    assert_eq!(line(&clients["items"], "pid", client)["owed"], owed);
    pending
}

/// A client reports a bank transfer for a project.
async fn transfer(
    server: &TestServer,
    client: &mut Browser,
    organization: &str,
    project: &str,
) -> crate::requests::admin::support::Answer {
    let form = MultipartForm::new()
        .add_text("amount", "1000")
        .add_text("reference", "UTR 1");
    let path = org(organization, &format!("projects/{project}/transfers"));
    client.form_once(server, &path, Uuid::new_v4(), form).await
}

#[tokio::test]
#[serial]
async fn a_completed_project_that_is_no_store_order_still_takes_a_transfer() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (mut client, organization) = customer(&server, CLIENT).await;
        open_transfers(&server, &ctx, &mut owner).await;
        let site = project(&server, &mut owner, &organization, "Site", "INR", 5_000).await;
        ok(owner
            .post(
                &server,
                &admin(&format!("projects/{site}/status")),
                json!({ "status": "completed" }),
            )
            .await);
        assert_eq!(pending(&server, &mut owner, &site).await, 5_000);
        ok(transfer(&server, &mut client, &organization, &site).await);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn auto_pay_leaves_the_money_a_reversal_of_a_refunded_order_takes_back() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (product, _) = on_sale(&server, &mut owner, "seo-kit", 100_000).await;
        let (mut client, organization) = customer(&server, CLIENT).await;
        set_auto_pay(&server, &mut client, &organization, false).await;
        let order = ordered(
            &server,
            &mut owner,
            &mut client,
            &organization,
            &[&product],
            "later",
        )
        .await;
        let project_pid = order["projectPid"].as_str().unwrap();
        // Twice the price came in: the other half is in the balance.
        let bill = order["instalmentPid"].as_str().unwrap();
        let mut body = cash(&ctx, bill, 200_000).await;
        body["code"] = json!(fresh_code(&ctx).await);
        ok(record(&server, &mut owner, project_pid, body).await);
        assert_eq!(balance(&ctx, &organization, "INR").await, 118_000);
        ok(change(&server, &mut owner, &order, "refunded").await);
        ok(owner
            .post(
                &server,
                &admin(&format!("projects/{project_pid}/status")),
                json!({ "status": "on_hold" }),
            )
            .await);
        // Another bill is due by the time the payment is reversed.
        let site = project(&server, &mut owner, &organization, "Site", "INR", 50_000).await;
        let today = day(&ctx, 0).await;
        instalment(&server, &mut owner, &site, "Design", 50_000, Some(&today)).await;
        sql(&ctx, "UPDATE billing_profiles SET auto_pay_projects = true").await;

        reverse(&server, &ctx, &mut owner, &order).await;
        assert_eq!(balance(&ctx, &organization, "INR").await, 0);
        let books = detail(&server, &mut owner, project_pid).await;
        assert_eq!(books["status"], "completed");
        assert_eq!(books["instalments"], json!([]));
    })
    .await;
}

#[tokio::test]
#[serial]
async fn orders_closed_before_their_bills_were_are_put_right() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (mut client, organization) = customer(&server, CLIENT).await;
        let mut orders = Vec::new();
        for (slug, paid) in [("none", 0), ("part", 40_000), ("whole", 100_000)] {
            let (product, _) = on_sale(&server, &mut owner, slug, 100_000).await;
            let order = ordered(
                &server,
                &mut owner,
                &mut client,
                &organization,
                &[&product],
                "later",
            )
            .await;
            let project = order["projectPid"].as_str().unwrap().to_owned();
            let bill = order["instalmentPid"].as_str().unwrap();
            if paid > 0 {
                let entry = cash(&ctx, bill, paid).await;
                ok(record(&server, &mut owner, &project, entry).await);
            }
            orders.push(project);
        }
        sql(&ctx, "UPDATE store_orders SET status = 'refunded'").await;
        let migrations = Migrator::migrations();
        let at = migrations
            .iter()
            .position(|m| m.name() == "m20261224_000103_closed_order_bills")
            .unwrap();
        let steps = u32::try_from(migrations.len() - at).unwrap();
        Migrator::down(&ctx.db, Some(steps)).await.unwrap();
        Migrator::up(&ctx.db, None).await.unwrap();

        for (project, status, amounts) in [
            (&orders[0], "completed", vec![]),
            (&orders[1], "completed", vec![40_000]),
            (&orders[2], "ongoing", vec![100_000]),
        ] {
            let books = detail(&server, &mut owner, project).await;
            assert_eq!(books["status"], status);
            let left: Vec<i64> = books["instalments"]
                .as_array()
                .unwrap()
                .iter()
                .map(|bill| bill["amount"].as_i64().unwrap())
                .collect();
            assert_eq!(left, amounts);
        }
    })
    .await;
}

#[tokio::test]
#[serial]
async fn an_order_is_placed_only_for_the_total_shown_and_once_per_key() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        // Taxed one by one they cost a unit more than the server charges for their sum.
        let (first, _) = on_sale(&server, &mut owner, "seo-kit", 10_003).await;
        let (second, _) = on_sale(&server, &mut owner, "ads-kit", 10_003).await;
        let (mut client, organization) = customer(&server, CLIENT).await;
        let path = org(&organization, "store/orders");
        let body = |total: i64, currency: &str| {
            json!({ "products": [first, second], "pay": "later",
                "expectedTotal": total, "currency": currency })
        };
        for wrong in [body(23_608, "INR"), body(23_607, "USD")] {
            client
                .post_once(&server, &path, Uuid::new_v4(), wrong)
                .await
                .refused(409, "price_changed");
        }
        assert_eq!(number(&ctx, "SELECT count(*) FROM store_orders").await, 0);

        let key = Uuid::new_v4();
        let placed = ok(client
            .post_once(&server, &path, key, body(23_607, "INR"))
            .await);
        // The same request again answers the same order, whatever the total is now.
        let again = json!({ "products": [second, first], "pay": "later", "expectedTotal": 1 });
        assert_eq!(
            ok(client.post_once(&server, &path, key, again).await),
            placed
        );
        for other in [
            json!({ "products": [first], "pay": "later" }),
            json!({ "products": [first, second], "pay": "balance" }),
        ] {
            client
                .post_once(&server, &path, key, other)
                .await
                .refused(409, "idempotency_mismatch");
        }
    })
    .await;
}

#[tokio::test]
#[serial]
async fn staff_see_every_order_s_client_and_the_client_no_staff_note() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (first, _) = on_sale(&server, &mut owner, "seo-kit", 100_000).await;
        let (second, _) = on_sale(&server, &mut owner, "ads-kit", 50_000).await;
        let mut longer = product_body("ads-kit", 50_000);
        longer["downloadDays"] = json!(90);
        ok(owner
            .put(&server, &store(&format!("products/{second}")), longer)
            .await);
        let (third, _) = on_sale(&server, &mut owner, "web-kit", 10_000).await;
        let (mut client, organization) = customer(&server, CLIENT).await;
        credit(&server, &ctx, &mut owner, &organization, 177_000).await;
        let both = ordered(
            &server,
            &mut owner,
            &mut client,
            &organization,
            &[&first, &second],
            "balance",
        )
        .await;
        let one = ordered(
            &server,
            &mut owner,
            &mut client,
            &organization,
            &[&third],
            "later",
        )
        .await;
        ok(change(&server, &mut owner, &one, "cancelled").await);

        let listed = ok(owner.get(&server, &store("orders")).await);
        assert_eq!(listed.as_array().unwrap().len(), 2);
        for order in listed.as_array().unwrap() {
            assert_eq!(order["client"]["pid"], organization.as_str(), "{order}");
            assert_eq!(order["placedBy"], "Asha Studio");
        }
        assert_eq!(listed[0]["note"], "Asked by the client");
        let mine = ok(client
            .get(&server, &org(&organization, "store/orders"))
            .await);
        for order in mine.as_array().unwrap() {
            for hidden in ["note", "client", "placedBy"] {
                assert!(order.get(hidden).is_none(), "{order}");
            }
        }

        // Each item keeps its own days; the order names the first to end.
        let shown = line(&mine, "pid", both["pid"].as_str().unwrap());
        let until = |item: &Value| item["downloadsUntil"].as_str().unwrap().to_owned();
        let (short, long) = (until(&shown["items"][0]), until(&shown["items"][1]));
        assert!(short < long, "{shown}");
        assert_eq!(until(shown), short);
        assert!(line(&mine, "pid", one["pid"].as_str().unwrap())["items"][0]
            .get("downloadsUntil")
            .is_none());
    })
    .await;
}

#[tokio::test]
#[serial]
async fn whatever_names_an_order_s_project_gives_the_order_number() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (product, _) = on_sale(&server, &mut owner, "seo-kit", 100_000).await;
        let (mut client, organization) = customer(&server, CLIENT).await;
        verify(&ctx, CLIENT).await;
        sql(&ctx, "UPDATE users SET language = 'hi'").await;
        credit(&server, &ctx, &mut owner, &organization, 118_000).await;
        let from = sent(&ctx);
        let order = ordered(
            &server,
            &mut owner,
            &mut client,
            &organization,
            &[&product],
            "balance",
        )
        .await;
        let number = order["number"].as_str().unwrap();
        let project = order["projectPid"].as_str().unwrap();
        // The payment mail names it in the client's language.
        let mails = mail_texts(&ctx, from);
        assert!(
            mails
                .iter()
                .any(|mail| mail.contains(&format!("स्टोर ऑर्डर {number}"))),
            "{mails:?}"
        );
        assert!(mails.iter().all(|mail| !mail.contains("Store order")));
        // Every mail about it links to the order's page, which stays when it is closed.
        let page = format!(
            "/o/{organization}/store/orders/{}",
            order["pid"].as_str().unwrap()
        );
        assert!(mails.iter().all(|mail| mail.contains(&page)), "{mails:?}");
        // The activity names the order, with its money apart.
        let activity = ok(owner
            .get(&server, &admin(&format!("clients/{organization}/activity")))
            .await);
        let placed = line(&activity, "action", "store_order_placed");
        assert_eq!(placed["target"], number);
        assert_eq!(
            placed["amount"],
            json!({ "amount": 118_000, "currency": "INR" })
        );

        let mine = |rest: &str| org(&organization, rest);
        let projects = ok(client.get(&server, &mine("projects")).await);
        assert_eq!(projects[0]["storeOrder"], number);
        let notices = ok(client.get(&server, &mine("notifications")).await);
        assert_eq!(notices[0]["storeOrder"], number);
        assert_eq!(notices[0]["storeOrderPid"], order["pid"]);
        let report = ok(client.get(&server, &mine("payments")).await);
        assert_eq!(line(&report, "kind", "payment")["storeOrder"], number);
        let wallet = ok(client.get(&server, &mine("balance")).await);
        assert_eq!(
            line(&wallet["entries"], "kind", "project")["storeOrder"],
            number
        );
        assert!(line(&wallet["entries"], "kind", "adjustment")
            .get("storeOrder")
            .is_none());

        let books = detail(&server, &mut owner, project).await;
        assert_eq!(books["storeOrder"], number);
        assert_eq!(books["createdBy"], "Asha Studio");
        let listed = ok(owner.get(&server, &admin("projects")).await);
        assert_eq!(listed["items"][0]["storeOrder"], number);
        let billing = ok(owner.get(&server, &admin("billing")).await);
        assert_eq!(billing["history"][0]["storeOrder"], number);
        let ledger = ok(owner
            .get(&server, &admin(&format!("balances/{organization}")))
            .await);
        assert_eq!(
            line(&ledger["entries"], "kind", "project")["storeOrder"],
            number
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_deleted_account_leaves_no_name_or_address_on_its_orders() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (product, file) = on_sale(&server, &mut owner, "seo-kit", 100_000).await;
        let (mut client, organization) = customer(&server, CLIENT).await;
        verify(&ctx, CLIENT).await;
        credit(&server, &ctx, &mut owner, &organization, 118_000).await;
        let order = ordered(
            &server,
            &mut owner,
            &mut client,
            &organization,
            &[&product],
            "balance",
        )
        .await;
        let pid = order["pid"].as_str().unwrap().to_owned();
        let item = order["items"][0]["pid"].as_str().unwrap();
        let link = ok(client
            .post(
                &server,
                &org(
                    &organization,
                    &format!("store/orders/{pid}/items/{item}/files/{file}/link"),
                ),
                json!({}),
            )
            .await);
        let url = link["url"].as_str().unwrap();
        assert_eq!(client.download(&server, url).await.0, 200);
        let staff_path = store(&format!("orders/{pid}/items/{item}/files/{file}/download"));
        assert_eq!(owner.download(&server, &staff_path).await.0, 200);
        let shown = seen(&server, &mut owner, &pid).await;
        assert_eq!(
            line(&shown["downloadLog"], "by", "client")["name"],
            "Asha Studio"
        );

        // As rows written before the name was left out.
        sql(&ctx, "UPDATE store_orders SET by_name = 'Asha Studio'").await;
        sql(&ctx, "UPDATE projects SET by_name = 'Asha Studio'").await;
        // Of a download, only a client's name and address can go, and nothing else changes.
        for refused in [
            "UPDATE store_downloads SET by_name = 'Someone' WHERE by_user_pid IS NOT NULL",
            "UPDATE store_downloads SET by_name = '', ip = NULL, created_at = now() \
             WHERE by_user_pid IS NOT NULL",
            "UPDATE store_downloads SET by_name = '', ip = NULL WHERE by_staff_pid IS NOT NULL",
            "DELETE FROM store_downloads",
        ] {
            assert!(
                ctx.db.execute_unprepared(refused).await.is_err(),
                "{refused}"
            );
        }

        let user = users::Model::find_by_email(&ctx.db, CLIENT).await.unwrap();
        let txn = ctx.db.begin().await.unwrap();
        account_deletion::erase_locked(&txn, &user, None)
            .await
            .unwrap();
        txn.commit().await.unwrap();

        for table in ["store_orders", "projects"] {
            assert_eq!(
                text(&ctx, &format!("SELECT by_name FROM {table}")).await,
                Some(String::new())
            );
        }
        let clients = "FROM store_downloads WHERE by_user_pid IS NOT NULL";
        assert_eq!(
            text(&ctx, &format!("SELECT by_name {clients}")).await,
            Some(String::new())
        );
        assert_eq!(text(&ctx, &format!("SELECT ip {clients}")).await, None);
        let shown = seen(&server, &mut owner, &pid).await;
        assert_eq!(shown["placedBy"], "");
        assert_eq!(line(&shown["downloadLog"], "by", "client")["name"], "");
        assert_ne!(line(&shown["downloadLog"], "by", "staff")["name"], "");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_download_counts_only_once_its_file_was_read() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (product, file) = on_sale(&server, &mut owner, "seo-kit", 100_000).await;
        let (mut client, organization) = customer(&server, CLIENT).await;
        verify(&ctx, CLIENT).await;
        credit(&server, &ctx, &mut owner, &organization, 118_000).await;
        let order = ordered(
            &server,
            &mut owner,
            &mut client,
            &organization,
            &[&product],
            "balance",
        )
        .await;
        let link_path = org(
            &organization,
            &format!(
                "store/orders/{}/items/{}/files/{file}/link",
                order["pid"].as_str().unwrap(),
                order["items"][0]["pid"].as_str().unwrap()
            ),
        );
        let link = ok(client.post(&server, &link_path, json!({})).await);
        let url = link["url"].as_str().unwrap();

        let stored = files::Entity::find()
            .filter(files::Column::Kind.eq("product_file"))
            .one(&ctx.db)
            .await
            .unwrap()
            .unwrap();
        let path = std::path::Path::new(&stored.storage_key);
        ctx.storage.delete(path).await.unwrap();
        assert_eq!(client.download(&server, url).await.0, 500);
        assert_eq!(
            number(&ctx, "SELECT count(*) FROM store_downloads").await,
            0
        );
        // Back again: the same link still works, once.
        ctx.storage
            .upload(path, &axum::body::Bytes::from_static(ZIP))
            .await
            .unwrap();
        assert_eq!(client.download(&server, url).await.0, 200);
        assert_eq!(client.download(&server, url).await.0, 404);

        // Links long past their minutes are cleaned away; newer ones are kept.
        ok(client.post(&server, &link_path, json!({})).await);
        sql(
            &ctx,
            "UPDATE store_download_links SET expires_at = now() - interval '25 hours' \
             WHERE used_at IS NOT NULL",
        )
        .await;
        jobs::cleanup(&ctx).await.unwrap();
        assert_eq!(
            number(
                &ctx,
                "SELECT count(*) FROM store_download_links WHERE used_at IS NULL"
            )
            .await,
            1
        );
        assert_eq!(
            number(&ctx, "SELECT count(*) FROM store_download_links").await,
            1
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn no_more_links_work_than_downloads_are_left_and_the_newest_always_does() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (product, file) = on_sale(&server, &mut owner, "seo-kit", 100_000).await;
        let (mut client, organization) = customer(&server, CLIENT).await;
        verify(&ctx, CLIENT).await;
        credit(&server, &ctx, &mut owner, &organization, 118_000).await;
        let order = ordered(
            &server,
            &mut owner,
            &mut client,
            &organization,
            &[&product],
            "balance",
        )
        .await;
        let path = org(
            &organization,
            &format!(
                "store/orders/{}/items/{}/files/{file}/link",
                order["pid"].as_str().unwrap(),
                order["items"][0]["pid"].as_str().unwrap()
            ),
        );
        // The product allows two downloads.
        let mut links = Vec::new();
        for _ in 0..3 {
            let link = ok(client.post(&server, &path, json!({})).await);
            links.push(link["url"].as_str().unwrap().to_owned());
        }
        assert_eq!(client.download(&server, &links[0]).await.0, 404);
        // A link is only for the person who asked for it; nobody else can use it up.
        let (stranger, _) = customer(&server, "stranger@example.org").await;
        assert_eq!(stranger.download(&server, &links[1]).await.0, 404);
        assert_eq!(Browser::default().download(&server, &links[1]).await.0, 401);
        // One link used twice at once counts one download.
        let (first, second) = Box::pin(async {
            tokio::join!(
                client.download(&server, &links[1]),
                client.download(&server, &links[1])
            )
        })
        .await;
        let mut statuses = [first.0, second.0];
        statuses.sort_unstable();
        assert_eq!(statuses, [200, 404]);
        assert_eq!(
            number(&ctx, "SELECT count(*) FROM store_downloads").await,
            1
        );

        // One is left: a new link ends the older one, and works.
        let newest = ok(client.post(&server, &path, json!({})).await);
        assert_eq!(client.download(&server, &links[2]).await.0, 404);
        let newest = newest["url"].as_str().unwrap();
        assert_eq!(client.download(&server, newest).await.0, 200);
        client
            .post(&server, &path, json!({}))
            .await
            .refused(409, "download_limit");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_cancelled_or_refunded_order_is_not_mailed() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (product, _) = on_sale(&server, &mut owner, "seo-kit", 100_000).await;
        let (mut client, organization) = customer(&server, CLIENT).await;
        verify(&ctx, CLIENT).await;
        let order = ordered(
            &server,
            &mut owner,
            &mut client,
            &organization,
            &[&product],
            "later",
        )
        .await;
        let user = users::Model::find_by_email(&ctx.db, CLIENT).await.unwrap();
        let pid = Uuid::parse_str(order["pid"].as_str().unwrap()).unwrap();
        let before = sent(&ctx);
        orders::deliver(&ctx, pid, user.pid).await.unwrap();
        assert_eq!(sent(&ctx), before + 1);
        ok(change(&server, &mut owner, &order, "cancelled").await);
        let before = sent(&ctx);
        orders::deliver(&ctx, pid, user.pid).await.unwrap();
        assert_eq!(sent(&ctx), before);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_description_may_be_as_long_as_it_is_allowed_to_be() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let mut body = product_body("seo-kit", 100_000);
        // 99,000 characters of three bytes each, in two languages.
        let long = format!("<p>{}</p>", "क".repeat(99_000));
        body["description"] = json!({ "en": long, "hi": long });
        let created = ok(owner.post(&server, &store("products"), body.clone()).await);
        let path = store(&format!("products/{}", created["pid"].as_str().unwrap()));
        ok(owner.put(&server, &path, body.clone()).await);
        let shown = ok(owner.get(&server, &path).await);
        assert_eq!(shown["description"]["hi"], long.as_str());

        body["description"]["en"] = json!("a".repeat(100_001));
        owner
            .put(&server, &path, body.clone())
            .await
            .refused(400, "invalid_description");
        body["description"]["en"] = json!("a".repeat(3 * 1024 * 1024));
        owner
            .put(&server, &path, body)
            .await
            .refused(413, "invalid_description");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_file_taken_off_a_product_stays_with_the_orders_paid_before() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (product, old_file) = on_sale(&server, &mut owner, "seo-kit", 100_000).await;
        let (mut client, organization) = customer(&server, CLIENT).await;
        verify(&ctx, CLIENT).await;
        credit(&server, &ctx, &mut owner, &organization, 118_000).await;
        let order = ordered(
            &server,
            &mut owner,
            &mut client,
            &organization,
            &[&product],
            "balance",
        )
        .await;
        let order_pid = order["pid"].as_str().unwrap();
        let item = order["items"][0]["pid"].as_str().unwrap();

        let added = ok(owner
            .form(
                &server,
                false,
                &store(&format!("products/{product}/files")),
                upload("extra.zip", ZIP),
            )
            .await);
        let new_file = added["pid"].as_str().unwrap();
        ok(owner
            .delete(
                &server,
                &store(&format!("products/{product}/files/{old_file}")),
            )
            .await);

        let shown = ok(client
            .get(
                &server,
                &org(&organization, &format!("store/orders/{order_pid}")),
            )
            .await);
        let listed: Vec<&str> = shown["items"][0]["files"]
            .as_array()
            .unwrap()
            .iter()
            .map(|file| file["pid"].as_str().unwrap())
            .collect();
        assert!(listed.contains(&old_file.as_str()), "{listed:?}");
        assert!(listed.contains(&new_file), "{listed:?}");

        let link_path = org(
            &organization,
            &format!("store/orders/{order_pid}/items/{item}/files/{old_file}/link"),
        );
        let link = ok(client.post(&server, &link_path, json!({})).await);
        let url = link["url"].as_str().unwrap().to_owned();
        assert_eq!(client.download(&server, &url).await.0, 200);

        let public = ok(owner
            .get(&server, &store(&format!("products/{product}")))
            .await);
        let files: Vec<&str> = public["files"]
            .as_array()
            .unwrap()
            .iter()
            .map(|file| file["pid"].as_str().unwrap())
            .collect();
        assert!(!files.contains(&old_file.as_str()), "{files:?}");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_file_removed_before_an_order_was_paid_is_not_part_of_it() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (product, old_file) = on_sale(&server, &mut owner, "seo-kit", 100_000).await;
        ok(owner
            .form(
                &server,
                false,
                &store(&format!("products/{product}/files")),
                upload("extra.zip", ZIP),
            )
            .await);
        ok(owner
            .delete(
                &server,
                &store(&format!("products/{product}/files/{old_file}")),
            )
            .await);
        let (mut client, organization) = customer(&server, CLIENT).await;
        verify(&ctx, CLIENT).await;
        credit(&server, &ctx, &mut owner, &organization, 118_000).await;
        let order = ordered(
            &server,
            &mut owner,
            &mut client,
            &organization,
            &[&product],
            "balance",
        )
        .await;
        let link_path = org(
            &organization,
            &format!(
                "store/orders/{}/items/{}/files/{old_file}/link",
                order["pid"].as_str().unwrap(),
                order["items"][0]["pid"].as_str().unwrap()
            ),
        );
        client
            .post(&server, &link_path, json!({}))
            .await
            .refused(404, "not_found");
    })
    .await;
}
