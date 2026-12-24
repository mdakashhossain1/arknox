//! Rich text from the editor, as LaTeX.
//!
//! The HTML is cleaned again first, so only the editor's own tags are left. Each tag maps to
//! one fixed LaTeX form, every text goes through [`Document::text`], tags that do not close
//! are closed at the end and stray closing tags are ignored, so braces always balance.
//! Underlining is put on each text rather than around it, so it wraps with the line and never
//! holds a paragraph.

use super::latex::Document;
use crate::rich_text;

/// Lists deeper than this are flattened.
const MAX_DEPTH: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tag {
    Paragraph,
    Heading,
    Subheading,
    Strong,
    Emphasis,
    Underline,
    Bullets,
    Numbers,
    Item,
    Quote,
    Link,
    /// A list or item past the depth limit: printed as plain paragraphs.
    Flat,
}

impl Tag {
    fn named(name: &str) -> Option<Self> {
        Some(match name {
            "p" => Self::Paragraph,
            "h2" => Self::Heading,
            "h3" => Self::Subheading,
            "strong" => Self::Strong,
            "em" => Self::Emphasis,
            "u" => Self::Underline,
            "ul" => Self::Bullets,
            "ol" => Self::Numbers,
            "li" => Self::Item,
            "blockquote" => Self::Quote,
            "a" => Self::Link,
            _ => return None,
        })
    }

    const fn close(self) -> &'static str {
        match self {
            Self::Paragraph | Self::Flat => "\\par\n",
            Self::Heading | Self::Subheading => "}\\par\n",
            Self::Strong | Self::Emphasis | Self::Link => "}",
            Self::Underline => "",
            // Lists end only once an item began them; see `Writer::pop`.
            Self::Bullets => "\\end{itemize}\n",
            Self::Numbers => "\\end{enumerate}\n",
            Self::Item => "\n",
            Self::Quote => "\\end{quote}\n",
        }
    }
}

fn decode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let end = rest.find(';').filter(|end| *end <= 10);
        let decoded = end.and_then(|end| {
            let name = &rest[1..end];
            let c = match name {
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                "nbsp" => Some('\u{A0}'),
                _ => name
                    .strip_prefix("#x")
                    .or_else(|| name.strip_prefix("#X"))
                    .and_then(|hex| u32::from_str_radix(hex, 16).ok())
                    .or_else(|| name.strip_prefix('#').and_then(|dec| dec.parse().ok()))
                    .and_then(char::from_u32),
            };
            c.map(|c| (c, end))
        });
        if let Some((c, end)) = decoded {
            out.push(c);
            rest = &rest[end + 1..];
        } else {
            out.push('&');
            rest = &rest[1..];
        }
    }
    out.push_str(rest);
    out
}

fn href(tag: &str) -> Option<String> {
    let start = tag.find("href=\"")? + 6;
    let end = tag[start..].find('"')? + start;
    Some(decode(&tag[start..end]))
}

struct Open {
    tag: Tag,
    /// For a list: whether an item has begun its environment.
    begun: bool,
}

struct Writer<'a> {
    doc: &'a mut Document,
    open: Vec<Open>,
    lists: usize,
}

const fn block(tag: Tag) -> bool {
    !matches!(
        tag,
        Tag::Strong | Tag::Emphasis | Tag::Underline | Tag::Link
    )
}

