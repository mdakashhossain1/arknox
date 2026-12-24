//! Website content: the admin's Content area and the public read API.
//!
//! The deploy hook is never called for real: it points at a local stand-in that records
//! each call.

use std::{
    future::IntoFuture,
    sync::{Arc, Mutex},
};

use arknox_api::{app::App, content, staff_access::Role};
use axum::{extract::State, routing::post, Router};
use axum_test::multipart::{MultipartForm, Part};
use loco_rs::{
    app::Hooks, boot::StartMode, environment::Environment, testing::prelude::*, TestServer,
};
use serde_json::{json, Value};
use serial_test::serial;

use super::{
    admin::support::{environment, sql, Browser},
    billing::support::{audits, count, number, ok, owner, staff, ADMIN},
    public_ids::leaks,
};

const PUBLIC: &str = "/api/v1/content";

fn content(rest: &str) -> String {
    format!("{ADMIN}/content{rest}")
}

fn png(width: u32, height: u32) -> Vec<u8> {
    let chunk = |kind: &[u8], data: &[u8]| {
        let mut bytes = u32::try_from(data.len()).unwrap().to_be_bytes().to_vec();
        bytes.extend(kind);
        bytes.extend(data);
        bytes.extend([0, 0, 0, 0]);
        bytes
    };
    let mut header = width.to_be_bytes().to_vec();
    header.extend(height.to_be_bytes());
    header.extend([8, 2, 0, 0, 0]);
    let mut bytes = b"\x89PNG\r\n\x1a\n".to_vec();
    bytes.extend(chunk(b"IHDR", &header));
    bytes.extend(chunk(b"tEXt", b"Comment\0taken at home"));
    bytes.extend(chunk(b"IDAT", b"pixels"));
    bytes.extend(chunk(b"IEND", b""));
    bytes
}

async fn image(server: &TestServer, browser: &mut Browser) -> String {
    let form =
        MultipartForm::new().add_part("file", Part::bytes(png(40, 30)).file_name("cover.png"));
    let body = ok(browser.form(server, false, &content("/images"), form).await);
    body["pid"].as_str().unwrap().to_owned()
}

/// A public read that must succeed, with no row number in it.
async fn public(server: &TestServer, path: &str) -> Value {
    let response = server.get(&format!("{PUBLIC}{path}")).await;
    response.assert_status_ok();
    assert_eq!(
        response.header("cache-control").to_str().unwrap(),
        "public, max-age=60"
    );
    let body: Value = response.json();
    assert_eq!(leaks(&body), Vec::<String>::new(), "in {body}");
    body
}

async fn public_status(server: &TestServer, path: &str) -> u16 {
    server
        .get(&format!("{PUBLIC}{path}"))
        .expect_failure()
        .await
        .status_code()
        .as_u16()
}

fn post_input(slug: &str, published: bool) -> Value {
    json!({
        "slug": slug,
        "texts": {
            "en": {
                "title": "Shipping a Rust API",
                "excerpt": "What we learnt.",
                "body": "<p onclick=\"steal()\">Hello <strong>world</strong><script>alert(1)</script></p>",
                "seoTitle": "Rust API lessons",
                "seoDescription": "Lessons from shipping a Rust API.",
            },
            "hi": { "title": "", "excerpt": "", "body": "", "seoTitle": "", "seoDescription": "" },
        },
        "tags": ["Rust", "rust", " API "],
        "author": "Asha Rao",
        "published": published,
    })
}

