use arknox_api::{app::App, staff_access::Role};
use loco_rs::testing::prelude::*;
use serial_test::serial;

use crate::requests::{
    admin::support::{environment, Browser},
    billing::support::{admin, ok, owner, staff},
};

const BILLING_READS: [&str; 2] = ["leads", "clients/match?email=nobody@example.org"];
/// Every role sees clients (approved 2026-12-19); Support without what they owe.
const STAFF_READS: [&str; 1] = ["clients/list"];
const OWNER_READS: [&str; 3] = [
    "settings/company",
    "settings/certificates",
    "settings/bank-transfer",
];

#[tokio::test]
#[serial]
async fn sales_routes_follow_staff_permissions() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let mut finance = staff(&server, &ctx, "finance@example.org", Role::Finance).await;
        let mut support = staff(&server, &ctx, "support@example.org", Role::Support).await;
        let mut anonymous = Browser::default();

        for path in BILLING_READS {
            ok(finance.get(&server, &admin(path)).await);
            ok(owner.get(&server, &admin(path)).await);
            support
                .get(&server, &admin(path))
                .await
                .refused(404, "not_found");
            anonymous
                .get(&server, &admin(path))
                .await
                .refused(404, "not_found");
        }
        for path in STAFF_READS {
            ok(finance.get(&server, &admin(path)).await);
            ok(support.get(&server, &admin(path)).await);
            anonymous
                .get(&server, &admin(path))
                .await
                .refused(404, "not_found");
        }
        for path in OWNER_READS {
            ok(owner.get(&server, &admin(path)).await);
            finance
                .get(&server, &admin(path))
                .await
                .refused(404, "not_found");
            support
                .get(&server, &admin(path))
                .await
                .refused(404, "not_found");
        }
        // Without the proxy's header nothing answers, even with an Owner's session.
        let cookie = owner.cookie.clone().unwrap();
        let response = server
            .get(&admin("settings/company"))
            .add_cookie(cookie)
            .await;
        assert_eq!(response.status_code().as_u16(), 404);
    })
    .await;
}
