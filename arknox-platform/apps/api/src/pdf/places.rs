//! Names of countries and Indian states on documents.
//!
//! One file per document language in `templates/pdf/places`. The country names are Unicode CLDR's, the source the admin app
//! uses too; the states are its `state_*` messages. Rows keep the codes; only what is printed
//! has names.

use std::{collections::HashMap, sync::OnceLock};

use serde::Deserialize;

use super::labels::Language;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Places {
    /// By GST state code.
    states: HashMap<String, String>,
    /// By ISO 3166 code.
    countries: HashMap<String, String>,
}

fn places(language: Language) -> &'static Places {
    static PLACES: OnceLock<[Places; 3]> = OnceLock::new();
    let all = PLACES.get_or_init(|| {
        [
            include_str!("../../templates/pdf/places/en.json"),
            include_str!("../../templates/pdf/places/hi.json"),
            include_str!("../../templates/pdf/places/ar.json"),
        ]
        .map(|json| serde_json::from_str(json).expect("place names are valid"))
    });
    &all[language as usize]
}

/// The country's name, or the code itself when there is none.
#[must_use]
pub fn country(language: Language, code: &str) -> &str {
    places(language)
        .countries
        .get(code)
        .map_or(code, String::as_str)
}

/// An Indian state's name by its GST code, without the code.
#[must_use]
pub fn state(language: Language, code: &str) -> Option<&str> {
    places(language).states.get(code).map(String::as_str)
}

/// An Indian state as `Tripura (16)`; elsewhere the region as staff entered it.
#[must_use]
pub fn region(language: Language, country: &str, region: &str) -> String {
    let state = (country == "IN")
        .then(|| places(language).states.get(region))
        .flatten();
    state.map_or_else(|| region.to_owned(), |name| format!("{name} ({region})"))
}

/// The parts of an address line that are filled in, with the language's comma.
#[must_use]
pub fn joined(language: Language, parts: &[&str]) -> String {
    let filled: Vec<&str> = parts
        .iter()
        .copied()
        .filter(|part| !part.is_empty())
        .collect();
    filled.join(if language == Language::Ar {
        "، "
    } else {
        ", "
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{clients::is_indian_state, pdf::latex::Document};

    #[test]
    fn places_print_in_the_documents_language() {
        assert_eq!(region(Language::En, "IN", "16"), "Tripura (16)");
        assert_eq!(region(Language::Hi, "IN", "16"), "त्रिपुरा (16)");
        assert_eq!(region(Language::Ar, "IN", "16"), "تريبورا (16)");
        assert_eq!(region(Language::En, "AE", "Dubai"), "Dubai");
        assert_eq!(region(Language::En, "IN", ""), "");
        assert_eq!(country(Language::Hi, "IN"), "भारत");
        assert_eq!(country(Language::En, "ZZ"), "ZZ");
        assert_eq!(joined(Language::En, &["", "Dubai", "x"]), "Dubai, x");
        assert_eq!(joined(Language::Ar, &["أ", "ب"]), "أ، ب");
    }

    #[test]
    fn every_language_names_every_place_in_letters_the_fonts_hold() {
        let codes = |map: &HashMap<String, String>| {
            let mut codes: Vec<String> = map.keys().cloned().collect();
            codes.sort();
            codes
        };
        let english = places(Language::En);
        for code in 0..100 {
            let code = format!("{code:02}");
            assert_eq!(
                english.states.contains_key(&code),
                is_indian_state(&code),
                "{code}"
            );
        }
        for language in Language::ALL {
            let places = places(language);
            assert_eq!(codes(&places.states), codes(&english.states));
            assert_eq!(codes(&places.countries), codes(&english.countries));
            let mut doc = Document::new();
            for name in places.states.values().chain(places.countries.values()) {
                doc.text(name);
            }
            assert!(doc.finish().is_ok());
        }
    }
}
