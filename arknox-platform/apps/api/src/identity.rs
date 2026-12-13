//! Rules that customer and staff sign-in share.

use std::sync::OnceLock;

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use loco_rs::hash;
use sha2::{Digest, Sha256};

#[must_use]
pub fn normalize_email(email: &str) -> String {
    email.trim().to_lowercase()
}

/// The trimmed name, or `None` when it may not be used.
#[must_use]
pub fn clean_name(name: &str) -> Option<String> {
    let name = name.trim();
    let usable = (2..=100).contains(&name.chars().count()) && !name.contains(['<', '>']);
    usable.then(|| name.to_owned())
}

/// For random tokens and keys only; passwords need [`hash::hash_password`].
#[must_use]
pub fn token_hash(token: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(token.as_bytes()))
}

/// Takes as long without a stored hash as with one, so an unknown account does not show.
#[must_use]
pub fn verify_password_or_waste(password: &str, stored: Option<&str>) -> bool {
    static DUMMY: OnceLock<String> = OnceLock::new();
    stored.map_or_else(
        || {
            let dummy = DUMMY
                .get_or_init(|| hash::hash_password("not-a-real-password").unwrap_or_default());
            let _ = hash::verify_password(password, dummy);
            false
        },
        |stored| hash::verify_password(password, stored),
    )
}
