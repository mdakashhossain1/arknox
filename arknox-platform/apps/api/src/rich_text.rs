//! Rich text from the editor. It is cleaned on save to what the editor itself produces, so
//! nothing else is ever stored. Turning it into LaTeX comes with the PDF renderer.

use std::{
    collections::{HashMap, HashSet},
    sync::OnceLock,
};

use ammonia::{Builder, UrlRelative};

/// The largest cleaned text kept.
pub const MAX_LENGTH: usize = 100_000;

/// The tags the editor produces.
const TAGS: [&str; 12] = [
    "p",
    "br",
    "h2",
    "h3",
    "strong",
    "em",
    "u",
    "ul",
    "ol",
    "li",
    "blockquote",
    "a",
];

fn cleaner() -> &'static Builder<'static> {
    static CLEANER: OnceLock<Builder<'static>> = OnceLock::new();
    CLEANER.get_or_init(|| {
        let mut builder = Builder::empty();
        builder
            .tags(TAGS.into_iter().collect::<HashSet<_>>())
            .tag_attributes(HashMap::from([("a", HashSet::from(["href"]))]))
            .generic_attributes(HashSet::new())
            .url_schemes(HashSet::from(["http", "https", "mailto"]))
            .url_relative(UrlRelative::Deny)
            .link_rel(Some("noopener noreferrer nofollow"))
            .strip_comments(true);
        builder
    })
}

/// The text with only the allowed tags, attributes and link schemes left.
#[must_use]
pub fn clean(html: &str) -> String {
    let cleaned = cleaner().clean(html).to_string();
    if matches!(cleaned.trim(), "<p></p>" | "<p><br></p>") {
        String::new()
    } else {
        cleaned
    }
}

/// Whether the text holds one of the editor's tags; otherwise it is plain text.
#[must_use]
pub fn is_rich(text: &str) -> bool {
    text.split('<').skip(1).any(|rest| {
        let name = rest.strip_prefix('/').unwrap_or(rest);
        TAGS.iter().any(|tag| {
            name.strip_prefix(tag)
                .is_some_and(|after| after.starts_with(['>', ' ', '/']))
        })
    })
}

/// Cleaned rich text of a field that may also get plain text, whose lines become paragraphs.
#[must_use]
pub fn clean_or_wrap(text: &str) -> String {
    if is_rich(text) {
        return clean(text);
    }
    let mut paragraphs = String::new();
    for line in text.lines().filter(|line| !line.trim().is_empty()) {
        paragraphs.push_str("<p>");
        paragraphs.push_str(&ammonia::clean_text(line.trim()));
        paragraphs.push_str("</p>");
    }
    clean(&paragraphs)
}

#[cfg(test)]
mod tests {
    use super::{clean, clean_or_wrap, is_rich};

    #[test]
    fn plain_text_becomes_paragraphs() {
        assert_eq!(clean_or_wrap("<p>Hi<script>x</script></p>"), "<p>Hi</p>");
        assert_eq!(clean_or_wrap(""), "");
        assert_eq!(
            clean_or_wrap("5 < 6 & <b>\n\ntwo"),
            "<p>5 &lt; 6 &amp; &lt;b&gt;</p><p>two</p>"
        );
        assert!(!is_rich("a <pre> b <user@example.org> 1 < 2"));
        assert!(is_rich("a<br>b"));
    }

    #[test]
    fn only_editor_markup_survives() {
        assert_eq!(
            clean("<p onclick=\"x()\">Hi <script>alert(1)</script><strong>there</strong></p>"),
            "<p>Hi <strong>there</strong></p>"
        );
        assert_eq!(
            clean("<a href=\"javascript:alert(1)\">x</a>"),
            "<a rel=\"noopener noreferrer nofollow\">x</a>"
        );
        assert_eq!(
            clean("<a href=\"https://example.org\" target=\"_blank\">x</a>"),
            "<a href=\"https://example.org\" rel=\"noopener noreferrer nofollow\">x</a>"
        );
        assert_eq!(clean("<img src=x onerror=alert(1)><h1>T</h1>"), "T");
        assert_eq!(clean("<p></p>"), "");
        assert_eq!(clean("<p><br></p>"), "");
        assert_eq!(clean("<p title=\"x\" lang=\"en\">a</p>"), "<p>a</p>");
        assert_eq!(
            clean("<!-- c --><ul><li>a</li></ul>"),
            "<ul><li>a</li></ul>"
        );
    }
}
