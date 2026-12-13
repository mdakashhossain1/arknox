//! Encryption and keyed hashing for stored staff secrets.

use base64::{engine::general_purpose::STANDARD, Engine};
use chacha20poly1305::{
    aead::{Aead, Payload},
    KeyInit, XChaCha20Poly1305, XNonce,
};
use hmac::KeyInit as MacKeyInit;
use hmac::{Hmac, Mac};
use rand::random;
use sha2::Sha256;
use std::iter::once;

const KEY_LENGTH: usize = 32;
const NONCE_LENGTH: usize = 24;
const HASH_SUBKEY_LABEL: &[u8] = b"arknox/staff/backup-codes";

#[derive(Debug, PartialEq, Eq)]
pub struct InvalidKey;

#[derive(Clone)]
struct Key {
    id: String,
    bytes: [u8; KEY_LENGTH],
}

impl Key {
    fn new(id: &str, base64: &str) -> Result<Self, InvalidKey> {
        let bytes = STANDARD
            .decode(base64.trim())
            .ok()
            .and_then(|bytes| <[u8; KEY_LENGTH]>::try_from(bytes).ok())
            .ok_or(InvalidKey)?;
        if id.is_empty() || id.len() > usize::from(u8::MAX) {
            return Err(InvalidKey);
        }
        Ok(Self {
            id: id.to_owned(),
            bytes,
        })
    }

    fn cipher(&self) -> XChaCha20Poly1305 {
        XChaCha20Poly1305::new(&self.bytes.into())
    }

    fn hash(&self, value: &[u8]) -> Vec<u8> {
        keyed(&keyed(&self.bytes, HASH_SUBKEY_LABEL), value)
    }
}

fn keyed(key: &[u8], value: &[u8]) -> Vec<u8> {
    let mut mac =
        <Hmac<Sha256> as MacKeyInit>::new_from_slice(key).expect("HMAC takes a key of any length");
    mac.update(value);
    mac.finalize().into_bytes().to_vec()
}

#[derive(Clone)]
pub struct Keyring {
    current: Key,
    old: Option<Key>,
}

impl Keyring {
    /// # Errors
    ///
    /// When a key is not 32 base64 bytes, an id is empty, or both ids are the same.
    pub fn new(id: &str, key: &str, old: Option<(&str, &str)>) -> Result<Self, InvalidKey> {
        let current = Key::new(id, key)?;
        let old = old.map(|(id, key)| Key::new(id, key)).transpose()?;
        if old.as_ref().is_some_and(|old| old.id == current.id) {
            return Err(InvalidKey);
        }
        Ok(Self { current, old })
    }

    fn keys(&self) -> impl Iterator<Item = &Key> {
        once(&self.current).chain(&self.old)
    }

    /// Returns `key id length | key id | nonce | ciphertext`, readable only with
    /// the same `context`.
    ///
    /// # Panics
    ///
    /// Only if the value is too large for the cipher, far beyond any secret kept here.
    #[must_use]
    pub fn encrypt(&self, plain: &[u8], context: &str) -> Vec<u8> {
        let nonce: [u8; NONCE_LENGTH] = random();
        let sealed = self
            .current
            .cipher()
            .encrypt(
                &XNonce::from(nonce),
                Payload {
                    msg: plain,
                    aad: context.as_bytes(),
                },
            )
            .expect("a short secret always encrypts");
        let id = self.current.id.as_bytes();
        let id_length = u8::try_from(id.len()).expect("checked when the key was read");
        [&[id_length][..], id, &nonce, &sealed].concat()
    }

    #[must_use]
    pub fn decrypt(&self, sealed: &[u8], context: &str) -> Option<Vec<u8>> {
        let (id, rest) = split_id(sealed)?;
        let key = self.keys().find(|key| key.id.as_bytes() == id)?;
        let (nonce, ciphertext) = rest.split_at_checked(NONCE_LENGTH)?;
        let nonce = <[u8; NONCE_LENGTH]>::try_from(nonce).ok()?;
        key.cipher()
            .decrypt(
                &XNonce::from(nonce),
                Payload {
                    msg: ciphertext,
                    aad: context.as_bytes(),
                },
            )
            .ok()
    }

    #[must_use]
    pub fn is_current(&self, sealed: &[u8]) -> bool {
        split_id(sealed).is_some_and(|(id, _)| id == self.current.id.as_bytes())
    }

    #[must_use]
    pub fn hash(&self, value: &[u8]) -> (String, Vec<u8>) {
        (self.current.id.clone(), self.current.hash(value))
    }

    #[must_use]
    pub fn hashes(&self, value: &[u8]) -> Vec<(String, Vec<u8>)> {
        self.keys()
            .map(|key| (key.id.clone(), key.hash(value)))
            .collect()
    }
}

fn split_id(sealed: &[u8]) -> Option<(&[u8], &[u8])> {
    let (length, rest) = sealed.split_first()?;
    rest.split_at_checked(usize::from(*length))
}
