use arknox_api::{secrets::Keyring, settings::Settings};
use base64::{engine::general_purpose::STANDARD, Engine};
use loco_rs::environment::Environment;
use serde_json::from_value;
use serde_json::{json, Value};

fn key(byte: u8) -> String {
    STANDARD.encode([byte; 32])
}

fn ring(id: &str, byte: u8) -> Keyring {
    Keyring::new(id, &key(byte), None).unwrap()
}

#[test]
fn a_secret_round_trips_and_is_not_stored_in_the_clear() {
    let ring = ring("1", 7);
    let sealed = ring.encrypt(b"totp-secret", "row:totp_secret");
    assert!(!sealed.windows(11).any(|part| part == b"totp-secret"));
    assert_ne!(sealed, ring.encrypt(b"totp-secret", "row:totp_secret"));
    assert_eq!(
        ring.decrypt(&sealed, "row:totp_secret").unwrap(),
        b"totp-secret"
    );
}

#[test]
fn another_row_column_or_key_cannot_decrypt() {
    let sealed = ring("1", 7).encrypt(b"totp-secret", "row:totp_secret");
    assert!(ring("1", 7).decrypt(&sealed, "other:totp_secret").is_none());
    assert!(ring("1", 7)
        .decrypt(&sealed, "row:totp_pending_secret")
        .is_none());
    assert!(ring("1", 8).decrypt(&sealed, "row:totp_secret").is_none());
    assert!(ring("2", 7).decrypt(&sealed, "row:totp_secret").is_none());
    assert!(ring("1", 7)
        .decrypt(&sealed[..10], "row:totp_secret")
        .is_none());
    assert!(ring("1", 7).decrypt(&[], "row:totp_secret").is_none());
}

#[test]
fn the_old_key_still_reads_during_rotation() {
    let sealed = ring("1", 7).encrypt(b"totp-secret", "row");
    let rotated = Keyring::new("2", &key(8), Some(("1", &key(7)))).unwrap();
    assert_eq!(rotated.decrypt(&sealed, "row").unwrap(), b"totp-secret");
    assert!(!rotated.is_current(&sealed));
    assert!(rotated.is_current(&rotated.encrypt(b"x", "row")));

    let old_hash = ring("1", 7).hash(b"ABCD1234");
    assert!(rotated.hashes(b"ABCD1234").contains(&old_hash));
    assert_ne!(rotated.hash(b"ABCD1234"), old_hash);
}

#[test]
fn a_key_must_be_32_bytes_with_an_id() {
    assert!(Keyring::new("1", "not base64 !!", None).is_err());
    assert!(Keyring::new("1", &STANDARD.encode([1; 16]), None).is_err());
    assert!(Keyring::new("", &key(1), None).is_err());
    assert!(Keyring::new("1", &key(1), Some(("1", &key(2)))).is_err());
}

fn settings(change: impl FnOnce(&mut Value)) -> Settings {
    let mut value = json!({
        "panel_url": "https://panel.example.org",
        "admin_url": "https://admin.example.org",
        "admin_proxy_secret": "a-proxy-secret-of-at-least-32-characters",
        "staff_keys": { "id": "1", "key": key(3), "old_id": "", "old_key": "" },
        "auth_rate_limit": { "per_seconds": 6, "burst": 10, "direct_clients": true }
    });
    change(&mut value);
    from_value(value).unwrap()
}

#[test]
fn production_refuses_to_start_without_staff_settings() {
    let production = Environment::Production;
    assert!(settings(|_| {}).check(&production).is_ok());
    for incomplete in [
        settings(|v| v["staff_keys"] = json!({})),
        settings(|v| v["admin_proxy_secret"] = json!("")),
        settings(|v| v["admin_proxy_secret"] = json!("too-short")),
        settings(|v| v["admin_url"] = json!("http://admin.example.org")),
        settings(|v| v["panel_url"] = json!("http://panel.example.org")),
    ] {
        assert!(incomplete.check(&production).is_err());
        assert!(incomplete.check(&Environment::Test).is_ok());
    }
    for malformed in [
        settings(|v| v["staff_keys"]["key"] = json!("short")),
        settings(|v| v["staff_keys"]["id"] = json!("")),
    ] {
        assert!(malformed.check(&production).is_err());
        assert!(malformed.check(&Environment::Test).is_err());
    }
}

