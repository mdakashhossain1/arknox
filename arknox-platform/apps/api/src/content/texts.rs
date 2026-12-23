//! The words of a content item, per language.
//!
//! English is required; Hindi and Arabic are
//! optional and never machine-translated. An empty translation is left out, and the public
//! API falls back to English for it.

use std::collections::BTreeMap;

use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::Value;

use crate::{pdf::labels::Language, rich_text};

/// Words by language code (`en`, `hi`, `ar`).
pub type Texts<T> = BTreeMap<String, T>;

/// One language's words of an item.
pub trait Translation: Sized + Clone + Serialize + DeserializeOwned {
    /// The words cleaned, or `None` when they are not acceptable.
    fn clean(&self) -> Option<Self>;
    /// Nothing is written in any field.
    fn blank(&self) -> bool;
}

/// A single line: trimmed, between `min` and `max` characters, no control characters.
#[must_use]
pub fn line(value: &str, min: usize, max: usize) -> Option<String> {
    let value = value.trim();
    let count = value.chars().count();
    ((min..=max).contains(&count) && !value.chars().any(char::is_control)).then(|| value.to_owned())
}

/// Text that may run over several lines: `\r\n` becomes `\n`, trimmed, no other control
/// characters.
#[must_use]
pub fn paragraph(value: &str, min: usize, max: usize) -> Option<String> {
    let value = value.replace("\r\n", "\n");
    let value = value.trim();
    let count = value.chars().count();
    ((min..=max).contains(&count)
        && !value
            .chars()
            .any(|character| character.is_control() && character != '\n'))
    .then(|| value.to_owned())
}

/// The texts cleaned: English must be given and acceptable; another language is kept when
/// anything is written in it, and must then be acceptable too. Unknown languages refuse.
#[must_use]
pub fn clean<T: Translation>(input: &Texts<T>) -> Option<Texts<T>> {
    if !input.keys().all(|key| Language::from_code(key).is_some()) {
        return None;
    }
    let mut clean = Texts::new();
    for language in Language::ALL {
        match input.get(language.code()) {
            None if language == Language::En => return None,
            Some(text) if text.blank() && language != Language::En => {}
            Some(text) => {
                clean.insert(language.code().to_owned(), text.clean()?);
            }
            None => {}
        }
    }
    Some(clean)
}

/// The stored texts; anything malformed reads as missing.
#[must_use]
pub fn stored<T: Translation>(value: &Value) -> Texts<T> {
    serde_json::from_value(value.clone()).unwrap_or_default()
}

/// The words in `language`, or in English when there are none, with the language given.
#[must_use]
pub fn pick<T: Clone>(texts: &Texts<T>, language: Language) -> Option<(Language, T)> {
    texts
        .get(language.code())
        .map(|text| (language, text.clone()))
        .or_else(|| {
            texts
                .get(Language::En.code())
                .map(|text| (Language::En, text.clone()))
        })
}

/// The languages an item is written in, English first.
#[must_use]
pub fn languages<T>(texts: &Texts<T>) -> Vec<&'static str> {
    Language::ALL
        .into_iter()
        .map(Language::code)
        .filter(|code| texts.contains_key(*code))
        .collect()
}

/// The English words, for lists in the admin.
#[must_use]
pub fn english<T: Translation + Default>(value: &Value) -> T {
    stored::<T>(value)
        .remove(Language::En.code())
        .unwrap_or_default()
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PostText {
    pub title: String,
    pub excerpt: String,
    /// Rich text from the editor, cleaned by [`rich_text::clean`].
    pub body: String,
    pub seo_title: String,
    pub seo_description: String,
}

impl Translation for PostText {
    fn clean(&self) -> Option<Self> {
        let body = rich_text::clean(&self.body);
        if body.is_empty() || body.chars().count() > rich_text::MAX_LENGTH {
            return None;
        }
        Some(Self {
            title: line(&self.title, 1, 150)?,
            excerpt: paragraph(&self.excerpt, 0, 300)?,
            body,
            seo_title: line(&self.seo_title, 0, 70)?,
            seo_description: line(&self.seo_description, 0, 160)?,
        })
    }

    fn blank(&self) -> bool {
        self.title.trim().is_empty()
            && self.excerpt.trim().is_empty()
            && rich_text::clean(&self.body).is_empty()
            && self.seo_title.trim().is_empty()
            && self.seo_description.trim().is_empty()
    }
}

/// The name of a blog category or of a FAQ group.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct NameText {
    pub name: String,
}

