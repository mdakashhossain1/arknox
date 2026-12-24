use arknox_api::{pdf::labels::Language, staff_access::Role};
use chrono::{Days, NaiveDate};
use loco_rs::{app::AppContext, TestServer};
use sea_orm::{ConnectionTrait, Statement};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::requests::{
    admin::{
        audit::signed_in,
        support::{code, forget_used_codes, seed, Answer, Browser},
    },
    prepare_data::PASSWORD,
    public_ids::leaks,
};

pub const ADMIN: &str = "/api/v1/admin";

#[track_caller]
pub fn ok(answer: Answer) -> Value {
    let body = answer.ok();
    assert_eq!(leaks(&body), Vec::<String>::new(), "in {body}");
    body
}

pub async fn staff(server: &TestServer, ctx: &AppContext, email: &str, role: Role) -> Browser {
    seed(ctx, email, role).await;
    signed_in(server, ctx, email).await
}

pub async fn owner(server: &TestServer, ctx: &AppContext) -> Browser {
    staff(server, ctx, "owner@example.org", Role::Owner).await
}

/// A fresh authenticator code; codes are single use, so the last one is forgotten first.
pub async fn fresh_code(ctx: &AppContext) -> String {
    forget_used_codes(ctx).await;
    code(0).await
}

pub async fn sign_up(server: &TestServer, email: &str) -> Browser {
    let mut browser = Browser::default();
    browser
        .post(
            server,
            "/api/v1/auth/register",
            json!({ "name": "Asha Studio", "email": email, "password": PASSWORD }),
        )
        .await
        .ok();
    browser
        .post(
            server,
            "/api/v1/auth/login",
            json!({ "email": email, "password": PASSWORD }),
        )
        .await
        .ok();
    browser
}

/// A customer with their own organization, and its public id.
pub async fn customer(server: &TestServer, email: &str) -> (Browser, String) {
    let mut browser = sign_up(server, email).await;
    let organizations = browser.get(server, "/api/v1/organizations").await.ok();
    let pid = organizations[0]["pid"].as_str().unwrap().to_owned();
    (browser, pid)
}

pub fn org(pid: &str, rest: &str) -> String {
    format!("/api/v1/organizations/{pid}/{rest}")
}

pub fn admin(rest: &str) -> String {
    format!("{ADMIN}/{rest}")
}

pub async fn number(ctx: &AppContext, sql: &str) -> i64 {
    ctx.db
        .query_one_raw(Statement::from_string(ctx.db.get_database_backend(), sql))
        .await
        .unwrap_or_else(|error| panic!("{sql}: {error}"))
        .unwrap_or_else(|| panic!("no row: {sql}"))
        .try_get_by_index(0)
        .unwrap_or_else(|error| panic!("{sql}: {error}"))
}

pub async fn count(ctx: &AppContext, table: &str) -> i64 {
    number(ctx, &format!("SELECT count(*) FROM {table}")).await
}

pub async fn audits(ctx: &AppContext, action: &str) -> i64 {
    number(
        ctx,
        &format!("SELECT count(*) FROM audit_logs WHERE action = '{action}'"),
    )
    .await
}

pub async fn balance(ctx: &AppContext, organization: &str, currency: &str) -> i64 {
    number(
        ctx,
        &format!(
            "SELECT coalesce((SELECT e.balance_after FROM balance_entries e \
             JOIN organizations o ON o.id = e.organization_id \
             WHERE o.pid = '{organization}' AND e.currency = '{currency}' \
             ORDER BY e.seq DESC LIMIT 1), 0)"
        ),
    )
    .await
}

/// Moves the company to a time zone where it is another day than in UTC just now.
pub async fn another_day_than_utc(ctx: &AppContext) {
    ctx.db
        .execute_unprepared(
            "UPDATE billing_settings SET time_zone = \
             CASE WHEN (now() AT TIME ZONE 'UTC')::time >= '11:00' \
             THEN 'Pacific/Kiritimati' ELSE 'Etc/GMT+12' END",
        )
        .await
        .unwrap();
}

/// A day as an English mail writes it.
pub fn mail_day(day: &str) -> String {
    Language::En.mail_date(day.parse().unwrap())
}

/// The billing day, `offset` days from today.
pub async fn day(ctx: &AppContext, offset: i64) -> String {
    let today: NaiveDate = ctx
        .db
        .query_one_raw(Statement::from_string(
            ctx.db.get_database_backend(),
            "SELECT (now() AT TIME ZONE time_zone)::date FROM billing_settings",
        ))
        .await
        .unwrap()
        .unwrap()
        .try_get_by_index(0)
        .unwrap();
    let days = Days::new(offset.unsigned_abs());
    let day = if offset < 0 {
        today.checked_sub_days(days)
    } else {
        today.checked_add_days(days)
    };
    day.unwrap().to_string()
}

