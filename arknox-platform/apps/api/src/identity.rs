//! Rules that customer and staff sign-in share.

use std::sync::OnceLock;

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use loco_rs::{hash, Error, Result};
use rand::random;
use sha2::{Digest, Sha256};
use tokio::task::spawn_blocking;
use zxcvbn::{zxcvbn, Score};

#[must_use]
pub fn normalize_email(email: &str) -> String {
    email.trim().to_lowercase()
}

/// The trimmed name, or `None` when it may not be used.
#[must_use]
pub fn clean_name(name: &str) -> Option<String> {
    let name = name.trim();
    let usable = (2..=100).contains(&name.chars().count())
        && !name.contains(|c: char| matches!(c, '<' | '>') || c.is_control());
    usable.then(|| name.to_owned())
}

/// For random tokens and keys only; passwords need [`hash::hash_password`].
#[must_use]
pub fn token_hash(token: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(token.as_bytes()))
}

/// A random token for a mailed link; only its [`token_hash`] is stored.
#[must_use]
pub fn new_token() -> String {
    URL_SAFE_NO_PAD.encode(random::<[u8; 32]>())
}

/// # Errors
///
/// When the password cannot be hashed or the blocking task cannot run.
pub async fn hash_new_password(password: String) -> Result<String> {
    spawn_blocking(move || hash::hash_password(&password))
        .await
        .map_err(Error::msg)?
}

/// # Errors
///
/// When the blocking task cannot run.
pub async fn check_password(password: String, stored: Option<String>) -> Result<bool> {
    spawn_blocking(move || verify_password_or_waste(&password, stored.as_deref()))
        .await
        .map_err(Error::msg)
}

/// Whether a password is easy to guess, also from the person's name and address.
///
/// # Errors
///
/// When the blocking task cannot run.
pub async fn is_guessable(password: &str, name: &str, email: &str) -> Result<bool> {
    let password = password.to_owned();
    let mut known = vec![name.to_owned(), email.to_owned(), "arknox".to_owned()];
    known.extend(name.split_whitespace().map(str::to_owned));
    known.extend(email.split('@').next().map(str::to_owned));
    spawn_blocking(move || {
        let known: Vec<&str> = known.iter().map(String::as_str).collect();
        zxcvbn(&password, &known).score() < Score::Three
    })
    .await
    .map_err(Error::msg)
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