#[test]
fn cloud_tasks_delivery_needs_all_its_settings() {
    let cloud = |change: fn(&mut Value)| {
        settings(|v| {
            v["jobs"] = json!({
                "delivery": "cloud_tasks",
                "cloud_tasks": {
                    "project": "arknox-prod",
                    "location": "asia-south1",
                    "queue": "jobs",
                    "service_account": "jobs@arknox-prod.iam.gserviceaccount.com",
                    "audience": "https://api.example.org/internal",
                    "api_url": "https://api.example.org"
                }
            });
            change(v);
        })
    };
    let complete = cloud(|_| {});
    assert!(complete.check(&Environment::Test).is_ok());
    assert!(complete.jobs.cloud_tasks().is_some());
    assert!(
        settings(|_| {}).jobs.cloud_tasks().is_none(),
        "Loco is the default"
    );
    for broken in [
        cloud(|v| v["jobs"]["cloud_tasks"] = Value::Null),
        cloud(|v| v["jobs"]["cloud_tasks"]["audience"] = json!("")),
        cloud(|v| v["jobs"]["cloud_tasks"]["service_account"] = json!(" ")),
        cloud(|v| v["jobs"]["cloud_tasks"]["queue"] = json!("jobs/../x")),
        cloud(|v| v["jobs"]["cloud_tasks"]["api_url"] = json!("http://api.example.org")),
        cloud(|v| v["jobs"]["cloud_tasks"]["api_url"] = json!("https://api.example.org/")),
    ] {
        assert!(broken.check(&Environment::Test).is_err());
        assert!(broken.jobs.cloud_tasks().is_none());
    }
}

#[test]
fn settings_debug_output_hides_the_secrets() {
    let settings: Settings = from_value(json!({
        "panel_url": "https://panel.example.org",
        "admin_url": "https://admin.example.org",
        "admin_proxy_secret": "proxy-secret-that-must-not-be-printed",
        "staff_keys": { "id": "1", "key": "key-that-must-not-be-printed" },
    }))
    .unwrap();
    assert!(!format!("{settings:?}").contains("must-not-be-printed"));
}

#[test]
fn production_takes_a_razorpay_test_key_only_when_told_to() {
    let with = |key: &str, extra: &str| {
        settings(|v| {
            v["razorpay"] = json!({
                "enabled": true,
                "key_id": key,
                "key_secret": "not-a-real-secret",
                "webhook_secret": "not-a-real-webhook-secret",
                "currencies": "INR"
            });
            if !extra.is_empty() {
                v["razorpay"][extra] = json!(true);
            }
        })
    };
    let production = Environment::Production;
    let test_key = with("rzp_test_FakeKey000001", "");
    let refused = test_key.check(&production).unwrap_err().to_string();
    assert!(
        refused.contains("RAZORPAY_ALLOW_TEST_IN_PRODUCTION"),
        "{refused}"
    );
    assert!(test_key.razorpay(&production).is_none());
    assert!(test_key.check(&Environment::Test).is_ok());
    // Allowing live keys says nothing about test ones.
    let live_allowed = with("rzp_test_FakeKey000001", "allow_live");
    assert!(live_allowed.check(&production).is_err());

    assert!(with("rzp_test_FakeKey000001", "allow_test")
        .check(&production)
        .is_ok());
    assert!(with("rzp_live_FakeKey000001", "allow_live")
        .check(&production)
        .is_ok());
    assert!(with("rzp_live_FakeKey000001", "allow_test")
        .check(&production)
        .is_err());
}
