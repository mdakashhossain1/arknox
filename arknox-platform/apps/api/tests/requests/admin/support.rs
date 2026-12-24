use axum::http::HeaderMap;
use serde_json::from_str;
use std::env;
use std::sync::{
    atomic::{AtomicU32, Ordering},
    Once,
};
use std::time::Duration;
use tokio::time::sleep;

use arknox_api::{
    models::{staff, staff_backup_codes, staff_sessions},
    secrets::Keyring,
    staff_access::Role,
};
use axum_test::{multipart::MultipartForm, TestRequest};
use base64::{engine::general_purpose::STANDARD, Engine};
use chrono::Utc;
use cookie::Cookie;
use loco_rs::{app::AppContext, hash, TestServer};
use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ColumnTrait, ConnectionTrait, EntityTrait, QueryFilter,
};
use serde_json::{json, Value};
use totp_rs::{Algorithm, Builder, Totp};
use uuid::Uuid;

pub const PROXY_SECRET: &str = "test-only-admin-proxy-secret-for-admin-routes";
pub const PROXY_HEADER: &str = "x-admin-proxy-secret";
pub const PASSWORD: &str = "violet-otter-paints-83-harbours";
pub const OWNER: &str = "owner@example.org";
const TOTP_SECRET: &[u8] = b"12345678901234567890";
const KEY: [u8; 32] = [11; 32];

/// Must run before the app boots, because the configuration reads these.
pub fn environment() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        env::set_var("ADMIN_PROXY_SECRET", PROXY_SECRET);
        env::set_var("STAFF_SECRET_KEY", STANDARD.encode(KEY));
        env::set_var("STAFF_SECRET_KEY_ID", "test");
        env::set_var("FAKE_TECTONIC", env!("CARGO_BIN_EXE_fake-tectonic"));
    });
}

pub fn ring() -> Keyring {
    Keyring::new("test", &STANDARD.encode(KEY), None).unwrap()
}

pub fn next_ip() -> String {
    static NEXT: AtomicU32 = AtomicU32::new(1);
    let [_, b, c, d] = NEXT.fetch_add(1, Ordering::Relaxed).to_be_bytes();
    format!("10.{b}.{c}.{d}")
}

pub struct Answer {
    pub status: u16,
    pub body: Value,
    pub headers: HeaderMap,
}

impl Answer {
    #[track_caller]
    pub fn ok(self) -> Value {
        assert_eq!(self.status, 200, "{}", self.body);
        self.body
    }

    #[track_caller]
    pub fn refused(&self, status: u16, code: &str) {
        assert_eq!(
            (self.status, self.body["error"].as_str()),
            (status, Some(code)),
            "{}",
            self.body
        );
    }
}

#[derive(Clone, Default)]
pub struct Browser {
    pub cookie: Option<Cookie<'static>>,
}

impl Browser {
    pub async fn get(&mut self, server: &TestServer, path: &str) -> Answer {
        self.send(server.get(path)).await
    }

    pub async fn post(&mut self, server: &TestServer, path: &str, body: Value) -> Answer {
        self.send(server.post(path).json(&body)).await
    }

    pub async fn patch(&mut self, server: &TestServer, path: &str, body: Value) -> Answer {
        self.send(server.patch(path).json(&body)).await
    }

    pub async fn put(&mut self, server: &TestServer, path: &str, body: Value) -> Answer {
        self.send(server.put(path).json(&body)).await
    }

    pub async fn delete(&mut self, server: &TestServer, path: &str) -> Answer {
        self.send(server.delete(path)).await
    }

    /// A `POST` that carries an `Idempotency-Key`.
    pub async fn post_once(
        &mut self,
        server: &TestServer,
        path: &str,
        key: Uuid,
        body: Value,
    ) -> Answer {
        let request = server
            .post(path)
            .add_header("idempotency-key", key.to_string())
            .json(&body);
        self.send(request).await
    }

    /// A multipart form, sent with `PUT` when `put` is true and with `POST` otherwise.
    pub async fn form(
        &mut self,
        server: &TestServer,
        put: bool,
        path: &str,
        form: MultipartForm,
    ) -> Answer {
        let request = if put {
            server.put(path)
        } else {
            server.post(path)
        };
        self.send(request.multipart(form)).await
    }

    /// A multipart `POST` that carries an `Idempotency-Key`.
    pub async fn form_once(
        &mut self,
        server: &TestServer,
        path: &str,
        key: Uuid,
        form: MultipartForm,
    ) -> Answer {
        let request = server
            .post(path)
            .add_header("idempotency-key", key.to_string())
            .multipart(form);
        self.send(request).await
    }

