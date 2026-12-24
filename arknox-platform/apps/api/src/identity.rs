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
