//! The MCP connection for website content: tokens made in the admin, and the tools an
//! outside AI tool calls with them (`docs/specs/mcp-content.md`).

use arknox_api::{app::App, staff_access::Role};
use axum::http::HeaderMap;
use loco_rs::{prelude::*, TestServer};
use serde_json::{json, Value};
use serial_test::serial;

use super::{
    admin::support::{environment, sql, wrong_code, Browser},
    billing::support::{audits, count, fresh_code, number, ok, owner, staff, ADMIN},
    public_ids::leaks,
};

const MCP: &str = "/api/v1/mcp";
const PUBLIC: &str = "/api/v1/content";

fn admin(rest: &str) -> String {
    format!("{ADMIN}/mcp{rest}")
}

fn png() -> Vec<u8> {
    let chunk = |kind: &[u8], data: &[u8]| {
        let mut bytes = u32::try_from(data.len()).unwrap().to_be_bytes().to_vec();
        bytes.extend(kind);
        bytes.extend(data);
        bytes.extend([0, 0, 0, 0]);
        bytes
    };
    let mut header = 40_u32.to_be_bytes().to_vec();
    header.extend(30_u32.to_be_bytes());
    header.extend([8, 2, 0, 0, 0]);
    let mut bytes = b"\x89PNG\r\n\x1a\n".to_vec();
    bytes.extend(chunk(b"IHDR", &header));
    bytes.extend(chunk(b"IDAT", b"pixels"));
    bytes.extend(chunk(b"IEND", b""));
    bytes
}

fn input(scope: &str) -> Value {
    json!({
        "name": "Claude",
        "scope": scope,
        "expiresInDays": 30,
        "rateLimit": 60,
        "allowedIps": [],
    })
}

async fn issue(server: &TestServer, ctx: &AppContext, who: &mut Browser, body: Value) -> String {
    let mut body = body;
    body["code"] = Value::from(fresh_code(ctx).await);
    let made = ok(who.post(server, &admin("/tokens"), body).await);
    made["token"].as_str().unwrap().to_owned()
}

async fn token(server: &TestServer, ctx: &AppContext, who: &mut Browser, scope: &str) -> String {
    issue(server, ctx, who, input(scope)).await
}

async fn send(server: &TestServer, token: &str, body: &Value) -> (u16, Value, HeaderMap) {
    let response = server
        .post(MCP)
        .add_header("authorization", format!("Bearer {token}"))
        .json(body)
        .await;
    let text = response.text();
    (
        response.status_code().as_u16(),
        serde_json::from_str(&text).unwrap_or(Value::Null),
        response.headers().clone(),
    )
}

fn rpc(method: &str, params: &Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params })
}