    /// The raw answer, for downloads.
    pub async fn download(&self, server: &TestServer, path: &str) -> (u16, HeaderMap, Vec<u8>) {
        let mut request = server
            .get(path)
            .add_header(PROXY_HEADER, PROXY_SECRET)
            .add_header("x-test-client-ip", next_ip().as_str());
        if let Some(cookie) = &self.cookie {
            request = request.add_cookie(cookie.clone());
        }
        let response = request.await;
        (
            response.status_code().as_u16(),
            response.headers().clone(),
            response.as_bytes().to_vec(),
        )
    }

    async fn send(&mut self, request: TestRequest) -> Answer {
        let ip = next_ip();
        let mut request = request
            .add_header(PROXY_HEADER, PROXY_SECRET)
            .add_header("x-test-client-ip", ip.as_str());
        if let Some(cookie) = &self.cookie {
            request = request.add_cookie(cookie.clone());
        }
        let response = request.await;
        if let Some(cookie) = response.maybe_cookie("arknox_session") {
            self.cookie = Some(cookie).filter(|cookie| !cookie.value().is_empty());
        }
        Answer {
            status: response.status_code().as_u16(),
            body: from_str(&response.text()).unwrap_or(Value::Null),
            headers: response.headers().clone(),
        }
    }
}

/// An active staff member with a password and a confirmed authenticator.
pub async fn seed(ctx: &AppContext, email: &str, role: Role) -> staff::Model {
    let pid = Uuid::new_v4();
    let now = Utc::now().into();
    staff::ActiveModel {
        pid: Set(pid),
        email: Set(email.to_owned()),
        name: Set("Test Person".to_owned()),
        role: Set(role.as_str().to_owned()),
        password_hash: Set(Some(hash::hash_password(PASSWORD).unwrap())),
        password_changed_at: Set(Some(now)),
        totp_secret: Set(Some(
            ring().encrypt(TOTP_SECRET, &staff::secret_context(pid, "totp_secret")),
        )),
        totp_confirmed_at: Set(Some(now)),
        invited_at: Set(now),
        activated_at: Set(Some(now)),
        ..Default::default()
    }
    .insert(&ctx.db)
    .await
    .unwrap()
}

pub async fn reload(ctx: &AppContext, person: &staff::Model) -> staff::Model {
    staff::Entity::find_by_id(person.id)
        .one(&ctx.db)
        .await
        .unwrap()
        .unwrap()
}

pub async fn sql(ctx: &AppContext, statement: &str) {
    ctx.db.execute_unprepared(statement).await.unwrap();
}

pub async fn sessions_of(ctx: &AppContext, person: &staff::Model) -> Vec<staff_sessions::Model> {
    staff_sessions::Entity::find()
        .filter(staff_sessions::Column::StaffId.eq(person.id))
        .all(&ctx.db)
        .await
        .unwrap()
}

pub async fn backup_codes_of(
    ctx: &AppContext,
    person: &staff::Model,
) -> Vec<staff_backup_codes::Model> {
    staff_backup_codes::Entity::find()
        .filter(staff_backup_codes::Column::StaffId.eq(person.id))
        .all(&ctx.db)
        .await
        .unwrap()
}

pub fn totp(secret: &[u8]) -> Totp {
    Builder::new()
        .with_algorithm(Algorithm::SHA1)
        .with_digits(6)
        .with_step_duration(30)
        .with_secret(secret.to_vec())
        .with_account_name("test")
        .build()
        .unwrap()
}

/// Waits out the last seconds of a step, so a code cannot age while it is being sent.
pub async fn settle_step() {
    let left = 30 - Utc::now().timestamp().rem_euclid(30);
    if left < 4 {
        sleep(Duration::from_secs(left.unsigned_abs())).await;
    }
}

pub fn code_at(secret: &[u8], steps_from_now: i64) -> String {
    let time = Utc::now().timestamp() + steps_from_now * 30;
    totp(secret).generate(time.unsigned_abs()).to_string()
}

pub async fn code(steps_from_now: i64) -> String {
    settle_step().await;
    code_at(TOTP_SECRET, steps_from_now)
}

/// A six digit code that is not valid for this step or its neighbours.
pub fn wrong_code() -> String {
    let near: Vec<String> = (-2..=2).map(|step| code_at(TOTP_SECRET, step)).collect();
    (0..1_000_000)
        .map(|number| format!("{number:06}"))
        .find(|candidate| !near.contains(candidate))
        .unwrap()
}

pub async fn forget_used_codes(ctx: &AppContext) {
    sql(ctx, "UPDATE staff SET totp_last_step = NULL").await;
}

/// Signs in through the password step only.
pub async fn password_step(server: &TestServer, email: &str) -> Browser {
    let mut browser = Browser::default();
    browser
        .post(
            server,
            "/api/v1/admin/auth/sign-in",
            json!({ "email": email, "password": PASSWORD }),
        )
        .await
        .ok();
    browser
}