pub async fn project(
    server: &TestServer,
    staff: &mut Browser,
    client: &str,
    name: &str,
    currency: &str,
    amount: i64,
) -> String {
    let body = json!({
        "client": { "pid": client },
        "name": name,
        "currency": currency,
        "amount": amount,
    });
    let created = ok(staff
        .post_once(server, &admin("projects"), Uuid::new_v4(), body)
        .await);
    created["pid"].as_str().unwrap().to_owned()
}

pub async fn detail(server: &TestServer, staff: &mut Browser, project: &str) -> Value {
    ok(staff
        .get(server, &admin(&format!("projects/{project}")))
        .await)
}

pub async fn instalment(
    server: &TestServer,
    staff: &mut Browser,
    project: &str,
    title: &str,
    amount: i64,
    due: Option<&str>,
) -> String {
    ok(staff
        .post_once(
            server,
            &admin(&format!("projects/{project}/instalments")),
            Uuid::new_v4(),
            json!({ "title": title, "amount": amount, "due": due }),
        )
        .await);
    let detail = detail(server, staff, project).await;
    detail["instalments"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["title"] == title)
        .unwrap()["pid"]
        .as_str()
        .unwrap()
        .to_owned()
}

pub async fn record(
    server: &TestServer,
    staff: &mut Browser,
    project: &str,
    body: Value,
) -> Answer {
    let path = admin(&format!("projects/{project}/payments"));
    staff.post_once(server, &path, Uuid::new_v4(), body).await
}

/// A cash payment of `amount` before tax, dated today.
pub async fn cash(ctx: &AppContext, instalment: &str, amount: i64) -> Value {
    json!({
        "amount": amount,
        "date": day(ctx, 0).await,
        "method": "cash",
        "instalmentPid": instalment,
    })
}

pub async fn change_balance(
    server: &TestServer,
    ctx: &AppContext,
    owner: &mut Browser,
    client: &str,
    kind: &str,
    currency: &str,
    amount: i64,
) -> Answer {
    let body = json!({
        "kind": kind,
        "currency": currency,
        "amount": amount,
        "reason": "Money received in advance",
        "code": fresh_code(ctx).await,
    });
    let path = admin(&format!("balances/{client}/changes"));
    owner.post_once(server, &path, Uuid::new_v4(), body).await
}

pub async fn credit(
    server: &TestServer,
    ctx: &AppContext,
    owner: &mut Browser,
    client: &str,
    amount: i64,
) {
    ok(change_balance(server, ctx, owner, client, "adjustment", "INR", amount).await);
}

pub async fn set_auto_pay(server: &TestServer, client: &mut Browser, pid: &str, projects: bool) {
    let body = json!({ "hosting": true, "projects": projects });
    ok(client
        .put(server, &org(pid, "balance/auto-pay"), body)
        .await);
}

/// Fills in the bank account, shows it to clients and lets them report transfers.
pub async fn open_transfers(server: &TestServer, ctx: &AppContext, owner: &mut Browser) {
    let bank = json!({
        "on": false,
        "holder": "Arknox Technology",
        "bankName": "State Bank of India",
        "accountNumber": "392100004821",
        "ifsc": "SBIN0001234",
        "upiId": "",
        "swift": "",
        "instructions": "",
        "code": fresh_code(ctx).await,
    });
    ok(owner
        .put(server, &admin("settings/bank-transfer"), bank)
        .await);
    ok(owner
        .patch(
            server,
            &admin("settings/bank-transfer/clients"),
            json!({ "show": true, "code": fresh_code(ctx).await }),
        )
        .await);
    ok(owner
        .put(
            server,
            &admin("bank-transfers/switch"),
            json!({ "on": true, "code": fresh_code(ctx).await }),
        )
        .await);
}

pub fn line<'a>(items: &'a Value, key: &str, value: &str) -> &'a Value {
    items
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item[key] == value)
        .unwrap_or_else(|| panic!("no {key} = {value} in {items}"))
}

/// Pre-tax money covering one instalment.
pub fn covered(detail: &Value, instalment: &str) -> i64 {
    detail["applications"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|item| item["instalmentPid"] == instalment)
        .map(|item| item["amount"].as_i64().unwrap())
        .sum()
}