/// The structured result of a tool call and whether it failed.
async fn tool(server: &TestServer, token: &str, name: &str, arguments: Value) -> (Value, bool) {
    let (status, body, _) = send(
        server,
        token,
        &rpc(
            "tools/call",
            &json!({ "name": name, "arguments": arguments }),
        ),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let result = &body["result"];
    let value = result["structuredContent"].clone();
    assert_eq!(leaks(&value), Vec::<String>::new(), "in {value}");
    (value, result["isError"].as_bool().unwrap())
}

async fn good(server: &TestServer, token: &str, name: &str, arguments: Value) -> Value {
    let (value, failed) = tool(server, token, name, arguments).await;
    assert!(!failed, "{name}: {value}");
    value
}

async fn refused(server: &TestServer, token: &str, name: &str, arguments: Value, code: &str) {
    let (value, failed) = tool(server, token, name, arguments).await;
    assert!(failed, "{name}: {value}");
    assert_eq!(value["error"], code, "{name}");
}

async fn public_total(server: &TestServer) -> i64 {
    let body: Value = server.get(&format!("{PUBLIC}/posts")).await.json();
    body["total"].as_i64().unwrap()
}

fn post(slug: &str) -> Value {
    json!({
        "slug": slug,
        "texts": { "en": {
            "title": "Why our API is fast",
            "excerpt": "A short look.",
            "body": "<p onclick=\"steal()\">Hello <strong>world</strong><script>alert(1)</script></p>",
        } },
        "tags": ["Rust", "rust"],
    })
}

#[tokio::test]
#[serial]
async fn only_content_staff_make_tokens_and_only_with_a_fresh_code() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut finance = staff(&server, &ctx, "finance@example.org", Role::Finance).await;
        finance
            .get(&server, &admin("/overview"))
            .await
            .refused(404, "not_found");
        let mut body = input("read");
        body["code"] = Value::from(fresh_code(&ctx).await);
        finance
            .post(&server, &admin("/tokens"), body.clone())
            .await
            .refused(404, "not_found");

        let mut support = staff(&server, &ctx, "support@example.org", Role::Support).await;
        body["code"] = Value::from(wrong_code());
        support
            .post(&server, &admin("/tokens"), body.clone())
            .await
            .refused(400, "invalid_code");
        for bad in [
            json!({ "scope": "admin" }),
            json!({ "expiresInDays": 0 }),
            json!({ "expiresInDays": 366 }),
            json!({ "rateLimit": 601 }),
            json!({ "name": " " }),
            json!({ "allowedIps": ["not an address"] }),
        ] {
            let mut sent = input("read");
            sent["code"] = Value::from(fresh_code(&ctx).await);
            sent.as_object_mut()
                .unwrap()
                .extend(bad.as_object().unwrap().clone());
            support
                .post(&server, &admin("/tokens"), sent)
                .await
                .refused(400, "invalid_request");
        }
        assert_eq!(count(&ctx, "mcp_tokens").await, 0);

        let secret = token(&server, &ctx, &mut support, "draft").await;
        assert!(secret.starts_with("mcp_"));
        assert_eq!(
            number(
                &ctx,
                &format!("SELECT count(*) FROM mcp_tokens WHERE token_hash = '{secret}'")
            )
            .await,
            0
        );
        assert_eq!(audits(&ctx, "mcp_token_created").await, 1);

        let overview = ok(support.get(&server, &admin("/overview")).await);
        assert_eq!(overview["tokens"].as_array().unwrap().len(), 1);
        assert_eq!(overview["tokens"][0]["scope"], "draft");
        assert_eq!(overview["tokens"][0]["status"], "live");
        assert!(overview["serverUrl"]
            .as_str()
            .unwrap()
            .ends_with("/api/v1/mcp"));
        assert!(!overview.to_string().contains(&secret));
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_call_without_a_live_token_is_refused() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let live = token(&server, &ctx, &mut owner, "read").await;
        let ping = rpc("ping", &json!({}));

        let anonymous = server.post(MCP).json(&ping).await;
        assert_eq!(anonymous.status_code().as_u16(), 401);
        assert_eq!(anonymous.json::<Value>()["error"], "invalid_token");
        assert_eq!(
            anonymous.header("www-authenticate").to_str().unwrap(),
            "Bearer"
        );
        for wrong in ["mcp_nothing", "ak_notmcp", "Basic abc"] {
            let (status, body, _) = send(&server, wrong, &ping).await;
            assert_eq!(
                (status, body["error"].as_str()),
                (401, Some("invalid_token"))
            );
        }
        assert!(audits(&ctx, "mcp_denied").await >= 4);

        let from_a_page = server
            .post(MCP)
            .add_header("authorization", format!("Bearer {live}"))
            .add_header("origin", "https://evil.example")
            .json(&ping)
            .await;
        assert_eq!(from_a_page.status_code().as_u16(), 403);
        for method in [server.get(MCP), server.delete(MCP)] {
            assert_eq!(method.await.status_code().as_u16(), 405);
        }

        assert_eq!(send(&server, &live, &ping).await.0, 200);

        sql(
            &ctx,
            "UPDATE mcp_tokens SET expires_at = now() - interval '1 minute'",
        )
        .await;
        assert_eq!(send(&server, &live, &ping).await.0, 401);
        sql(
            &ctx,
            "UPDATE mcp_tokens SET expires_at = now() + interval '1 day'",
        )
        .await;
        assert_eq!(send(&server, &live, &ping).await.0, 200);

        sql(&ctx, "UPDATE staff SET role = 'finance'").await;
        assert_eq!(send(&server, &live, &ping).await.0, 401);
        sql(&ctx, "UPDATE staff SET role = 'owner', disabled_at = now()").await;
        assert_eq!(send(&server, &live, &ping).await.0, 401);
        sql(&ctx, "UPDATE staff SET disabled_at = NULL").await;
        assert_eq!(send(&server, &live, &ping).await.0, 200);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn an_address_list_limits_where_a_token_may_be_used() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let mut body = input("read");
        body["allowedIps"] = json!(["203.0.113.9", "203.0.113.9"]);
        let limited = issue(&server, &ctx, &mut owner, body).await;
        let ping = rpc("ping", &json!({}));
        let (status, body, _) = send(&server, &limited, &ping).await;
        assert_eq!(
            (status, body["error"].as_str()),
            (403, Some("ip_not_allowed"))
        );
        let from_there = server
            .post(MCP)
            .add_header("authorization", format!("Bearer {limited}"))
            .add_header("x-test-client-ip", "203.0.113.9")
            .json(&ping)
            .await;
        assert_eq!(from_there.status_code().as_u16(), 200);
        let overview = ok(owner.get(&server, &admin("/overview")).await);
        assert_eq!(overview["tokens"][0]["allowedIps"], json!(["203.0.113.9"]));
        assert_eq!(overview["tokens"][0]["lastUsedIp"], "203.0.113.9");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn the_protocol_answers_and_lists_the_tools_a_scope_allows() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let read = token(&server, &ctx, &mut owner, "read").await;
        let draft = token(&server, &ctx, &mut owner, "draft").await;
        let publish = token(&server, &ctx, &mut owner, "publish").await;

        let (_, body, _) = send(
            &server,
            &read,
            &rpc("initialize", &json!({ "protocolVersion": "2025-06-18" })),
        )
        .await;
        assert_eq!(body["result"]["protocolVersion"], "2025-06-18");
        assert_eq!(body["result"]["serverInfo"]["name"], "arknox-content");
        let (_, body, _) = send(
            &server,
            &read,
            &rpc("initialize", &json!({ "protocolVersion": "1999-01-01" })),
        )
        .await;
        assert_eq!(body["result"]["protocolVersion"], "2025-11-25");

        let (status, _, _) = send(
            &server,
            &read,
            &json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
        )
        .await;
        assert_eq!(status, 202);
        let (status, body, _) = send(&server, &read, &rpc("nothing/here", &json!({}))).await;
        assert_eq!(
            (status, body["error"]["code"].as_i64()),
            (200, Some(-32601))
        );
        let response = server
            .post(MCP)
            .add_header("authorization", format!("Bearer {read}"))
            .text("not json")
            .await;
        assert_eq!(response.status_code().as_u16(), 400);
        assert_eq!(response.json::<Value>()["error"]["code"], -32700);
        let (status, _, _) = send(&server, &read, &json!([rpc("ping", &json!({}))])).await;
        assert_eq!(status, 400);

        let names = |body: &Value| -> Vec<String> {
            body["result"]["tools"]
                .as_array()
                .unwrap()
                .iter()
                .map(|tool| tool["name"].as_str().unwrap().to_owned())
                .collect()
        };
        let (_, listed, _) = send(&server, &read, &rpc("tools/list", &json!({}))).await;
        let read_tools = names(&listed);
        let (_, listed, _) = send(&server, &draft, &rpc("tools/list", &json!({}))).await;
        let draft_tools = names(&listed);
        let (_, listed, _) = send(&server, &publish, &rpc("tools/list", &json!({}))).await;
        let publish_tools = names(&listed);
        assert_eq!(
            (read_tools.len(), draft_tools.len(), publish_tools.len()),
            (6, 12, 15)
        );
        assert!(read_tools.contains(&"content_guidelines".to_owned()));
        assert!(!read_tools.contains(&"create_draft_post".to_owned()));
        assert!(draft_tools.contains(&"upload_image".to_owned()));
        assert!(!draft_tools.contains(&"publish_post".to_owned()));
        assert!(publish_tools.contains(&"publish_post".to_owned()));
        assert_eq!(
            listed["result"]["tools"][0]["inputSchema"]["type"],
            "object"
        );

        let guide = good(&server, &read, "content_guidelines", json!({})).await;
        assert_eq!(guide["post"]["seoTitle"]["max"], 70);
        assert!(guide["post"]["body"]["tags"]
            .as_array()
            .unwrap()
            .contains(&json!("h2")));
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_token_cannot_use_a_tool_above_its_scope() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let read = token(&server, &ctx, &mut owner, "read").await;
        let draft = token(&server, &ctx, &mut owner, "draft").await;

        refused(
            &server,
            &read,
            "create_draft_post",
            post("a"),
            "scope_required",
        )
        .await;
        refused(
            &server,
            &draft,
            "publish_post",
            json!({ "pid": uuid::Uuid::new_v4() }),
            "scope_required",
        )
        .await;
        refused(
            &server,
            &draft,
            "refresh_sitemap",
            json!({}),
            "scope_required",
        )
        .await;
        refused(&server, &draft, "no_such_tool", json!({}), "unknown_tool").await;
        assert_eq!(count(&ctx, "content_posts").await, 0);

        let group = good(
            &server,
            &draft,
            "create_faq_group",
            json!({ "texts": { "en": { "name": "Pricing" } } }),
        )
        .await;
        let faq = json!({
            "group": group["pid"],
            "texts": { "en": { "question": "Is it free?", "answer": "No." } },
        });
        refused(
            &server,
            &draft,
            "create_faq",
            json!({ "group": faq["group"], "texts": faq["texts"], "shown": true }),
            "scope_required",
        )
        .await;
        let hidden = good(&server, &draft, "create_faq", faq).await;
        assert_eq!(hidden["shown"], false);
        let listed = good(&server, &read, "list_faq", json!({})).await;
        assert_eq!(
            listed["groups"][0]["items"][0]["texts"]["en"]["question"],
            "Is it free?"
        );
        let public: Value = server.get(&format!("{PUBLIC}/faq")).await.json();
        assert!(!public.to_string().contains("Is it free?"));
    })
    .await;
}