impl Writer<'_> {
    fn top(&self) -> Option<Tag> {
        self.open.last().map(|open| open.tag)
    }

    fn underlined(&self) -> bool {
        self.open.iter().any(|open| open.tag == Tag::Underline)
    }

    /// Ends the open link, wherever it is, before a block: a paragraph cannot sit inside an
    /// argument (`\href`). Bold and italic inside the link go on after it.
    fn end_link(&mut self) {
        let Some(at) = self.open.iter().position(|open| open.tag == Tag::Link) else {
            return;
        };
        let inside: Vec<Tag> = self.open[at + 1..].iter().map(|open| open.tag).collect();
        while self.open.len() > at {
            self.pop();
        }
        for tag in inside {
            self.start(tag, "");
        }
    }

    /// The words of the page. White space alone is still the space between two words.
    fn text(&mut self, text: &str) {
        if self.in_bare_list() {
            return;
        }
        if text.trim().is_empty() {
            let space = if text.contains('\u{A0}') { "~" } else { " " };
            self.doc.markup(space);
        } else if self.underlined() {
            self.doc.underlined(text);
        } else {
            self.doc.text(text);
        }
    }

    /// Text or a break straight inside a list, before or between items, has nowhere to go.
    fn in_bare_list(&self) -> bool {
        matches!(self.top(), Some(Tag::Bullets | Tag::Numbers))
    }

    fn start(&mut self, tag: Tag, raw: &str) {
        let tag = match tag {
            Tag::Bullets | Tag::Numbers if self.lists >= MAX_DEPTH => Tag::Flat,
            Tag::Item if !matches!(self.top(), Some(Tag::Bullets | Tag::Numbers)) => Tag::Flat,
            other => other,
        };
        if block(tag) {
            self.end_link();
        }
        match tag {
            Tag::Paragraph | Tag::Flat => {
                self.doc.markup("\\par ");
            }
            Tag::Heading => {
                self.doc
                    .markup("\\par{\\large\\bfseries\\color{ArknoxBrand}");
            }
            Tag::Subheading => {
                self.doc.markup("\\par{\\bfseries ");
            }
            Tag::Strong => {
                self.doc.markup("{\\bfseries{}");
            }
            Tag::Emphasis => {
                self.doc.markup("{\\itshape{}");
            }
            Tag::Underline | Tag::Bullets | Tag::Numbers => {}
            Tag::Item => {
                if let Some(list) = self.open.last_mut() {
                    if !list.begun {
                        list.begun = true;
                        self.doc.markup(if list.tag == Tag::Bullets {
                            "\\begin{itemize}\n"
                        } else {
                            "\\begin{enumerate}[label=\\arabic*.]\n"
                        });
                    }
                }
                self.doc.markup("\\item ");
            }
            Tag::Quote => {
                self.doc.markup("\\begin{quote}\n");
            }
            Tag::Link => {
                match href(raw) {
                    Some(url) => self.doc.markup("\\href{").url(&url).markup("}{"),
                    // A link without a target is only its text.
                    None => self.doc.markup("{"),
                };
            }
        }
        if matches!(tag, Tag::Bullets | Tag::Numbers) {
            self.lists += 1;
        }
        self.open.push(Open { tag, begun: false });
    }

    fn end(&mut self, tag: Tag) {
        let Some(at) = self.open.iter().rposition(|open| {
            open.tag == tag
                || (open.tag == Tag::Flat && matches!(tag, Tag::Bullets | Tag::Numbers | Tag::Item))
        }) else {
            return;
        };
        while self.open.len() > at {
            self.pop();
        }
    }

    fn pop(&mut self) {
        if let Some(open) = self.open.pop() {
            if matches!(open.tag, Tag::Bullets | Tag::Numbers) {
                self.lists -= 1;
                if !open.begun {
                    return;
                }
            }
            self.doc.markup(open.tag.close());
        }
    }
}

/// The top-level blocks of cleaned rich text, one after the other.
fn blocks(html: &str) -> Vec<&str> {
    let mut blocks = Vec::new();
    let (mut start, mut depth, mut at) = (0, 0_usize, 0);
    while let Some(open) = html[at..].find('<').map(|found| at + found) {
        let Some(close) = html[open..].find('>').map(|found| open + found + 1) else {
            break;
        };
        at = close;
        let raw = &html[open + 1..close - 1];
        let name = raw.trim_start_matches('/');
        let name = &name[..name
            .find(|c: char| !c.is_ascii_alphanumeric())
            .unwrap_or(name.len())];
        if !Tag::named(name).is_some_and(block) {
            continue;
        }
        if !raw.starts_with('/') {
            depth += 1;
        } else if depth > 0 {
            depth -= 1;
            if depth == 0 {
                blocks.push(&html[start..close]);
                start = close;
            }
        }
    }
    blocks.push(&html[start..]);
    blocks.retain(|block| !block.is_empty());
    blocks
}

/// Writes the rich text into the document. In a right-to-left document a block without
/// Arabic, such as terms in English, is set left to right as a whole.
pub fn write(doc: &mut Document, html: &str) {
    let cleaned = rich_text::clean(html);
    if !doc.is_rtl() {
        write_cleaned(doc, &cleaned);
        return;
    }
    for block in blocks(&cleaned) {
        if doc.turns(block) && !block.trim().is_empty() {
            doc.begin_ltr();
            write_cleaned(doc, block);
            doc.end_ltr();
        } else {
            write_cleaned(doc, block);
        }
    }
}

