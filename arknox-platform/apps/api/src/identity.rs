//! Rules that customer and staff sign-in share.

use std::{
    sync::{Arc, Mutex, OnceLock},
    time::Duration,
};

use axum::http::StatusCode;
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use loco_rs::{hash, model::ModelError, Error, Result};
use rand::random;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use tokio::{
    sync::{OwnedSemaphorePermit, Semaphore},
    task::spawn_blocking,
    time::timeout,
};
use zxcvbn::{zxcvbn, Score};

use crate::controllers::coded_error;

/// The longest password that is hashed or checked; longer ones are refused before any work.
pub const PASSWORD_MAX_CHARS: usize = 128;

/// The `password_hashing` block of the settings.
#[derive(Debug, Clone, Deserialize)]
pub struct HashingSettings {
    /// Passwords hashed or checked at once. Each takes tens of megabytes while it runs.
    #[serde(default = "default_slots")]
    pub concurrency: usize,
    /// How long a request waits for a free slot before it is answered `server_busy`.
    #[serde(default = "default_wait_ms")]
    pub wait_ms: u64,
}

const fn default_slots() -> usize {
    4
}

const fn default_wait_ms() -> u64 {
    2000
}

impl Default for HashingSettings {
    fn default() -> Self {
        Self {
            concurrency: default_slots(),
            wait_ms: default_wait_ms(),
        }
    }
}

struct Gate {
    slots: Arc<Semaphore>,
    wait: Duration,
}

static GATE: Mutex<Option<Arc<Gate>>> = Mutex::new(None);

/// Sets how many passwords are hashed at once. Called when the app starts.
pub fn configure_hashing(settings: &HashingSettings) {
    let gate = Arc::new(Gate {
        slots: Arc::new(Semaphore::new(settings.concurrency.max(1))),
        wait: Duration::from_millis(settings.wait_ms),
    });
    if let Ok(mut current) = GATE.lock() {
        *current = Some(gate);
    }
}

fn gate() -> Arc<Gate> {
    let mut current = GATE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    Arc::clone(current.get_or_insert_with(|| {
        Arc::new(Gate {
            slots: Arc::new(Semaphore::new(default_slots())),
            wait: Duration::from_millis(default_wait_ms()),
        })
    }))
}

fn busy() -> Error {
    coded_error(StatusCode::TOO_MANY_REQUESTS, "server_busy", "server_busy")
}

/// One of the hashing slots, waited for at most the configured time.
///
/// # Errors
///
/// `server_busy` (429) when none is free in time.
pub async fn hashing_slot() -> Result<OwnedSemaphorePermit> {
    let gate = gate();
    match timeout(gate.wait, Arc::clone(&gate.slots).acquire_owned()).await {
        Ok(Ok(permit)) => Ok(permit),
        _ => Err(busy()),
    }
}

/// The error a model call answers with, for the controller: the `server_busy` of
/// [`hashing_slot`] keeps its status instead of turning into a 500.
#[must_use]
pub fn refusal(err: ModelError) -> Error {
    match err {
        ModelError::Any(inner) => match inner.downcast::<Error>() {
            Ok(error) => *error,
            Err(inner) => ModelError::Any(inner).into(),
        },
        other => other.into(),
    }
}

#[must_use]
pub fn normalize_email(email: &str) -> String {
    email.trim().to_lowercase()
}

/// Characters nobody sees: they turn the direction of the text around a name, or hide in it.
/// The joiners that Hindi and Persian write with are not among them.
const fn is_unseen(c: char) -> bool {
    matches!(c, '\u{200b}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2069}' | '\u{feff}')
}

/// The trimmed name, or `None` when it may not be used.
#[must_use]
pub fn clean_name(name: &str) -> Option<String> {
    let name = name.trim();
    let usable = (2..=100).contains(&name.chars().count())
        && !name.contains(|c: char| matches!(c, '<' | '>') || c.is_control() || is_unseen(c));
    usable.then(|| name.to_owned())
}

/// A name for mail to somebody who did not choose it, written so that no mail app makes a
/// link of it: `pay at evil.example/x` becomes `pay at evil. example x`.
#[must_use]
pub fn unlinked(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    let mut rest = name.chars().peekable();
    while let Some(c) = rest.next() {
        match c {
            '/' | '\\' | '@' => out.push(' '),
            // Full stops of other scripts count as dots in an address too.
            '.' | '\u{3002}' | '\u{ff0e}' | '\u{ff61}' | ':' => {
                out.push(c);
                if rest.peek().is_some_and(|next| !next.is_whitespace()) {
                    out.push(' ');
                }
            }
            _ => out.push(c),
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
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
    if password.chars().count() > PASSWORD_MAX_CHARS {
        return Err(coded_error(
            StatusCode::BAD_REQUEST,
            "password_too_long",
            "password_too_long",
        ));
    }
    let slot = hashing_slot().await?;
    spawn_blocking(move || {
        let _slot = slot;
        hash::hash_password(&password)
    })
    .await
    .map_err(Error::msg)?
}

/// A password longer than [`PASSWORD_MAX_CHARS`] cannot be right, so it is refused without
/// being hashed.
///
/// # Errors
///
/// `server_busy` when no hashing slot is free in time, or when the blocking task cannot run.
pub async fn check_password(password: String, stored: Option<String>) -> Result<bool> {
    if password.chars().count() > PASSWORD_MAX_CHARS {
        return Ok(false);
    }
    let slot = hashing_slot().await?;
    spawn_blocking(move || {
        let _slot = slot;
        verify_password_or_waste(&password, stored.as_deref())
    })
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_hide_no_characters_and_keep_the_joiners_scripts_need() {
        for hidden in ["Asha\u{202e}Rao", "Asha\u{2069} Rao", "As\u{200b}ha"] {
            assert_eq!(clean_name(hidden), None);
        }
        assert!(clean_name("क्\u{200d}ष शर्मा").is_some());
    }

    #[test]
    fn a_name_in_mail_is_no_address() {
        assert_eq!(
            unlinked("Pay at https://evil.example/x"),
            "Pay at https: evil. example x"
        );
        assert_eq!(unlinked("help@evil.example"), "help evil. example");
        assert_eq!(unlinked("S. K. Traders"), "S. K. Traders");
        assert_eq!(unlinked("आशा स्टूडियो"), "आशा स्टूडियो");
    }
}
