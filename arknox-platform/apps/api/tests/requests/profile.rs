//! The client's own profile: phone number and photo.

use arknox_api::{app::App, models::_entities::files, models::users};
use axum_test::{
    multipart::{MultipartForm, Part},
    TestServer,
};
use loco_rs::testing::prelude::*;
use sea_orm::{EntityTrait, PaginatorTrait};
use serde_json::{json, Value};
use serial_test::serial;
use std::path::Path;

use super::prepare_data::sign_in;

const EMAIL: &str = "asha@example.org";

fn segment(marker: u8, body: &[u8]) -> Vec<u8> {
    let mut bytes = vec![0xFF, marker];
    bytes.extend(u16::try_from(body.len() + 2).unwrap().to_be_bytes());
    bytes.extend(body);
    bytes
}

/// A JPEG whose markers the server can walk, with EXIF (including a place) in APP1 and an
/// XMP packet; nothing decodes the pixels.
fn photo(width: u16, height: u16) -> Vec<u8> {
    let mut bytes = vec![0xFF, 0xD8];
    bytes.extend(segment(0xE0, b"JFIF\0\x01\x01\0\0\x01\0\x01\0\0"));
    bytes.extend(segment(
        0xE1,
        b"Exif\0\0MM\0*GPSLatitude 28.6139 GPSLongitude 77.2090 Pixel 9",
    ));
    bytes.extend(segment(
        0xE1,
        b"http://ns.adobe.com/xap/1.0/\0<x:xmpmeta>Asha</x:xmpmeta>",
    ));
    let mut frame = vec![8];
    frame.extend(height.to_be_bytes());
    frame.extend(width.to_be_bytes());
    frame.extend([1, 1, 0x11, 0]);
    bytes.extend(segment(0xC0, &frame));
    bytes.extend([
        0xFF, 0xDA, 0, 8, 1, 1, 0, 0, 0x3F, 0, 0xD2, 0xCF, 0x20, 0xFF, 0xD9,
    ]);
    bytes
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
    bytes.extend(chunk(b"tEXt", b"Comment\0from my phone"));
    bytes.extend(chunk(b"IDAT", b"pixels"));
    bytes.extend(chunk(b"IEND", b""));
    bytes
}

fn upload(name: &str, bytes: Vec<u8>) -> MultipartForm {
    MultipartForm::new().add_part("file", Part::bytes(bytes).file_name(name.to_owned()))
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack
        .windows(needle.len())
        .any(|window| window == needle)
}

async fn refused(request: &TestServer, body: Value, code: &str) {
    let response = request
        .patch("/api/v1/auth/current")
        .json(&body)
        .expect_failure()
        .await;
    response.assert_status_bad_request();
    assert_eq!(response.json::<Value>()["error"], code);
}

