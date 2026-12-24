use std::sync::Arc;

use arknox_api::{activity::archives, models::staff};
use loco_rs::{
    app::AppContext,
    storage::{drivers::null, Storage},
    Result, TestServer,
};
use sea_orm::{ConnectionTrait, Statement};
use serde_json::{json, Value};

use crate::requests::{
    admin::support::{next_ip, password_step, sql, Browser, PROXY_HEADER, PROXY_SECRET},
    billing::support::{admin, fresh_code, ok},
    prepare_data::PASSWORD,
};

pub const CLIENT: &str = "client@example.org";
pub const CHROME: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 \
                          (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";
pub const IPHONE: &str = "Mozilla/5.0 (iPhone; CPU iPhone OS 18_1 like Mac OS X) \
                          AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.1 Safari/604.1";

/// A browser that keeps its device cookie and says where it is.
#[derive(Default)]
pub struct Visitor {
    pub country: Option<&'static str>,
    pub agent: Option<&'static str>,
    pub device: Option<cookie::Cookie<'static>>,
}

impl Visitor {
    pub const fn new(country: &'static str, agent: &'static str) -> Self {
        Self {
            country: Some(country),
            agent: Some(agent),
            device: None,
        }
    }

    /// Signs a client in. The answered browser holds the session.
    pub async fn sign_in(&mut self, server: &TestServer, email: &str) -> Browser {
        let body = json!({ "email": email, "password": PASSWORD });
        self.send(server, "/api/v1/auth/login", body, &Browser::default())
            .await
    }

    /// Signs staff in, with an authenticator code.
    pub async fn staff_sign_in(
        &mut self,
        server: &TestServer,
        ctx: &AppContext,
        email: &str,
    ) -> Browser {
        let half = password_step(server, email).await;
        let body = json!({ "code": fresh_code(ctx).await });
        self.send(server, &admin("auth/verify"), body, &half).await
    }

    async fn send(
        &mut self,
        server: &TestServer,
        path: &str,
        body: Value,
        browser: &Browser,
    ) -> Browser {
        let mut request = server
            .post(path)
            .add_header(PROXY_HEADER, PROXY_SECRET)
            .add_header("x-test-client-ip", next_ip())
            .json(&body);
        if let Some(country) = self.country {
            request = request.add_header("x-test-client-country", country);
        }
        if let Some(agent) = self.agent {
            request = request.add_header("user-agent", agent);
        }
        for cookie in [&browser.cookie, &self.device].into_iter().flatten() {
            request = request.add_cookie(cookie.clone());
        }
        let response = request.await;
        response.assert_status_ok();
        if let Some(device) = response.maybe_cookie("arknox_device") {
            self.device = Some(device);
        }
        Browser {
            cookie: response.maybe_cookie("arknox_session"),
        }
    }
}

/// The same application with a storage that refuses everything.
pub fn broken(ctx: &AppContext) -> AppContext {
    let mut ctx = ctx.clone();
    ctx.storage = Arc::new(Storage::single(null::new()));
    ctx
}

/// Runs the archive job of a month. Boxed, or every test would carry its size.
pub async fn archive(ctx: &AppContext, month: &str) -> Result<()> {
    Box::pin(archives::archive(ctx, month, None)).await
}

/// One text, such as a column of a single row.
pub async fn text(ctx: &AppContext, sql: &str) -> String {
    ctx.db
        .query_one_raw(Statement::from_string(ctx.db.get_database_backend(), sql))
        .await
        .unwrap_or_else(|error| panic!("{sql}: {error}"))
        .unwrap_or_else(|| panic!("no row: {sql}"))
        .try_get_by_index::<Option<String>>(0)
        .unwrap()
        .unwrap_or_default()
}

/// The rows of one event as `count subject-or-dash`, oldest first.
pub async fn written(ctx: &AppContext, event: &str) -> Vec<String> {
    let rows = ctx
        .db
        .query_all_raw(Statement::from_string(
            ctx.db.get_database_backend(),
            format!(
                "SELECT count || ' ' || coalesce(subject_pid::text, '-') FROM activity_events \
                 WHERE event = '{event}' ORDER BY id"
            ),
        ))
        .await
        .unwrap();
    rows.iter()
        .map(|row| row.try_get_by_index(0).unwrap())
        .collect()
}

pub async fn clear(ctx: &AppContext) {
    sql(ctx, "TRUNCATE activity_events").await;
}

/// `rows` rows of one unknown person, spread over the month that began `ago` months back.
/// Answers the month's name.
pub async fn old_month(ctx: &AppContext, ago: i32, rows: i32) -> String {
    let start = format!(
        "(date_trunc('month', now() AT TIME ZONE 'UTC') - interval '{ago} months') \
         AT TIME ZONE 'UTC'"
    );
    sql(
        ctx,
        &format!(
            "INSERT INTO activity_events (created_at, last_at, event, actor_kind, actor_pid, \
             subject_pid, network, country, device) \
             SELECT {start} + n * interval '1 minute', {start} + n * interval '1 minute', \
             'client_data_viewed', 'staff', gen_random_uuid(), gen_random_uuid(), \
             '203.0.113.0/24', 'IN', 'chrome/windows' FROM generate_series(0, {rows} - 1) AS n"
        ),
    )
    .await;
    text(
        ctx,
        &format!("SELECT to_char({start} AT TIME ZONE 'UTC', 'YYYY-MM')"),
    )
    .await
}

pub async fn months(server: &TestServer, browser: &mut Browser) -> Vec<Value> {
    ok(browser.get(server, &admin("activity/months")).await)["items"]
        .as_array()
        .unwrap()
        .clone()
}

pub async fn month(server: &TestServer, browser: &mut Browser, name: &str) -> Value {
    months(server, browser)
        .await
        .into_iter()
        .find(|item| item["month"] == name)
        .unwrap_or_else(|| panic!("{name} is not listed"))
}

pub async fn owner_row(ctx: &AppContext) -> staff::Model {
    staff::Model::find_by_email(&ctx.db, "owner@example.org")
        .await
        .unwrap()
        .unwrap()
}