#[tokio::test]
#[serial]
async fn drafts_stay_private_until_a_publish_token_publishes_them() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let draft = token(&server, &ctx, &mut owner, "draft").await;
        let publish = token(&server, &ctx, &mut owner, "publish").await;

        let made = good(&server, &draft, "create_draft_post", post("")).await;
        assert_eq!((made["slug"].as_str(), made["status"].as_str()), (Some("why-our-api-is-fast"), Some("draft")));
        let pid = made["pid"].as_str().unwrap().to_owned();
        refused(&server, &draft, "create_draft_post", post("why-our-api-is-fast"), "slug_taken").await;
        refused(&server, &draft, "create_draft_post", json!({ "texts": { "hi": { "title": "x", "body": "<p>x</p>" } } }), "invalid_request").await;
        refused(&server, &draft, "create_draft_post", json!({ "texts": post("")["texts"], "published": true }), "invalid_request").await;

        let seen = good(&server, &draft, "get_content", json!({ "pid": pid })).await;
        assert_eq!(seen["texts"]["en"]["body"], "<p>Hello <strong>world</strong></p>");
        assert_eq!(seen["tags"], json!(["Rust"]));
        assert_eq!(seen["status"], "draft");
        assert_eq!(public_total(&server).await, 0);

        refused(&server, &publish, "publish_post", json!({ "pid": pid }), "seo_missing").await;
        let updated = good(
            &server,
            &draft,
            "update_draft_post",
            json!({ "pid": pid, "texts": { "en": { "excerpt": "Changed." } } }),
        )
        .await;
        assert_eq!(updated["status"], "draft");
        let seen = good(&server, &draft, "get_content", json!({ "pid": pid })).await;
        assert_eq!(seen["texts"]["en"]["excerpt"], "Changed.");
        assert_eq!(seen["texts"]["en"]["title"], "Why our API is fast");
        refused(&server, &draft, "update_draft_post", json!({ "pid": pid, "nothing": 1 }), "invalid_request").await;
        refused(&server, &draft, "set_seo_fields", json!({ "pid": pid, "language": "en" }), "invalid_request").await;
        refused(&server, &draft, "set_seo_fields", json!({ "pid": pid, "language": "hi", "seoTitle": "x" }), "language_missing").await;
        refused(
            &server,
            &draft,
            "set_seo_fields",
            json!({ "pid": pid, "language": "en", "seoTitle": "x".repeat(71) }),
            "invalid_request",
        )
        .await;
        good(
            &server,
            &draft,
            "set_seo_fields",
            json!({ "pid": pid, "language": "en", "seoTitle": "Fast Rust APIs", "seoDescription": "Why our API is fast." }),
        )
        .await;
        assert_eq!(public_total(&server).await, 0);

        let listed = good(&server, &draft, "list_content", json!({ "status": "draft" })).await;
        assert_eq!(listed["total"], 1);
        assert_eq!(good(&server, &draft, "list_content", json!({ "status": "published" })).await["total"], 0);
        assert_eq!(good(&server, &draft, "list_content", json!({ "q": "FAST" })).await["total"], 1);
        refused(&server, &draft, "get_content", json!({ "pid": uuid::Uuid::new_v4() }), "not_found").await;

        let live = good(&server, &publish, "publish_post", json!({ "pid": pid })).await;
        assert_eq!((live["status"].as_str(), live["site"].as_str()), (Some("published"), Some("next_build")));
        assert_eq!(public_total(&server).await, 1);
        assert_eq!(audits(&ctx, "content_published").await, 1);

        refused(&server, &publish, "publish_post", json!({ "pid": pid }), "already_published").await;
        refused(&server, &draft, "update_draft_post", json!({ "pid": pid, "author": "Someone" }), "not_a_draft").await;
        refused(&server, &draft, "set_seo_fields", json!({ "pid": pid, "language": "en", "seoTitle": "Changed" }), "scope_required").await;
        let changed = good(&server, &publish, "set_seo_fields", json!({ "pid": pid, "language": "en", "seoTitle": "Changed" })).await;
        assert_eq!(changed["status"], "published");
        assert_eq!(changed["site"], "next_build");

        let sitemap = good(&server, &draft, "get_sitemap_status", json!({})).await;
        assert_eq!(sitemap["publishedPosts"], 1);
        let paths: Vec<&str> = sitemap["addresses"].as_array().unwrap().iter().map(|a| a["path"].as_str().unwrap()).collect();
        assert!(paths.contains(&"/blog/post/why-our-api-is-fast") && paths.contains(&"/blog"));

        let back = good(&server, &publish, "unpublish_post", json!({ "pid": pid })).await;
        assert_eq!(back["status"], "draft");
        assert_eq!(public_total(&server).await, 0);
        assert_eq!(audits(&ctx, "content_unpublished").await, 1);
        refused(&server, &publish, "unpublish_post", json!({ "pid": pid }), "not_published").await;

        let later = good(&server, &publish, "publish_post", json!({ "pid": pid, "publishAt": "2999-01-01T00:00:00Z" })).await;
        assert_eq!((later["status"].as_str(), later["site"].as_str()), (Some("scheduled"), None));
        assert_eq!(public_total(&server).await, 0);
        assert_eq!(count(&ctx, "content_posts").await, 1);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn every_call_is_recorded_and_the_rate_limit_stops_a_busy_token() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let mut body = input("draft");
        body["rateLimit"] = Value::from(4);
        let busy = issue(&server, &ctx, &mut owner, body).await;

        good(&server, &busy, "content_guidelines", json!({})).await;
        good(&server, &busy, "create_draft_post", post("")).await;
        refused(
            &server,
            &busy,
            "publish_post",
            json!({ "pid": uuid::Uuid::new_v4() }),
            "scope_required",
        )
        .await;
        refused(
            &server,
            &busy,
            "get_content",
            json!({ "pid": uuid::Uuid::new_v4() }),
            "not_found",
        )
        .await;

        let (status, body, headers) = send(
            &server,
            &busy,
            &rpc(
                "tools/call",
                &json!({ "name": "content_guidelines", "arguments": {} }),
            ),
        )
        .await;
        assert_eq!(
            (status, body["error"].as_str()),
            (429, Some("rate_limited"))
        );
        assert_eq!(headers["retry-after"], "60");
        assert_eq!(send(&server, &busy, &rpc("ping", &json!({}))).await.0, 200);

        assert_eq!(count(&ctx, "mcp_calls").await, 5);
        assert_eq!(audits(&ctx, "mcp_call").await, 5);
        assert_eq!(
            number(&ctx, "SELECT count(*) FROM mcp_calls WHERE outcome = 'ok'").await,
            2
        );
        assert_eq!(
            number(
                &ctx,
                "SELECT count(*) FROM audit_logs WHERE action = 'mcp_call' AND actor_name <> ''"
            )
            .await,
            5
        );

        let overview = ok(owner.get(&server, &admin("/overview")).await);
        let calls = overview["calls"].as_array().unwrap();
        assert_eq!(calls.len(), 5);
        assert_eq!(calls[0]["outcome"], "rate_limited");
        assert_eq!(calls[0]["token"]["name"], "Claude");
        assert!(overview["tokens"][0]["lastUsedAt"].is_string());
    })
    .await;
}

