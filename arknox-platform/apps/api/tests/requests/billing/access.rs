use arknox_api::{app::App, models::_entities::memberships, staff_access::Role};
use loco_rs::testing::prelude::*;
use sea_orm::{ActiveModelTrait, ActiveValue::Set};
use serde_json::{json, Value};
use serial_test::serial;
use uuid::Uuid;

use super::support::{
    admin, count, customer, fresh_code, instalment, number, ok, org, owner, project, sign_up, staff,
};
use crate::requests::admin::support::{environment, sql, Browser};

const PANEL_READS: [&str; 4] = ["projects", "balance", "notifications", "bank-account"];

#[tokio::test]
#[serial]
async fn only_owners_and_admins_of_the_organization_reach_its_money() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (_, client) = customer(&server, "client@example.org").await;
        let pid = project(&server, &mut owner, &client, "Site", "INR", 1_000).await;
        instalment(&server, &mut owner, &pid, "A", 100, None).await;
        ok(owner
            .post_once(
                &server,
                &admin(&format!("projects/{pid}/amount-changes")),
                Uuid::new_v4(),
                json!({ "delta": 1, "reason": "Small change" }),
            )
            .await);
        let (mut stranger, theirs) = customer(&server, "stranger@example.org").await;
        let mut member = sign_up(&server, "member@example.org").await;
        let organization = number(
            &ctx,
            &format!("SELECT id FROM organizations WHERE pid = '{client}'"),
        )
        .await;
        let user = number(
            &ctx,
            "SELECT id FROM users WHERE email = 'member@example.org'",
        )
        .await;
        memberships::ActiveModel {
            organization_id: Set(organization),
            user_id: Set(user),
            role: Set("member".to_owned()),
            ..Default::default()
        }
        .insert(&ctx.db)
        .await
        .unwrap();
        let switch = json!({ "hosting": false, "projects": false });
        let mut anonymous = Browser::default();

        for path in PANEL_READS {
            stranger
                .get(&server, &org(&client, path))
                .await
                .refused(404, "not_found");
            member
                .get(&server, &org(&client, path))
                .await
                .refused(403, "forbidden");
            assert_eq!(
                anonymous.get(&server, &org(&client, path)).await.status,
                401
            );
            stranger
                .get(&server, &org(&Uuid::new_v4().to_string(), path))
                .await
                .refused(404, "not_found");
            stranger
                .get(&server, &org("not-a-pid", path))
                .await
                .refused(404, "not_found");
        }
        stranger
            .put(&server, &org(&client, "balance/auto-pay"), switch.clone())
            .await
            .refused(404, "not_found");
        member
            .put(&server, &org(&client, "balance/auto-pay"), switch)
            .await
            .refused(403, "forbidden");
        assert_eq!(count(&ctx, "billing_profiles").await, 1);
        sql(
            &ctx,
            "UPDATE memberships SET role = 'admin' WHERE role = 'member'",
        )
        .await;
        for path in PANEL_READS {
            ok(member.get(&server, &org(&client, path)).await);
        }
        sql(
            &ctx,
            "UPDATE memberships SET role = 'member' WHERE role = 'admin'",
        )
        .await;

        let notices = ok(owner.get(&server, &admin(&format!("projects/{pid}"))).await);
        let notice = notices["messages"][0]["pid"].clone();
        stranger
            .post(
                &server,
                &org(&theirs, "notifications/read"),
                json!({ "pids": [notice] }),
            )
            .await
            .refused(404, "not_found");
        member
            .post(
                &server,
                &org(&client, "notifications/read"),
                json!({ "pids": [notice] }),
            )
            .await
            .refused(403, "forbidden");
        assert_eq!(
            count(&ctx, "project_notices WHERE read_at IS NOT NULL").await,
            0
        );
        let empty: Value = ok(stranger.get(&server, &org(&theirs, "projects")).await);
        assert_eq!(empty, json!([]));
        let empty = ok(stranger.get(&server, &org(&theirs, "notifications")).await);
        assert_eq!(empty, json!([]));
    })
    .await;
}

#[tokio::test]
#[serial]
async fn staff_billing_routes_do_not_exist_for_other_roles() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let (mut browser, client) = customer(&server, "client@example.org").await;
        let pid = project(&server, &mut owner, &client, "Site", "INR", 1_000).await;
        let due = instalment(&server, &mut owner, &pid, "A", 100, None).await;
        let mut support = staff(&server, &ctx, "help@example.org", Role::Support).await;
        let mut finance = staff(&server, &ctx, "money@example.org", Role::Finance).await;
        let mut anonymous = Browser::default();
        let code = fresh_code(&ctx).await;
        let body = json!({
            "title": "B", "amount": 1, "name": "Name", "description": "", "status": "on_hold",
            "delta": 1, "reason": "Because", "date": "2026-01-01", "method": "cash",
            "client": { "pid": client }, "currency": "INR", "kind": "adjustment", "code": code,
            "rate": 1,
        });
        let gets = [
            "clients".to_owned(),
            "projects".to_owned(),
            format!("projects/{pid}"),
            "billing".to_owned(),
            "balances".to_owned(),
            format!("balances/{client}"),
            "settings/tax".to_owned(),
        ];
        let posts = [
            "projects".to_owned(),
            format!("projects/{pid}/status"),
            format!("projects/{pid}/amount-changes"),
            format!("projects/{pid}/instalments"),
            format!("projects/{pid}/instalments/{due}/split"),
            format!("projects/{pid}/instalments/{due}/release"),
            format!("projects/{pid}/payments"),
            format!("projects/{pid}/payments/{}/reversal", Uuid::new_v4()),
            format!("balances/{client}/changes"),
        ];
        for who in [&mut support, &mut anonymous, &mut browser] {
            for path in &gets {
                who.get(&server, &admin(path))
                    .await
                    .refused(404, "not_found");
            }
            for path in &posts {
                who.post_once(&server, &admin(path), Uuid::new_v4(), body.clone())
                    .await
                    .refused(404, "not_found");
            }
            who.patch(&server, &admin(&format!("projects/{pid}")), body.clone())
                .await
                .refused(404, "not_found");
            who.put(
                &server,
                &admin(&format!("projects/{pid}/instalments/{due}")),
                body.clone(),
            )
            .await
            .refused(404, "not_found");
            who.delete(
                &server,
                &admin(&format!("projects/{pid}/instalments/{due}")),
            )
            .await
            .refused(404, "not_found");
            who.put(&server, &admin("settings/tax"), body.clone())
                .await
                .refused(404, "not_found");
        }
        for path in &posts[7..] {
            finance
                .post_once(&server, &admin(path), Uuid::new_v4(), body.clone())
                .await
                .refused(404, "not_found");
        }
        ok(finance.get(&server, &admin("balances")).await);
        for table in ["balance_entries", "project_payments", "project_changes"] {
            assert_eq!(count(&ctx, table).await, 0, "{table}");
        }
        assert_eq!(count(&ctx, "instalments").await, 1);
    })
    .await;
}
