//! The only way to put text into a LaTeX document.
//!
//! Template markup is `&'static str`, so a value can never be pasted into it; every value
//! goes through [`Document::text`], which escapes it and picks the font for each script.

use std::{collections::BTreeSet, fmt::Write as _};

/// Characters no font in the document covers. `XeTeX` would drop them silently.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unsupported(pub Vec<char>);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Class {
    /// Letters and digits set in the main font (Noto Sans).
    Latin,
    /// Punctuation and signs, also in the main font; they take the direction around them.
    Neutral,
    Devanagari,
    Arabic,
    Space,
}

/// The classes follow what the bundled Noto fonts cover, regular and bold (checked against
/// `fc-query` for Debian's `fonts-noto-core`; `fonts_cover_every_accepted_character` repeats it).
fn class(c: char) -> Option<Class> {
    let code = u32::from(c);
    match code {
        0x09 | 0x20 | 0xA0 => Some(Class::Space),
        0x21..=0x7E | 0xA1..=0x24F if c.is_alphanumeric() => Some(Class::Latin),
        // Combining accents stay with the letter before them.
        0x300..=0x36F => Some(Class::Latin),
        0x21..=0x7E | 0xA1..=0x24F | 0x2010..=0x205E | 0x20A0..=0x20BF | 0x2122 => {
            Some(Class::Neutral)
        }
        0x900..=0x97F | 0xA8E0..=0xA8FF | 0x1CD0..=0x1CF6 | 0x1CF8..=0x1CF9 | 0x200C | 0x200D => {
            Some(Class::Devanagari)
        }
        0x600..=0x604
        | 0x606..=0x61B
        | 0x61E..=0x6FF
        | 0x750..=0x77F
        | 0x8A0
        | 0x8A2..=0x8AC
        | 0x8E4..=0x8FE
        | 0xFB50..=0xFBC1
        | 0xFBD3..=0xFD3F
        | 0xFD50..=0xFD8F
        | 0xFD92..=0xFDC7
        | 0xFDF0..=0xFDFD
        | 0xFE70..=0xFE74
        | 0xFE76..=0xFEFC => Some(Class::Arabic),
        _ => None,
    }
}

/// Dropped before anything else: control characters and every bidi control, so text cannot
/// reorder what is printed around it.
fn dropped(c: char) -> bool {
    matches!(
        u32::from(c),
        0x00..=0x08
            | 0x0B..=0x1F
            | 0x7F..=0x9F
            | 0x061C
            | 0x200E
            | 0x200F
            | 0x202A..=0x202E
            | 0x2066..=0x2069
            | 0xFEFF
    )
}

/// Signs that belong to the number or word right after them.
const fn prefix(c: char) -> bool {
    matches!(
        c,
        '+' | '-' | '\u{2212}' | '#' | '$' | '\u{20B9}' | '\u{20AC}' | '\u{A3}' | '\u{A5}'
    )
}

/// A longer run of Latin text without a space may break anywhere, as it can be wider than its
/// table column.
const LONG_WORD: usize = 24;

/// Where such a break may come: before every character of a long word but the first. An accent
/// stays with its letter.
fn word_breaks(run: &[(char, Class)]) -> Vec<bool> {
    let mut breaks = vec![false; run.len()];
    let mut start = 0;
    for word in run.split(|(_, class)| !matches!(class, Class::Latin | Class::Neutral)) {
        if word.len() > LONG_WORD {
            for (index, (c, _)) in word.iter().enumerate().skip(1) {
                breaks[start + index] = !('\u{300}'..='\u{36F}').contains(c);
            }
        }
        start += word.len() + 1;
    }
    breaks
}

const fn left_to_right(class: Class) -> bool {
    matches!(class, Class::Latin | Class::Devanagari)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Font {
    Latin,
    Devanagari,
    Arabic,
}

const fn font(class: Class) -> Option<Font> {
    match class {
        Class::Latin | Class::Neutral => Some(Font::Latin),
        Class::Devanagari => Some(Font::Devanagari),
        Class::Arabic => Some(Font::Arabic),
        Class::Space => None,
    }
}

const fn font_command(font: Font) -> &'static str {
    match font {
        Font::Latin => "{\\ArknoxLatinFont{}",
        Font::Devanagari => "{\\ArknoxDevaFont{}",
        Font::Arabic => "{\\ArknoxArabicFont{}",
    }
}

