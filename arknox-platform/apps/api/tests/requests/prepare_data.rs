use arknox_api::models::users;
use loco_rs::{app::AppContext, TestServer};
use sea_orm::{ConnectionTrait, IntoActiveModel};

pub const PASSWORD: &str = "correct-horse-battery";

pub async fn register(request: &TestServer, email: &str) {
    request
        .post("/api/v1/auth/register")
        .json(&serde_json::json!({ "name": "Test User", "email": email, "password": PASSWORD }))
        .await
        .assert_status_ok();
}

/// Registers and signs in; the session cookie stays on `request`.
pub async fn sign_in(request: &mut TestServer, ctx: &AppContext, email: &str) -> users::Model {
    request.save_cookies();
    register(request, email).await;
    request
        .post("/api/v1/auth/login")
        .json(&serde_json::json!({ "email": email, "password": PASSWORD }))
        .await
        .assert_status_ok();
    users::Model::find_by_email(&ctx.db, email).await.unwrap()
}

/// Lets the next account mail go at once: the same one is not sent twice in a minute.
pub async fn forget_last_mail(ctx: &AppContext) {
    ctx.db
        .execute_unprepared("UPDATE jobs SET created_at = created_at - interval '2 minutes'")
        .await
        .unwrap();
}

pub async fn verify_email(ctx: &AppContext, email: &str) {
    users::Model::find_by_email(&ctx.db, email)
        .await
        .unwrap()
        .into_active_model()
        .verified(&ctx.db)
        .await
        .unwrap();
}