fn write_cleaned(doc: &mut Document, cleaned: &str) {
    let mut writer = Writer {
        doc,
        open: Vec::new(),
        lists: 0,
    };
    let mut rest = cleaned;
    while !rest.is_empty() {
        let next = rest.find('<').unwrap_or(rest.len());
        if next > 0 {
            writer.text(&decode(&rest[..next]).replace(['\n', '\r'], " "));
        }
        rest = &rest[next..];
        let Some(close) = rest.find('>') else {
            break;
        };
        let raw = &rest[1..close];
        rest = &rest[close + 1..];
        let (closing, body) = raw
            .strip_prefix('/')
            .map_or((false, raw), |body| (true, body));
        let name: String = body
            .chars()
            .take_while(char::is_ascii_alphanumeric)
            .collect::<String>()
            .to_ascii_lowercase();
        if name == "br" {
            if !writer.in_bare_list() {
                writer.doc.markup("\\leavevmode\\newline{}");
            }
            continue;
        }
        if let Some(tag) = Tag::named(&name) {
            if closing {
                writer.end(tag);
            } else {
                writer.start(tag, raw);
            }
        }
    }
    while !writer.open.is_empty() {
        writer.pop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn latex(html: &str) -> String {
        let mut doc = Document::new();
        write(&mut doc, html);
        doc.finish().unwrap()
    }

    #[test]
    fn tags_become_fixed_forms() {
        assert_eq!(
            latex("<p>Hi <strong>there</strong> &amp; <em>you</em></p>"),
            "\\par Hi {\\bfseries{}there} \\& {\\itshape{}you}\\par\n"
        );
        assert_eq!(
            latex("<ul><li>a</li><li>b</li></ul>"),
            "\\begin{itemize}\n\\item a\n\\item b\n\\end{itemize}\n"
        );
        assert_eq!(
            latex("<h2>T</h2>"),
            "\\par{\\large\\bfseries\\color{ArknoxBrand}T}\\par\n"
        );
    }

    #[test]
    fn text_and_links_cannot_break_out() {
        assert_eq!(
            latex("<p>\\input{x} &lt;/p&gt; }</p>"),
            "\\par \\textbackslash{}input\\{x\\} </p> \\}\\par\n"
        );
        assert_eq!(
            latex("<a href=\"https://x.org/a b}{\\x%20#y\">l</a>"),
            "\\href{https://x.org/a\\%20b\\%7D\\%7B\\%5Cx\\%20\\#y}{l}"
        );
    }

    #[test]
    fn unbalanced_markup_still_balances() {
        assert_eq!(latex("<p><strong>open"), "\\par {\\bfseries{}open}\\par\n");
        // The parser turns a stray closing tag into an empty paragraph.
        assert_eq!(latex("text</strong></p>"), "text\\par \\par\n");
    }

    #[test]
    fn blocks_inside_inline_tags_and_bare_lists_still_compile() {
        assert_eq!(
            latex("<u>a<ul><li>b</li></ul></u>"),
            "\\uline{a}\\begin{itemize}\n\\item \\uline{b}\n\\end{itemize}\n"
        );
        assert_eq!(latex("<ul></ul>"), "");
        assert_eq!(
            latex("<ul>x<br><li>a</li></ul>"),
            "\\begin{itemize}\n\\item a\n\\end{itemize}\n"
        );
        assert_eq!(
            latex("<a href=\"https://x.org/?a=1&amp;b=2\">l</a>"),
            "\\href{https://x.org/?a=1\\&b=2}{l}"
        );
    }

    #[test]
    fn spaces_between_formatted_words_stay() {
        assert_eq!(
            latex("<p><strong>Total</strong> <em>cost</em>&nbsp;<u>due</u></p>"),
            "\\par {\\bfseries{}Total} {\\itshape{}cost}~\\uline{due}\\par\n"
        );
        assert_eq!(
            latex("<strong>a</strong> <em> b</em>"),
            "{\\bfseries{}a} {\\itshape{} b}"
        );
    }

    #[test]
    fn underlines_and_links_never_hold_a_paragraph() {
        assert_eq!(
            latex("<u><strong><p>x</p></strong></u>"),
            "{\\bfseries{}\\par \\uline{x}\\par\n}"
        );
        assert_eq!(
            latex("<a href=\"https://x.org\"><strong>a<p>b</p></strong></a>"),
            "\\href{https://x.org}{{\\bfseries{}a}}{\\bfseries{}\\par b\\par\n}"
        );
        // Scripts whose words the underline would cut keep their words without it.
        assert_eq!(
            latex("<p><u>कुल राशि</u></p>"),
            "\\par {\\ArknoxDevaFont{}कुल राशि}\\par\n"
        );
    }

    #[test]
    fn deep_lists_are_flattened() {
        let out =
            latex("<ul><li>1<ul><li>2<ul><li>3<ul><li>4</li></ul></li></ul></li></ul></li></ul>");
        assert_eq!(out.matches("\\begin{itemize}").count(), 3);
        assert_eq!(out.matches("\\end{itemize}").count(), 3);
        assert!(out.contains("\\par 4"));
    }

    #[test]
    fn text_without_arabic_keeps_its_order_in_an_arabic_document() {
        let latex = |html: &str| {
            let mut doc = Document::new();
            doc.begin_rtl();
            write(&mut doc, html);
            doc.end_rtl();
            doc.finish().unwrap()
        };
        let mixed =
            latex("<p>Pay within <strong>7 days</strong> of it.</p><p>ادفع <em>now</em></p>");
        assert_eq!(mixed.matches("\\begin{LTR}").count(), 1, "{mixed}");
        let (english, arabic) = mixed.split_once("\\end{LTR}").unwrap();
        assert!(
            english.ends_with("\\par Pay within {\\bfseries{}7 days} of it.\\par\n"),
            "{english}"
        );
        assert!(arabic.contains("ادفع"));
        let list = "<ul><li>a</li><li><p>b</p></li></ul>";
        assert_eq!(blocks(&format!("{list}<p>x</p>y")), [list, "<p>x</p>", "y"]);
        assert!(!latex("<p>ادفع خلال <strong>7 days</strong></p>").contains("LTR}"));
    }
}