#[tokio::test]
#[serial]
async fn images_are_uploaded_listed_and_checked() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        use base64::{engine::general_purpose::STANDARD, Engine};

        let mut owner = owner(&server, &ctx).await;
        let draft = token(&server, &ctx, &mut owner, "draft").await;
        let read = token(&server, &ctx, &mut owner, "read").await;

        let sent = good(
            &server,
            &draft,
            "upload_image",
            json!({ "filename": "cover.png", "data": STANDARD.encode(png()) }),
        )
        .await;
        assert_eq!(sent["contentType"], "image/png");
        let listed = good(&server, &read, "list_media", json!({})).await;
        assert_eq!(listed["items"][0]["pid"], sent["pid"]);
        refused(
            &server,
            &draft,
            "upload_image",
            json!({ "filename": "a.png", "data": STANDARD.encode(b"plain text") }),
            "file_type",
        )
        .await;
        refused(
            &server,
            &draft,
            "upload_image",
            json!({ "filename": "a.png", "data": "***" }),
            "invalid_request",
        )
        .await;
        refused(
            &server,
            &draft,
            "upload_image",
            json!({ "filename": "a.png", "data": "A".repeat(8_000_000) }),
            "file_too_large",
        )
        .await;
        refused(
            &server,
            &read,
            "upload_image",
            json!({ "filename": "a.png", "data": STANDARD.encode(png()) }),
            "scope_required",
        )
        .await;

        let made = good(
            &server,
            &draft,
            "create_draft_post",
            json!({ "texts": post("")["texts"], "cover": sent["pid"] }),
        )
        .await;
        let seen = good(&server, &read, "get_content", json!({ "pid": made["pid"] })).await;
        assert_eq!(seen["cover"], sent["pid"]);
        refused(
            &server,
            &draft,
            "create_draft_post",
            json!({ "slug": "x", "texts": post("")["texts"], "cover": uuid::Uuid::new_v4() }),
            "invalid_request",
        )
        .await;
    })
    .await;
}