/// Where a run of the other direction starting at `at` ends, if one starts there. In
/// left-to-right text that is Arabic, with the digits and punctuation between its words and
/// the digits right after it. In right-to-left text it is Latin and Devanagari, with what
/// lies between them and a sign right before them. Close to what the Unicode bidi algorithm
/// does for such text.
fn other_run(chars: &[(char, Class)], at: usize, rtl: bool) -> Option<usize> {
    let (first, kind) = chars[at];
    let mut end;
    if rtl {
        let starts = left_to_right(kind)
            || (prefix(first)
                && chars
                    .get(at + 1)
                    .is_some_and(|(_, next)| left_to_right(*next)));
        if !starts {
            return None;
        }
        end = at + 1;
        let mut open = 0_u32;
        for (index, &(c, class)) in chars.iter().enumerate().skip(at + 1) {
            match (c, class) {
                (_, Class::Arabic) => break,
                (_, class) if left_to_right(class) => end = index + 1,
                ('%', _) if index == end => end = index + 1,
                ('(' | '[', _) => open += 1,
                // A bracket closing one opened inside the run belongs to it.
                (')' | ']', _) if open > 0 => {
                    open -= 1;
                    end = index + 1;
                }
                _ => {}
            }
        }
    } else {
        if kind != Class::Arabic {
            return None;
        }
        end = at + 1;
        for (index, &(c, class)) in chars.iter().enumerate().skip(at + 1) {
            if class == Class::Arabic || c.is_ascii_digit() {
                end = index + 1;
            } else if !joins_arabic(c) {
                break;
            }
        }
    }
    Some(end)
}

/// Digits and punctuation between two Arabic words stay with them, so a right-to-left run
/// is not broken in two.
const fn joins_arabic(c: char) -> bool {
    matches!(
        c,
        ' ' | '\u{A0}' | '0'..='9' | '.' | ',' | ':' | ';' | '-' | '/' | '(' | ')'
    )
}

const fn mirrored(c: char) -> char {
    match c {
        '(' => ')',
        ')' => '(',
        '[' => ']',
        ']' => '[',
        '{' => '}',
        '}' => '{',
        '<' => '>',
        '>' => '<',
        '\u{AB}' => '\u{BB}',
        '\u{BB}' => '\u{AB}',
        _ => c,
    }
}

fn escape_into(out: &mut String, c: char) {
    match c {
        '\\' => out.push_str("\\textbackslash{}"),
        '{' => out.push_str("\\{"),
        '}' => out.push_str("\\}"),
        '$' => out.push_str("\\$"),
        '&' => out.push_str("\\&"),
        '#' => out.push_str("\\#"),
        '^' => out.push_str("\\textasciicircum{}"),
        '_' => out.push_str("\\_"),
        '%' => out.push_str("\\%"),
        '~' => out.push_str("\\textasciitilde{}"),
        '[' => out.push_str("{[}"),
        ']' => out.push_str("{]}"),
        '*' => out.push_str("{*}"),
        '\u{A0}' => out.push('~'),
        _ => out.push(c),
    }
}

/// A LaTeX document under construction.
#[derive(Debug, Default)]
pub struct Document {
    out: String,
    rtl: bool,
    unsupported: BTreeSet<char>,
}

impl Document {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Template markup, written as it is.
    pub fn markup(&mut self, markup: &'static str) -> &mut Self {
        self.out.push_str(markup);
        self
    }

    /// Markup the program drew from numbers, such as a QR code. Never a value.
    pub(super) fn drawn(&mut self, markup: &str) -> &mut Self {
        self.out.push_str(markup);
        self
    }