impl Translation for NameText {
    fn clean(&self) -> Option<Self> {
        Some(Self {
            name: line(&self.name, 1, 100)?,
        })
    }

    fn blank(&self) -> bool {
        self.name.trim().is_empty()
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct FaqText {
    pub question: String,
    pub answer: String,
}

impl Translation for FaqText {
    fn clean(&self) -> Option<Self> {
        Some(Self {
            question: line(&self.question, 1, 300)?,
            answer: paragraph(&self.answer, 1, 3000)?,
        })
    }

    fn blank(&self) -> bool {
        self.question.trim().is_empty() && self.answer.trim().is_empty()
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TestimonialText {
    /// The person's role and company, such as "Founder, Asha Studio".
    pub role: String,
    pub quote: String,
}

impl Translation for TestimonialText {
    fn clean(&self) -> Option<Self> {
        Some(Self {
            role: line(&self.role, 0, 100)?,
            quote: paragraph(&self.quote, 1, 1000)?,
        })
    }

    fn blank(&self) -> bool {
        self.role.trim().is_empty() && self.quote.trim().is_empty()
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PortfolioText {
    pub title: String,
    pub description: String,
}

impl Translation for PortfolioText {
    fn clean(&self) -> Option<Self> {
        Some(Self {
            title: line(&self.title, 1, 150)?,
            description: paragraph(&self.description, 0, 2000)?,
        })
    }

    fn blank(&self) -> bool {
        self.title.trim().is_empty() && self.description.trim().is_empty()
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct BannerText {
    pub title: String,
    pub text: String,
    /// The words of the banner's button; the website uses its own when empty.
    pub link_label: String,
}

impl Translation for BannerText {
    fn clean(&self) -> Option<Self> {
        Some(Self {
            title: line(&self.title, 1, 100)?,
            text: paragraph(&self.text, 0, 300)?,
            link_label: line(&self.link_label, 0, 40)?,
        })
    }

    fn blank(&self) -> bool {
        self.title.trim().is_empty() && self.text.trim().is_empty() && self.link_label.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn faq(question: &str, answer: &str) -> FaqText {
        FaqText {
            question: question.to_owned(),
            answer: answer.to_owned(),
        }
    }

    #[test]
    fn english_is_required_and_blank_translations_are_dropped() {
        let mut input = Texts::new();
        input.insert("hi".to_owned(), faq("प्रश्न", "उत्तर"));
        assert_eq!(clean(&input), None);
        input.insert("en".to_owned(), faq("  Question ", "Answer\r\nline two"));
        input.insert("ar".to_owned(), faq(" ", ""));
        let clean = clean(&input).unwrap();
        assert_eq!(clean.keys().collect::<Vec<_>>(), ["en", "hi"]);
        assert_eq!(clean["en"].question, "Question");
        assert_eq!(clean["en"].answer, "Answer\nline two");
    }

    #[test]
    fn half_written_translations_and_unknown_languages_refuse() {
        let mut input = Texts::new();
        input.insert("en".to_owned(), faq("Question", "Answer"));
        input.insert("ar".to_owned(), faq("سؤال", ""));
        assert_eq!(clean(&input), None);
        input.remove("ar");
        input.insert("fr".to_owned(), faq("Question", "Réponse"));
        assert_eq!(clean(&input), None);
    }

    #[test]
    fn a_line_takes_no_control_characters() {
        assert_eq!(line("a\u{0}b", 1, 10), None);
        assert_eq!(line("two\nlines", 1, 20), None);
        assert_eq!(
            paragraph("two\nlines", 1, 20).as_deref(),
            Some("two\nlines")
        );
        assert_eq!(line("toolong", 1, 3), None);
    }

    #[test]
    fn post_bodies_are_cleaned_to_editor_markup() {
        let post = PostText {
            title: "Hello".to_owned(),
            body: "<p onclick=\"x()\">Hi<script>alert(1)</script></p>".to_owned(),
            ..PostText::default()
        };
        assert_eq!(post.clean().unwrap().body, "<p>Hi</p>");
        let empty = PostText {
            title: "Hello".to_owned(),
            body: "<p></p>".to_owned(),
            ..PostText::default()
        };
        assert_eq!(empty.clean(), None);
    }

    #[test]
    fn missing_languages_fall_back_to_english() {
        let mut texts = Texts::new();
        texts.insert("en".to_owned(), faq("Q", "A"));
        let (language, text) = pick(&texts, Language::Hi).unwrap();
        assert_eq!((language, text.question.as_str()), (Language::En, "Q"));
        assert_eq!(languages(&texts), ["en"]);
    }
}