#[tokio::test]
#[serial]
async fn only_content_staff_reach_the_content_area() {
    environment();
    request::<App, _, _>(|request, ctx| async move {
        let mut finance = staff(&request, &ctx, "finance@example.org", Role::Finance).await;
        finance
            .get(&request, &content("/posts"))
            .await
            .refused(404, "not_found");
        finance
            .post(&request, &content("/posts"), post_input("a", false))
            .await
            .refused(404, "not_found");
        let mut support = staff(&request, &ctx, "support@example.org", Role::Support).await;
        let body = ok(support.get(&request, &content("/settings")).await);
        assert_eq!(body, json!({ "deployHook": false }));
        let mut owner = owner(&request, &ctx).await;
        ok(owner.get(&request, &content("/faq")).await);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_post_is_public_only_once_published_and_its_time_has_come() {
    environment();
    request::<App, _, _>(|request, ctx| async move {
        let mut editor = staff(&request, &ctx, "support@example.org", Role::Support).await;
        let category = ok(editor
            .post(
                &request,
                &content("/categories"),
                json!({ "texts": { "en": { "name": "Engineering" }, "hi": { "name": "इंजीनियरिंग" } } }),
            )
            .await);
        let category = category["pid"].as_str().unwrap().to_owned();
        let mut input = post_input("", false);
        input["category"] = Value::from(category.as_str());
        let created = ok(editor.post(&request, &content("/posts"), input.clone()).await);
        assert_eq!(created["site"], "unchanged");
        let pid = created["pid"].as_str().unwrap().to_owned();

        // A draft is not on the website.
        assert_eq!(public(&request, "/posts").await["total"], 0);
        assert_eq!(public_status(&request, "/posts/shipping-a-rust-api").await, 404);

        let detail = ok(editor.get(&request, &content(&format!("/posts/{pid}"))).await);
        assert_eq!(detail["slug"], "shipping-a-rust-api");
        assert_eq!(detail["status"], "draft");
        assert_eq!(detail["tags"], json!(["Rust", "API"]));
        assert_eq!(
            detail["texts"]["en"]["body"],
            "<p>Hello <strong>world</strong></p>"
        );
        assert!(detail["texts"].get("hi").is_none());

        // Scheduled for tomorrow: still not public.
        input["published"] = Value::Bool(true);
        input["publishAt"] = Value::from("2999-01-01T00:00:00Z");
        let saved = ok(editor.put(&request, &content(&format!("/posts/{pid}")), input.clone()).await);
        assert_eq!(saved["site"], "unchanged");
        let list = ok(editor.get(&request, &content("/posts?status=scheduled")).await);
        assert_eq!(list["items"].as_array().unwrap().len(), 1);
        assert_eq!(public(&request, "/posts").await["total"], 0);
        assert_eq!(audits(&ctx, "content_published").await, 1);

        // Its time comes: the task asks for one rebuild, once.
        sql(&ctx, "UPDATE content_posts SET publish_at = now() - interval '1 minute'").await;
        let (due, update) = content::announce_due(&ctx).await.unwrap();
        assert_eq!((due, update), (1, content::SiteUpdate::NextBuild));
        assert_eq!(content::announce_due(&ctx).await.unwrap().0, 0);

        let page = public(&request, "/posts?lang=hi").await;
        assert_eq!(page["total"], 1);
        let item = &page["items"][0];
        assert_eq!(item["lang"], "en");
        assert_eq!(item["languages"], json!(["en"]));
        assert_eq!(item["category"]["name"], "इंजीनियरिंग");
        assert_eq!(item["category"]["lang"], "hi");
        assert!(item.get("body").is_none());
        let full = public(&request, "/posts?full=true").await;
        assert_eq!(full["items"][0]["body"], "<p>Hello <strong>world</strong></p>");
        let post = public(&request, "/posts/shipping-a-rust-api?lang=ar").await;
        assert_eq!(post["title"], "Shipping a Rust API");
        let categories = public(&request, "/categories").await;
        assert_eq!(categories, json!([{ "slug": "engineering", "lang": "en", "name": "Engineering", "posts": 1 }]));
        assert_eq!(public(&request, "/posts?category=engineering").await["total"], 1);
        assert_eq!(public(&request, "/posts?category=nothing").await["total"], 0);
        let far = public(&request, &format!("/posts?page={}&perPage=0", u64::MAX)).await;
        assert_eq!(far["items"], json!([]));

        // Unpublish, then delete: both in the audit log.
        input["published"] = Value::Bool(false);
        let saved = ok(editor.put(&request, &content(&format!("/posts/{pid}")), input).await);
        assert_eq!(saved["site"], "next_build");
        assert_eq!(public(&request, "/posts").await["total"], 0);
        assert_eq!(audits(&ctx, "content_unpublished").await, 1);
        ok(editor.delete(&request, &content(&format!("/posts/{pid}"))).await);
        assert_eq!(audits(&ctx, "content_deleted").await, 1);
        assert_eq!(count(&ctx, "content_posts").await, 0);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn posts_need_english_and_a_free_address() {
    environment();
    request::<App, _, _>(|request, ctx| async move {
        let mut owner = owner(&request, &ctx).await;
        let path = content("/posts");
        ok(owner.post(&request, &path, post_input("hello", true)).await);
        owner
            .post(&request, &path, post_input("hello", false))
            .await
            .refused(409, "slug_taken");
        owner
            .post(&request, &path, post_input("Not a slug!", false))
            .await
            .refused(400, "invalid_slug");
        let mut input = post_input("other", false);
        input["texts"] = json!({ "hi": { "title": "नमस्ते", "body": "<p>नमस्ते</p>" } });
        owner
            .post(&request, &path, input)
            .await
            .refused(400, "invalid_request");
        let mut input = post_input("other", false);
        input["texts"]["ar"] = json!({ "title": "مرحبا", "body": "" });
        owner
            .post(&request, &path, input)
            .await
            .refused(400, "invalid_request");
        let mut input = post_input("other", false);
        input["cover"] = Value::from("00000000-0000-4000-8000-000000000000");
        owner
            .post(&request, &path, input)
            .await
            .refused(400, "invalid_request");
        let mut input = post_input("other", false);
        input["texts"]["hi"] = json!({ "title": "रस्ट", "body": "<p>हिंदी</p>" });
        ok(owner.post(&request, &path, input).await);
        let page = public(&request, "/posts?lang=hi").await;
        assert_eq!(page["items"][0]["slug"], "hello");
        assert_eq!(page["items"][0]["lang"], "en");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn images_are_public_only_while_a_published_item_uses_them() {
    environment();
    request::<App, _, _>(|request, ctx| async move {
        let mut owner = owner(&request, &ctx).await;
        let cover = image(&request, &mut owner).await;
        let wrong = MultipartForm::new().add_part(
            "file",
            Part::bytes(b"%PDF-1.7\n".to_vec()).file_name("a.pdf"),
        );
        owner
            .form(&request, false, &content("/images"), wrong)
            .await
            .refused(400, "file_type");
        let (status, _, bytes) = owner
            .download(&request, &content(&format!("/images/{cover}")))
            .await;
        assert_eq!(status, 200);
        assert!(!bytes.windows(7).any(|window| window == b"taken a"));
        assert_eq!(
            public_status(&request, &format!("/images/{cover}")).await,
            404
        );

        let mut input = post_input("with-cover", true);
        input["cover"] = Value::from(cover.as_str());
        let pid = ok(owner
            .post(&request, &content("/posts"), input.clone())
            .await)["pid"]
            .as_str()
            .unwrap()
            .to_owned();
        let response = request.get(&format!("{PUBLIC}/images/{cover}")).await;
        response.assert_status_ok();
        assert_eq!(
            response.header("cache-control").to_str().unwrap(),
            "public, max-age=31536000, immutable"
        );
        assert_eq!(
            response.header("content-type").to_str().unwrap(),
            "image/png"
        );
        let listed = public(&request, "/posts").await;
        assert_eq!(listed["items"][0]["cover"]["pid"], cover.as_str());

        // A new cover releases the old image.
        let second = image(&request, &mut owner).await;
        input["cover"] = Value::from(second.as_str());
        ok(owner
            .put(&request, &content(&format!("/posts/{pid}")), input)
            .await);
        assert_eq!(
            public_status(&request, &format!("/images/{cover}")).await,
            404
        );
        assert_eq!(count(&ctx, "files").await, 1);
        ok(owner
            .delete(&request, &content(&format!("/posts/{pid}")))
            .await);
        assert_eq!(count(&ctx, "files").await, 0);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_portfolio_item_needs_one_primary_image() {
    environment();
    request::<App, _, _>(|request, ctx| async move {
        let mut owner = owner(&request, &ctx).await;
        let first = image(&request, &mut owner).await;
        let second = image(&request, &mut owner).await;
        let input = |images: Value| {
            json!({
                "texts": { "en": { "title": "Tectonic steel site", "description": "A new website." } },
                "client": "Tectonic Steel",
                "link": "https://example.org/work",
                "tags": ["Web"],
                "images": images,
                "shown": true,
            })
        };
        let path = content("/portfolio");
        owner
            .post(&request, &path, input(json!([])))
            .await
            .refused(400, "image_required");
        owner
            .post(&request, &path, input(json!([{ "pid": first, "primary": true }, { "pid": second, "primary": true }])))
            .await
            .refused(400, "invalid_request");
        owner
            .post(&request, &path, input(json!([{ "pid": first }])))
            .await
            .refused(400, "invalid_request");
        let mut bad_link = input(json!([{ "pid": first, "primary": true }]));
        bad_link["link"] = Value::from("javascript:alert(1)");
        owner.post(&request, &path, bad_link).await.refused(400, "invalid_request");
        let created = ok(owner
            .post(&request, &path, input(json!([{ "pid": first }, { "pid": second, "primary": true }])))
            .await);
        assert_eq!(created["site"], "next_build");
        let list = public(&request, "/portfolio?lang=hi").await;
        assert_eq!(list[0]["slug"], "tectonic-steel-site");
        assert_eq!(list[0]["lang"], "en");
        assert_eq!(list[0]["images"][0]["pid"], second.as_str());
        assert_eq!(list[0]["images"][1]["pid"], first.as_str());

        // Dropping an image releases it; hiding takes the item off the site.
        let pid = created["pid"].as_str().unwrap();
        let mut hidden = input(json!([{ "pid": second, "primary": true }]));
        hidden["shown"] = Value::Bool(false);
        ok(owner.put(&request, &content(&format!("/portfolio/{pid}")), hidden).await);
        assert_eq!(count(&ctx, "files").await, 1);
        assert_eq!(public(&request, "/portfolio").await, json!([]));
        assert_eq!(audits(&ctx, "content_unpublished").await, 1);
        assert_eq!(public_status(&request, &format!("/images/{second}")).await, 404);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn the_faq_shows_shown_questions_in_order() {
    environment();
    request::<App, _, _>(|request, ctx| async move {
        let mut owner = owner(&request, &ctx).await;
        let group = |name: &str| json!({ "texts": { "en": { "name": name } } });
        let general = ok(owner
            .post(&request, &content("/faq/groups"), group("General"))
            .await)["pid"]
            .as_str()
            .unwrap()
            .to_owned();
        let billing = ok(owner
            .post(&request, &content("/faq/groups"), group("Billing"))
            .await)["pid"]
            .as_str()
            .unwrap()
            .to_owned();
        let item = |group: &str, question: &str, shown: bool| {
            json!({
                "group": group,
                "texts": {
                    "en": { "question": question, "answer": "Yes.\nWe do." },
                    "ar": { "question": format!("{question}؟"), "answer": "نعم." },
                },
                "shown": shown,
            })
        };
        let first = ok(owner
            .post(
                &request,
                &content("/faq/items"),
                item(&general, "Do you build apps", true),
            )
            .await)["pid"]
            .as_str()
            .unwrap()
            .to_owned();
        let second = ok(owner
            .post(
                &request,
                &content("/faq/items"),
                item(&general, "Do you host", true),
            )
            .await)["pid"]
            .as_str()
            .unwrap()
            .to_owned();
        let hidden = ok(owner
            .post(
                &request,
                &content("/faq/items"),
                item(&billing, "Hidden one", false),
            )
            .await)["pid"]
            .as_str()
            .unwrap()
            .to_owned();
        let faq = public(&request, "/faq?lang=ar").await;
        assert_eq!(faq.as_array().unwrap().len(), 1);
        assert_eq!(faq[0]["lang"], "en");
        assert_eq!(faq[0]["items"][0]["question"], "Do you build apps؟");
        assert_eq!(faq[0]["items"][0]["lang"], "ar");

        owner
            .delete(&request, &content(&format!("/faq/groups/{billing}")))
            .await
            .refused(409, "group_not_empty");
        // The order must name every group and question once.
        owner
            .put(
                &request,
                &content("/faq/order"),
                json!({ "groups": [{ "pid": general, "items": [second, first] }] }),
            )
            .await
            .refused(400, "invalid_request");
        ok(owner
            .put(
                &request,
                &content("/faq/order"),
                json!({ "groups": [
                    { "pid": billing, "items": [second] },
                    { "pid": general, "items": [first, hidden] },
                ] }),
            )
            .await);
        let faq = public(&request, "/faq").await;
        assert_eq!(faq[0]["name"], "Billing");
        assert_eq!(faq[0]["items"][0]["question"], "Do you host");
        assert_eq!(faq[1]["items"].as_array().unwrap().len(), 1);
        ok(owner
            .delete(&request, &content(&format!("/faq/items/{second}")))
            .await);
        ok(owner
            .delete(&request, &content(&format!("/faq/groups/{billing}")))
            .await);
        assert_eq!(audits(&ctx, "content_deleted").await, 2);
        let admin = ok(owner.get(&request, &content("/faq")).await);
        assert_eq!(admin["groups"].as_array().unwrap().len(), 1);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn testimonials_and_banners_show_when_switched_on() {
    environment();
    request::<App, _, _>(|request, ctx| async move {
        let mut owner = owner(&request, &ctx).await;
        let testimonial = |rating: i64, shown: bool| {
            json!({
                "name": "Ravi Kumar",
                "texts": { "en": { "role": "Founder, Example Co", "quote": "Clear and on time." } },
                "rating": rating,
                "shown": shown,
            })
        };
        let path = content("/testimonials");
        owner
            .post(&request, &path, testimonial(6, true))
            .await
            .refused(400, "invalid_request");
        let one = ok(owner.post(&request, &path, testimonial(5, true)).await)["pid"]
            .as_str()
            .unwrap()
            .to_owned();
        let two = ok(owner.post(&request, &path, testimonial(4, false)).await)["pid"]
            .as_str()
            .unwrap()
            .to_owned();
        let list = public(&request, "/testimonials").await;
        assert_eq!(list.as_array().unwrap().len(), 1);
        assert_eq!(list[0]["rating"], 5);
        owner
            .put(&request, &content("/testimonials/order"), json!({ "pids": [two] }))
            .await
            .refused(400, "invalid_request");
        ok(owner.put(&request, &content("/testimonials/order"), json!({ "pids": [two, one] })).await);
        let order = number(&ctx, "SELECT position::bigint FROM content_testimonials WHERE rating = 4").await;
        assert_eq!(order, 0);

        let banner = |link: &str, starts: Value, ends: Value| {
            json!({
                "texts": { "en": { "title": "New year offer", "text": "Ten percent off.", "linkLabel": "See offer" } },
                "link": link,
                "startsAt": starts,
                "endsAt": ends,
                "shown": true,
            })
        };
        let path = content("/banners");
        owner
            .post(&request, &path, banner("javascript:alert(1)", Value::Null, Value::Null))
            .await
            .refused(400, "invalid_request");
        owner
            .post(&request, &path, banner("/contact", json!("2030-01-02T00:00:00Z"), json!("2030-01-01T00:00:00Z")))
            .await
            .refused(400, "invalid_request");
        ok(owner.post(&request, &path, banner("/contact", Value::Null, json!("2020-01-01T00:00:00Z"))).await);
        ok(owner.post(&request, &path, banner("https://example.org/offer", json!("2999-01-01T00:00:00Z"), Value::Null)).await);
        let banners = public(&request, "/banners").await;
        assert_eq!(banners.as_array().unwrap().len(), 1);
        assert_eq!(banners[0]["link"], "https://example.org/offer");
        assert_eq!(banners[0]["startsAt"], "2999-01-01T00:00:00.000Z");
    })
    .await;
}

/// The deploy hook calls the stand-in saw.
#[derive(Clone, Default)]
struct Calls(Arc<Mutex<usize>>);

async fn hook(State(calls): State<Calls>) -> &'static str {
    *calls.0.lock().unwrap() += 1;
    "{}"
}

async fn stand_in() -> (String, Calls) {
    let calls = Calls::default();
    let app = Router::new()
        .route("/build", post(hook))
        .with_state(calls.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(axum::serve(listener, app).into_future());
    (format!("http://{address}/build"), calls)
}

#[tokio::test]
#[serial]
async fn publishing_asks_the_website_to_rebuild_through_the_hook() {
    environment();
    let (url, calls) = stand_in().await;
    let mut config = App::load_config(&Environment::Test).await.unwrap();
    if let Some(settings) = config.settings.as_mut() {
        settings["content_deploy_hook"] = Value::from(url.as_str());
    }
    let boot = App::boot(StartMode::ServerOnly, &Environment::Test, config)
        .await
        .unwrap();
    let server = TestServer::new(boot.router.unwrap()).unwrap();
    let ctx = boot.app_context;
    let mut owner = owner(&server, &ctx).await;
    let settings = ok(owner.get(&server, &content("/settings")).await);
    assert_eq!(settings, json!({ "deployHook": true }));
    assert!(!settings.to_string().contains("127.0.0.1"));

    let draft = ok(owner
        .post(&server, &content("/posts"), post_input("draft", false))
        .await);
    assert_eq!(draft["site"], "unchanged");
    assert_eq!(*calls.0.lock().unwrap(), 0);
    let live = ok(owner
        .post(&server, &content("/posts"), post_input("live", true))
        .await);
    assert_eq!(live["site"], "started");
    assert_eq!(*calls.0.lock().unwrap(), 1);

    let mut scheduled = post_input("later", true);
    scheduled["publishAt"] = Value::from("2999-01-01T00:00:00Z");
    ok(owner.post(&server, &content("/posts"), scheduled).await);
    assert_eq!(*calls.0.lock().unwrap(), 1);
    sql(
        &ctx,
        "UPDATE content_posts SET publish_at = now() WHERE slug = 'later'",
    )
    .await;
    let (due, update) = content::announce_due(&ctx).await.unwrap();
    assert_eq!((due, update), (1, content::SiteUpdate::Started));
    assert_eq!(*calls.0.lock().unwrap(), 2);
}

#[tokio::test]
#[serial]
async fn public_answers_carry_an_etag_and_a_matching_one_gets_304() {
    environment();
    request::<App, _, _>(|request, ctx| async move {
        let mut owner = owner(&request, &ctx).await;
        let cover = image(&request, &mut owner).await;
        let mut input = post_input("with-cover", true);
        input["cover"] = Value::from(cover.as_str());
        ok(owner.post(&request, &content("/posts"), input).await);

        for path in [
            format!("{PUBLIC}/images/{cover}"),
            format!("{PUBLIC}/posts"),
        ] {
            let first = request.get(&path).await;
            first.assert_status_ok();
            let etag = first.header("etag").to_str().unwrap().to_owned();
            let again = request
                .get(&path)
                .add_header("if-none-match", etag.as_str())
                .await;
            assert_eq!(again.status_code().as_u16(), 304, "{path}");
            assert!(again.as_bytes().is_empty());
            assert_eq!(again.header("etag").to_str().unwrap(), etag);
            let stale = request
                .get(&path)
                .add_header("if-none-match", "\"something-else\"")
                .await;
            stale.assert_status_ok();
        }
    })
    .await;
}