    /// A link target, for `\\href{...}`. Everything outside a short safe set is
    /// percent-encoded, so it can neither end the argument nor run a command; `%` and `#`
    /// keep their meaning.
    pub fn url(&mut self, url: &str) -> &mut Self {
        for byte in url.bytes() {
            match byte {
                b'%' => self.out.push_str("\\%"),
                b'#' => self.out.push_str("\\#"),
                b'&' => self.out.push_str("\\&"),
                b'A'..=b'Z'
                | b'a'..=b'z'
                | b'0'..=b'9'
                | b'-'
                | b'.'
                | b'_'
                | b':'
                | b'/'
                | b'?'
                | b'='
                | b'@'
                | b'+'
                | b','
                | b';' => self.out.push(char::from(byte)),
                // `\\%`, so the byte survives inside another command's argument too.
                _ => {
                    let _ = write!(self.out, "\\%{byte:02X}");
                }
            }
        }
        self
    }

    /// Starts a right-to-left block; text in it is set in the Arabic font.
    pub fn begin_rtl(&mut self) -> &mut Self {
        self.out.push_str("\\begin{RTL}\\ArknoxArabicFont{}");
        self.rtl = true;
        self
    }

    pub fn end_rtl(&mut self) -> &mut Self {
        self.out.push_str("\\end{RTL}");
        self.rtl = false;
        self
    }

    #[must_use]
    pub const fn is_rtl(&self) -> bool {
        self.rtl
    }

    /// Whether `value`, with no Arabic in it, is set left to right as a whole inside the
    /// right-to-left block now open. Piece by piece its words would come out in reverse order.
    #[must_use]
    pub fn turns(&self, value: &str) -> bool {
        self.rtl && !value.chars().any(|c| class(c) == Some(Class::Arabic))
    }

    /// Starts a left-to-right block inside a right-to-left one.
    pub fn begin_ltr(&mut self) -> &mut Self {
        // Alignment and list margins again, as the cell or page around it set them for the
        // other direction.
        self.out
            .push_str("\\begin{LTR}\\raggedright\\setlist{nosep,leftmargin=*,rightmargin=0pt}\\ArknoxLatinFont{}");
        self.rtl = false;
        self
    }

    /// Ends it and goes on right to left.
    pub fn end_ltr(&mut self) -> &mut Self {
        self.out.push_str("\\end{LTR}\n");
        self.rtl = true;
        self
    }

    /// A value. Escaped, split by script. Newlines become line breaks; blank lines at the
    /// start and end are left out and several in a row count as one, since a break with no
    /// line before it stops LaTeX.
    pub fn text(&mut self, value: &str) -> &mut Self {
        let mut blank = false;
        let mut first = true;
        for line in value.split('\n') {
            let line = line.trim_end_matches('\r');
            if line.trim().is_empty() {
                blank = true;
                continue;
            }
            if !first {
                self.out.push_str("\\leavevmode\\newline{}");
                if blank {
                    self.out.push_str("\\leavevmode\\newline{}");
                }
            }
            self.line(line);
            first = false;
            blank = false;
        }
        self
    }

    /// Underlined text that wraps with the line. Only Latin text in a left-to-right document
    /// is underlined: other scripts are set in groups `\uline` cannot break, so their words
    /// are printed without it.
    pub fn underlined(&mut self, value: &str) -> &mut Self {
        let latin = !self.rtl
            && !value
                .chars()
                .any(|c| matches!(class(c), Some(Class::Devanagari | Class::Arabic)));
        if latin {
            self.markup("\\uline{").text(value).markup("}")
        } else {
            self.text(value)
        }
    }

    fn line(&mut self, line: &str) {
        let chars: Vec<(char, Class)> = line
            .chars()
            .filter(|c| !dropped(*c))
            .map(|c| if c == '\t' { ' ' } else { c })
            .filter_map(|c| {
                class(c).map_or_else(
                    || {
                        self.unsupported.insert(c);
                        None
                    },
                    |class| Some((c, class)),
                )
            })
            .collect();
        let (base, other, wrap) = if self.rtl {
            (Font::Arabic, Font::Latin, "\\ArknoxLR{")
        } else {
            (Font::Latin, Font::Arabic, "\\ArknoxArabic{")
        };
        let mut at = 0;
        let mut own = 0;
        while at < chars.len() {
            if let Some(end) = other_run(&chars, at, self.rtl) {
                self.mixed(&chars[own..at], base);
                self.out.push_str(wrap);
                self.mixed(&chars[at..end], other);
                self.out.push('}');
                at = end;
                own = end;
            } else {
                at += 1;
            }
        }
        self.mixed(&chars[own..], base);
    }