#[tokio::test]
#[serial]
async fn the_sitemap_refresh_asks_for_a_rebuild_at_most_every_five_minutes() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let publish = token(&server, &ctx, &mut owner, "publish").await;
        let status = good(&server, &publish, "get_sitemap_status", json!({})).await;
        assert_eq!(
            (
                status["publishedPosts"].as_i64(),
                status["rebuildAvailable"].as_bool()
            ),
            (Some(0), Some(false))
        );
        let first = good(&server, &publish, "refresh_sitemap", json!({})).await;
        assert_eq!(first["site"], "next_build");
        refused(&server, &publish, "refresh_sitemap", json!({}), "too_soon").await;
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_token_is_revoked_by_its_owner_or_an_owner_and_stops_at_once() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let mut support = staff(&server, &ctx, "support@example.org", Role::Support).await;
        let mut other = staff(&server, &ctx, "second@example.org", Role::Support).await;
        let made = token(&server, &ctx, &mut support, "read").await;
        let overview = ok(support.get(&server, &admin("/overview")).await);
        let pid = overview["tokens"][0]["pid"].as_str().unwrap().to_owned();
        assert_eq!(overview["tokens"][0]["mine"], true);

        other
            .delete(&server, &admin(&format!("/tokens/{pid}")))
            .await
            .refused(404, "not_found");
        support
            .delete(&server, &admin("/tokens/not-a-pid"))
            .await
            .refused(404, "not_found");
        assert_eq!(send(&server, &made, &rpc("ping", &json!({}))).await.0, 200);

        ok(support
            .delete(&server, &admin(&format!("/tokens/{pid}")))
            .await);
        assert_eq!(send(&server, &made, &rpc("ping", &json!({}))).await.0, 401);
        support
            .delete(&server, &admin(&format!("/tokens/{pid}")))
            .await
            .refused(409, "already_revoked");
        assert_eq!(audits(&ctx, "mcp_token_revoked").await, 1);
        let listed = ok(owner.get(&server, &admin("/overview")).await);
        assert_eq!(listed["tokens"][0]["status"], "revoked");
        assert_eq!(listed["tokens"][0]["mine"], false);

        let second = token(&server, &ctx, &mut support, "read").await;
        let listed = ok(owner.get(&server, &admin("/overview")).await);
        let newest = listed["tokens"][0]["pid"].as_str().unwrap();
        ok(owner
            .delete(&server, &admin(&format!("/tokens/{newest}")))
            .await);
        assert_eq!(
            send(&server, &second, &rpc("ping", &json!({}))).await.0,
            401
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn at_most_ten_tokens_are_live() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        for _ in 0..10 {
            token(&server, &ctx, &mut owner, "read").await;
        }
        let mut body = input("read");
        body["code"] = Value::from(fresh_code(&ctx).await);
        owner
            .post(&server, &admin("/tokens"), body)
            .await
            .refused(409, "too_many_tokens");
    })
    .await;
}