#[tokio::test]
#[serial]
async fn a_person_can_set_change_and_clear_their_phone() {
    request::<App, _, _>(|mut request, ctx| async move {
        sign_in(&mut request, &ctx, EMAIL).await;
        let current: Value = request.get("/api/v1/auth/current").await.json();
        assert_eq!(current["phone"], Value::Null);
        assert_eq!(current["phone_country"], Value::Null);
        assert_eq!(current["has_avatar"], false);

        let saved: Value = request
            .patch("/api/v1/auth/current")
            .json(&json!({ "name": "Asha Sharma", "phone": "+91 98765-43210", "phone_country": "in" }))
            .await
            .json();
        assert_eq!(saved["phone"], "+919876543210");
        assert_eq!(saved["phone_country"], "IN");
        assert_eq!(saved["name"], "Asha Sharma");

        // Only the name: the number stays.
        let renamed: Value = request
            .patch("/api/v1/auth/current")
            .json(&json!({ "name": "Asha S" }))
            .await
            .json();
        assert_eq!(renamed["phone"], "+919876543210");

        let cleared: Value = request
            .patch("/api/v1/auth/current")
            .json(&json!({ "name": "Asha S", "phone": "", "phone_country": "IN" }))
            .await
            .json();
        assert_eq!(cleared["phone"], Value::Null);
        assert_eq!(cleared["phone_country"], Value::Null);
        let user = users::Model::find_by_email(&ctx.db, EMAIL).await.unwrap();
        assert_eq!(user.phone, None);
        assert_eq!(user.phone_country, None);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_bad_phone_is_refused_with_a_code() {
    request::<App, _, _>(|mut request, ctx| async move {
        sign_in(&mut request, &ctx, EMAIL).await;
        let name = "Asha Sharma";
        for phone in [
            "9876543210",
            "+91 123",
            "+91 98765 43210 1234",
            "+91 98765 4321O",
            "+44 7911 123456",
        ] {
            refused(
                &request,
                json!({ "name": name, "phone": phone, "phone_country": "IN" }),
                "phone_invalid",
            )
            .await;
        }
        refused(
            &request,
            json!({ "name": name, "phone": "+919876543210", "phone_country": "ZZ" }),
            "phone_country",
        )
        .await;
        refused(
            &request,
            json!({ "name": name, "phone": "+919876543210" }),
            "phone_country",
        )
        .await;
        let user = users::Model::find_by_email(&ctx.db, EMAIL).await.unwrap();
        assert_eq!(user.phone, None);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn profile_writes_are_rate_limited() {
    request::<App, _, _>(|mut request, ctx| async move {
        sign_in(&mut request, &ctx, EMAIL).await;
        let save = || {
            request
                .patch("/api/v1/auth/current")
                .add_header("x-test-client-ip", "198.51.100.40")
                .json(&json!({ "name": "Asha Sharma" }))
        };
        for _ in 0..10 {
            save().await.assert_status_ok();
        }
        let last = save().expect_failure().await;
        last.assert_status(axum::http::StatusCode::TOO_MANY_REQUESTS);
        assert_eq!(last.json::<Value>()["error"], "too_many_attempts");

        // The photo keeps its own counter: saving the details used none of it.
        let photo_write = |put: bool| {
            let path = "/api/v1/auth/current/avatar";
            let write = if put {
                request
                    .put(path)
                    .multipart(upload("me.jpg", photo(400, 300)))
            } else {
                request.delete(path)
            };
            write.add_header("x-test-client-ip", "198.51.100.40")
        };
        for turn in 0..10 {
            photo_write(turn % 2 == 0).await.assert_status_ok();
        }
        let last = photo_write(true).expect_failure().await;
        last.assert_status(axum::http::StatusCode::TOO_MANY_REQUESTS);
        assert_eq!(last.json::<Value>()["error"], "too_many_attempts");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_photo_is_stored_without_its_metadata_and_shown_only_to_its_owner() {
    request::<App, _, _>(|mut request, ctx| async move {
        request
            .get("/api/v1/auth/current/avatar")
            .expect_failure()
            .await
            .assert_status_unauthorized();
        request
            .put("/api/v1/auth/current/avatar")
            .multipart(upload("me.jpg", photo(400, 300)))
            .expect_failure()
            .await
            .assert_status_unauthorized();

        sign_in(&mut request, &ctx, EMAIL).await;
        let none = request
            .get("/api/v1/auth/current/avatar")
            .expect_failure()
            .await;
        none.assert_status_not_found();
        assert_eq!(none.json::<Value>()["error"], "not_found");

        let saved: Value = request
            .put("/api/v1/auth/current/avatar")
            .multipart(upload("../../IMG_2024.jpg", photo(400, 300)))
            .await
            .json();
        assert_eq!(saved["has_avatar"], true);
        let text = saved.to_string();
        assert!(!text.contains("files/") && !text.contains("avatar_file"));

        let shown = request.get("/api/v1/auth/current/avatar").await;
        shown.assert_status_ok();
        assert_eq!(shown.header("content-type"), "image/jpeg");
        assert_eq!(shown.header("content-disposition"), "inline");
        assert_eq!(shown.header("x-content-type-options"), "nosniff");
        assert_eq!(shown.header("cache-control"), "private, no-store");
        assert_eq!(
            shown.header("content-security-policy"),
            "default-src 'none'; sandbox"
        );
        let bytes = shown.as_bytes().to_vec();
        assert!(bytes.starts_with(&[0xFF, 0xD8]));
        for secret in [&b"Exif"[..], b"GPS", b"Pixel 9", b"xmpmeta"] {
            assert!(!contains(&bytes, secret));
        }
        assert!(contains(&bytes, b"JFIF"));
        assert!(bytes.ends_with(&[0xFF, 0xD9]));

        let user = users::Model::find_by_email(&ctx.db, EMAIL).await.unwrap();
        let first = files::Entity::find_by_id(user.avatar_file_id.unwrap())
            .one(&ctx.db)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(first.kind, "avatar");
        assert_eq!(first.by_pid, user.pid);
        assert_eq!(first.name, "IMG_2024.jpg");

        // Somebody else has no way to it: the only route reads the signed-in person's own.
        request.clear_cookies();
        sign_in(&mut request, &ctx, "someone@example.org").await;
        request
            .get("/api/v1/auth/current/avatar")
            .expect_failure()
            .await
            .assert_status_not_found();
        request.clear_cookies();
        request
            .post("/api/v1/auth/login")
            .json(&json!({ "email": EMAIL, "password": super::prepare_data::PASSWORD }))
            .await
            .assert_status_ok();

        // A PNG replaces it; the old row and bytes go.
        let replaced: Value = request
            .put("/api/v1/auth/current/avatar")
            .multipart(upload("me.png", png(512, 512)))
            .await
            .json();
        assert_eq!(replaced["has_avatar"], true);
        assert!(files::Entity::find_by_id(first.id)
            .one(&ctx.db)
            .await
            .unwrap()
            .is_none());
        assert!(ctx
            .storage
            .download::<Vec<u8>>(Path::new(&first.storage_key))
            .await
            .is_err());
        let shown = request.get("/api/v1/auth/current/avatar").await;
        assert_eq!(shown.header("content-type"), "image/png");
        assert!(!contains(shown.as_bytes(), b"from my phone"));

        // Bytes gone from storage read as no photo, not a server error.
        let user = users::Model::find_by_email(&ctx.db, EMAIL).await.unwrap();
        let second = files::Entity::find_by_id(user.avatar_file_id.unwrap())
            .one(&ctx.db)
            .await
            .unwrap()
            .unwrap();
        ctx.storage
            .delete(Path::new(&second.storage_key))
            .await
            .unwrap();
        let missing = request
            .get("/api/v1/auth/current/avatar")
            .expect_failure()
            .await;
        missing.assert_status_not_found();
        assert_eq!(missing.json::<Value>()["error"], "not_found");

        let removed: Value = request.delete("/api/v1/auth/current/avatar").await.json();
        assert_eq!(removed["has_avatar"], false);
        request
            .get("/api/v1/auth/current/avatar")
            .expect_failure()
            .await
            .assert_status_not_found();
        assert_eq!(files::Entity::find().count(&ctx.db).await.unwrap(), 0);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_photo_must_be_a_small_png_or_jpeg() {
    request::<App, _, _>(|mut request, ctx| async move {
        sign_in(&mut request, &ctx, EMAIL).await;
        let put = |form: MultipartForm| {
            request
                .put("/api/v1/auth/current/avatar")
                .add_header("x-test-client-ip", "198.51.100.41")
                .multipart(form)
                .expect_failure()
        };
        for (name, bytes) in [
            ("me.jpg", b"%PDF-1.4\n".to_vec()),
            (
                "me.png",
                b"<svg xmlns='http://www.w3.org/2000/svg'/>".to_vec(),
            ),
            ("me.jpg", b"GIF89a".to_vec()),
        ] {
            let response = put(upload(name, bytes)).await;
            response.assert_status_bad_request();
            assert_eq!(response.json::<Value>()["error"], "file_type");
        }
        let wide = put(upload("me.jpg", photo(1025, 100))).await;
        wide.assert_status(axum::http::StatusCode::PAYLOAD_TOO_LARGE);
        assert_eq!(wide.json::<Value>()["error"], "file_too_large");

        let mut heavy = photo(100, 100);
        heavy.resize(2 * 1024 * 1024 + 1, 0);
        let heavy = put(upload("me.jpg", heavy)).await;
        heavy.assert_status(axum::http::StatusCode::PAYLOAD_TOO_LARGE);
        assert_eq!(heavy.json::<Value>()["error"], "file_too_large");

        let mut huge = photo(100, 100);
        huge.resize(3 * 1024 * 1024, 0);
        let huge = put(upload("me.jpg", huge)).await;
        huge.assert_status(axum::http::StatusCode::PAYLOAD_TOO_LARGE);
        assert_eq!(huge.json::<Value>()["error"], "file_too_large");

        let empty = put(MultipartForm::new().add_text("other", "x")).await;
        empty.assert_status_bad_request();

        let user = users::Model::find_by_email(&ctx.db, EMAIL).await.unwrap();
        assert_eq!(user.avatar_file_id, None);
        assert_eq!(files::Entity::find().count(&ctx.db).await.unwrap(), 0);
    })
    .await;
}