    /// Characters in their fonts; `base` is the font already selected.
    fn mixed(&mut self, run: &[(char, Class)], base: Font) {
        let mut current = base;
        let breaks = word_breaks(run);
        for (&(c, class), may_break) in run.iter().zip(breaks) {
            if let Some(wanted) = font(class) {
                if wanted != current {
                    if current != base {
                        self.out.push('}');
                    }
                    if wanted != base {
                        self.out.push_str(font_command(wanted));
                    }
                    current = wanted;
                }
            }
            if may_break && base == Font::Latin {
                self.out.push_str("\\ArknoxBreak{}");
            }
            // In right-to-left text TeX reverses the order but not the glyphs.
            let c = if base == Font::Arabic { mirrored(c) } else { c };
            escape_into(&mut self.out, c);
        }
        if current != base {
            self.out.push('}');
        }
    }

    /// The finished source.
    ///
    /// # Errors
    ///
    /// When a value held a character no font covers.
    pub fn finish(self) -> Result<String, Unsupported> {
        if self.unsupported.is_empty() {
            Ok(self.out)
        } else {
            Err(Unsupported(self.unsupported.into_iter().collect()))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(value: &str) -> String {
        let mut doc = Document::new();
        doc.text(value);
        doc.finish().unwrap()
    }

    #[test]
    fn specials_print_as_text() {
        assert_eq!(
            text(r"\input{/etc/passwd} $x$ & # ^^5c _ % ~ [a] *"),
            r"\textbackslash{}input\{/etc/passwd\} \$x\$ \& \# \textasciicircum{}\textasciicircum{}5c \_ \% \textasciitilde{} {[}a{]} {*}"
        );
        assert_eq!(
            text(r"\write18{rm -rf /}"),
            r"\textbackslash{}write18\{rm -rf /\}"
        );
        assert_eq!(text("}}}{"), r"\}\}\}\{");
    }

    #[test]
    fn markup_is_static_and_values_are_escaped() {
        let mut doc = Document::new();
        doc.markup("\\textbf{").text("}\\end{document}").markup("}");
        assert_eq!(
            doc.finish().unwrap(),
            r"\textbf{\}\textbackslash{}end\{document\}}"
        );
    }

    #[test]
    fn control_and_bidi_characters_are_dropped() {
        assert_eq!(
            text("a\u{202E}b\u{2066}c\u{0007}d\u{200F}e\u{061C}"),
            "abcde"
        );
    }

    #[test]
    fn newlines_become_breaks() {
        assert_eq!(text("a\r\nb"), r"a\leavevmode\newline{}b");
        assert_eq!(
            text("\n\na\n\n\n b\n"),
            r"a\leavevmode\newline{}\leavevmode\newline{} b"
        );
        assert_eq!(text("\n \n"), "");
        assert_eq!(text("a\tb"), "a b");
        assert_eq!(text("Cafe\u{301}"), "Cafe\u{301}");
    }

    #[test]
    fn a_very_long_word_may_break() {
        let word = "a".repeat(LONG_WORD);
        assert_eq!(text(&format!("{word} b")), format!("{word} b"));
        let long = text(&format!("to {word}_e\u{301} b"));
        assert_eq!(long.matches("\\ArknoxBreak{}").count(), LONG_WORD + 1);
        assert!(long.starts_with("to a\\ArknoxBreak{}a"));
        assert!(long.ends_with("\\ArknoxBreak{}\\_\\ArknoxBreak{}e\u{301} b"));
        assert!(rtl(&word.repeat(2)).contains("\\ArknoxBreak{}"));
    }

    #[test]
    fn scripts_get_their_fonts() {
        assert_eq!(
            text("Client: नमूना ट्रेडर्स, ₹100"),
            r"Client: {\ArknoxDevaFont{}नमूना ट्रेडर्स}, ₹100"
        );
        assert_eq!(
            text("Office مكتب 12 دبي (UAE)"),
            r"Office \ArknoxArabic{مكتب {\ArknoxLatinFont{}12 }دبي} (UAE)"
        );
        assert_eq!(
            text("Road شارع زايد 12."),
            r"Road \ArknoxArabic{شارع زايد {\ArknoxLatinFont{}12}}."
        );
    }

    fn rtl(value: &str) -> String {
        let mut doc = Document::new();
        doc.begin_rtl().text(value).end_rtl();
        doc.finish()
            .unwrap()
            .trim_start_matches(r"\begin{RTL}\ArknoxArabicFont{}")
            .trim_end_matches(r"\end{RTL}")
            .to_owned()
    }

    #[test]
    fn left_to_right_inside_right_to_left_is_isolated() {
        assert_eq!(
            rtl("المجموع INR 1,000.00"),
            r"المجموع \ArknoxLR{INR 1,000.00}"
        );
        assert_eq!(
            rtl("CGST 9% (نموذج)"),
            r"\ArknoxLR{CGST 9\%} {\ArknoxLatinFont{})}نموذج{\ArknoxLatinFont{}(}"
        );
        assert_eq!(
            rtl("Website (वेबसाइट) -INR 5"),
            r"\ArknoxLR{Website ({\ArknoxDevaFont{}वेबसाइट}) -INR 5}"
        );
        assert_eq!(rtl("الخصم -INR 5"), r"الخصم \ArknoxLR{-INR 5}");
    }

    #[test]
    fn uncovered_characters_are_reported() {
        let mut doc = Document::new();
        doc.text("ok 你好 \u{1F600}");
        assert_eq!(
            doc.finish(),
            Err(Unsupported(vec!['你', '好', '\u{1F600}']))
        );
    }

    /// Every character the builder accepts is in the font it is set in, regular and bold.
    #[test]
    #[ignore = "needs fc-query and the Noto fonts: cargo test -- --ignored"]
    fn fonts_cover_every_accepted_character() {
        fn charset(file: &str) -> BTreeSet<u32> {
            let dir = std::env::var("PDF_FONTS_DIR")
                .unwrap_or_else(|_| "/usr/share/fonts/truetype/noto".to_owned());
            let out = std::process::Command::new("fc-query")
                .args(["--format=%{charset}", &format!("{dir}/{file}")])
                .output()
                .unwrap();
            let mut set = BTreeSet::new();
            for part in String::from_utf8(out.stdout).unwrap().split_whitespace() {
                let (from, to) = part.split_once('-').unwrap_or((part, part));
                let (from, to) = (
                    u32::from_str_radix(from, 16).unwrap(),
                    u32::from_str_radix(to, 16).unwrap(),
                );
                set.extend(from..=to);
            }
            set
        }
        let fonts = [
            (Font::Latin, ["NotoSans-Regular.ttf", "NotoSans-Bold.ttf"]),
            (
                Font::Devanagari,
                [
                    "NotoSansDevanagari-Regular.ttf",
                    "NotoSansDevanagari-Bold.ttf",
                ],
            ),
            (
                Font::Arabic,
                ["NotoNaskhArabic-Regular.ttf", "NotoNaskhArabic-Bold.ttf"],
            ),
        ];
        for (font_kind, files) in fonts {
            let covered: Vec<BTreeSet<u32>> = files.iter().map(|file| charset(file)).collect();
            for c in (0..=0xFFFF).filter_map(char::from_u32) {
                if let Some(class) = class(c) {
                    if font(class) == Some(font_kind) && !dropped(c) {
                        for set in &covered {
                            assert!(set.contains(&u32::from(c)), "{:04X} missing", u32::from(c));
                        }
                    }
                }
            }
        }
    }
}
