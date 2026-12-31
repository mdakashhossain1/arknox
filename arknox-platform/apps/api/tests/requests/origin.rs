use std::{env, net::SocketAddr, sync::Arc};

use arknox_api::{
    initializers::rate_limit::client_address,
    origin::{guard, OriginGuard, HEADER, REFUSAL},
};
use axum::{
    body::{to_bytes, Body},
    extract::{ConnectInfo, Request},
    http::{HeaderMap, StatusCode},
    middleware::from_fn_with_state,
    routing::{get, post},
    Router,
};
use loco_rs::{
    config::{Config, WorkerMode},
    environment::Environment,
};
use serde_json::Value;
use serial_test::serial;
use tower::ServiceExt;

const SECRET: &str = "an-origin-secret-of-at-least-32-characters";
const ADDRESS: &str = "x-client-ip";

async fn seen(headers: HeaderMap, request: Request) -> String {
    let peer = request
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .copied();
    let mut extensions = axum::http::Extensions::new();
    if let Some(peer) = peer {
        extensions.insert(peer);
    }
    client_address(Some(ADDRESS), &headers, &extensions)
        .map_or_else(|| "none".to_owned(), |address| address.to_string())
}

fn app(secret: Option<&str>) -> Router {
    let origin = Arc::new(OriginGuard::new(secret, &[ADDRESS]));
    Router::new()
        .route("/api/v1/thing", get(seen))
        .route("/internal/jobs/one", post(seen))
        .route("/_health", get(seen))
        .layer(from_fn_with_state(origin, guard))
}

async fn call(
    app: &Router,
    method: &str,
    path: &str,
    headers: &[(&str, &str)],
) -> (StatusCode, String) {
    let mut request = Request::builder().method(method).uri(path);
    for (name, value) in headers {
        request = request.header(*name, *value);
    }
    let response = app
        .clone()
        .oneshot(request.body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (status, String::from_utf8(bytes.to_vec()).unwrap())
}

#[tokio::test]
async fn without_a_secret_every_request_passes_and_the_address_header_is_believed() {
    let app = app(None);
    let (status, body) = call(&app, "GET", "/api/v1/thing", &[(ADDRESS, "203.0.113.9")]).await;
    assert_eq!((status, body.as_str()), (StatusCode::OK, "203.0.113.9"));
}

#[tokio::test]
async fn a_missing_or_wrong_secret_is_refused_with_a_code() {
    let app = app(Some(SECRET));
    for headers in [
        vec![],
        vec![(HEADER, "")],
        vec![(HEADER, "wrong")],
        vec![(HEADER, "an-origin-secret-of-at-least-32-characterS")],
        vec![("x-admin-proxy-secret", SECRET)],
    ] {
        let (status, body) = call(&app, "GET", "/api/v1/thing", &headers).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{headers:?}");
        let body: Value = serde_json::from_str(&body).unwrap();
        assert_eq!(body["error"], REFUSAL);
    }
}

#[tokio::test]
async fn the_right_secret_passes_and_its_address_header_is_believed() {
    let app = app(Some(SECRET));
    let (status, body) = call(
        &app,
        "GET",
        "/api/v1/thing",
        &[(HEADER, SECRET), (ADDRESS, "203.0.113.9")],
    )
    .await;
    assert_eq!((status, body.as_str()), (StatusCode::OK, "203.0.113.9"));
}

#[tokio::test]
async fn google_and_health_routes_need_no_secret_but_never_carry_an_address_header() {
    let app = app(Some(SECRET));
    for (method, path) in [("POST", "/internal/jobs/one"), ("GET", "/_health")] {
        let (status, body) = call(&app, method, path, &[(ADDRESS, "203.0.113.9")]).await;
        assert_eq!((status, body.as_str()), (StatusCode::OK, "none"), "{path}");
    }
}

/// The queue block of `production.yaml` on top of the test configuration.
fn production_queue_config() -> Result<Config, loco_rs::Error> {
    let production = std::fs::read_to_string("config/production.yaml").unwrap();
    let test = std::fs::read_to_string("config/test.yaml").unwrap();
    let block = &production[production.find("<% if get_env(name=\"QUEUE_URL\"").unwrap()..];
    let block = &block[..block.find("<% endif %>").unwrap() + "<% endif %>".len()];
    let from = test.find("\nworkers:").unwrap();
    let to = test.find("\n# Mailer Configuration").unwrap();
    let merged = format!("{}\n{block}\n{}", &test[..from], &test[to..]);
    let folder = std::env::temp_dir().join("arknox-production-queue");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("production.yaml"), merged).unwrap();
    Config::from_folder(&Environment::Production, &folder)
}

#[tokio::test]
#[serial]
async fn production_has_no_queue_without_queue_url_and_keeps_it_with_one() {
    env::remove_var("QUEUE_URL");
    let without = production_queue_config().unwrap();
    assert!(without.queue.is_none());
    assert_eq!(without.workers.mode, WorkerMode::ForegroundBlocking);

    env::set_var("QUEUE_URL", "postgres://u:p@localhost/queue");
    let with = production_queue_config();
    env::remove_var("QUEUE_URL");
    let with = with.unwrap();
    assert!(with.queue.is_some());
    assert_eq!(with.workers.mode, WorkerMode::BackgroundQueue);
}
