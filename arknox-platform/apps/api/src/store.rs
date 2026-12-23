//! The store of digital products (`docs/specs/store.md`).
//!
//! Staff keep the catalog: categories, products, their pictures and their files. A client
//! organization buys products in the panel; an order is paid through billing (`orders`), and
//! its files are downloaded through short-lived single-use links (`downloads`).

pub mod catalog;
pub mod downloads;
pub mod mail;
pub mod orders;
pub mod views;

use crate::{billing::invalid, dtos::store::Localized};
use loco_rs::prelude::*;

/// A slug: lowercase letters and digits in words joined by single hyphens, 2 to 80 long.
///
/// # Errors
///
/// `invalid_slug`.
pub fn slug(value: &str) -> Result<String> {
    let value = value.trim();
    let words_ok = value.split('-').all(|word| {
        !word.is_empty()
            && word
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
    });
    if (2..=80).contains(&value.len()) && words_ok {
        Ok(value.to_owned())
    } else {
        Err(invalid("invalid_slug"))
    }
}

/// Text in three languages: English within `min..=max` characters, the others optional.
///
/// # Errors
///
/// `code` when a text is out of range or holds angle brackets (`plain` only).
pub fn localized(
    text: &Localized,
    min: usize,
    max: usize,
    plain: bool,
    code: &str,
) -> Result<(String, Option<String>, Option<String>)> {
    let check = |value: &str, min: usize| {
        let value = value.trim();
        let count = value.chars().count();
        if (min..=max).contains(&count) && !(plain && value.contains(['<', '>'])) {
            Ok(value.to_owned())
        } else {
            Err(invalid(code))
        }
    };
    let other = |value: &Option<String>| -> Result<Option<String>> {
        match value.as_deref().map(str::trim) {
            None | Some("") => Ok(None),
            Some(value) => check(value, 1).map(Some),
        }
    };
    Ok((check(&text.en, min)?, other(&text.hi)?, other(&text.ar)?))
}

/// The text in `language`, else English.
#[must_use]
pub fn pick<'a>(language: &str, en: &'a str, hi: Option<&'a str>, ar: Option<&'a str>) -> &'a str {
    let chosen = match language {
        "hi" => hi,
        "ar" => ar,
        _ => None,
    };
    chosen.filter(|text| !text.is_empty()).unwrap_or(en)
}

#[cfg(test)]
mod tests {
    use super::{pick, slug};

    #[test]
    fn slugs_are_lowercase_words_joined_by_hyphens() {
        assert_eq!(slug(" seo-kit-2027 ").unwrap(), "seo-kit-2027");
        for bad in ["SEO", "seo--kit", "-seo", "seo-", "a", "seo kit", "सेओ"] {
            assert!(slug(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_missing_translation_falls_back_to_english() {
        assert_eq!(pick("hi", "Kit", Some("किट"), None), "किट");
        assert_eq!(pick("ar", "Kit", Some("किट"), None), "Kit");
        assert_eq!(pick("hi", "Kit", Some(""), None), "Kit");
    }
}
