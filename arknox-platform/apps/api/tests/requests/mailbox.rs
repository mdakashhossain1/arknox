//! Reading the mail a stubbed mailer kept.

use base64::{engine::general_purpose::STANDARD, Engine};
use loco_rs::app::AppContext;

/// Sent mail with the quoted-printable line wrapping undone.
pub fn mails(ctx: &AppContext) -> Vec<String> {
    raw_mails(ctx)
        .iter()
        .map(|message| message.replace("=\r\n", "").replace("=3D", "="))
        .collect()
}

/// The token in the last mailed link to `page`, such as `verify-email`.
pub fn link_token(ctx: &AppContext, page: &str) -> String {
    let marker = format!("/{page}#");
    mail_texts(ctx, 0)
        .iter()
        .rev()
        .find_map(|mail| mail.split_once(&marker).map(|(_, rest)| rest.to_owned()))
        .unwrap_or_else(|| panic!("no mail links to {page}"))
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
        .collect()
}

fn raw_mails(ctx: &AppContext) -> Vec<String> {
    ctx.mailer.as_ref().unwrap().deliveries().messages
}

/// How many mails were sent.
pub fn sent(ctx: &AppContext) -> usize {
    raw_mails(ctx).len()
}

/// The last mail sent, decoded (see [`decoded`]).
pub fn last_mail_text(ctx: &AppContext) -> String {
    decoded(raw_mails(ctx).last().unwrap())
}

/// Every mail sent from the `from`th on, decoded.
pub fn mail_texts(ctx: &AppContext, from: usize) -> Vec<String> {
    raw_mails(ctx)
        .iter()
        .skip(from)
        .map(|raw| decoded(raw))
        .collect()
}

/// A raw mail with its quoted-printable and base64 parts, and its subject, decoded and
/// added after it, so text in any language can be read.
pub fn decoded(original: &str) -> String {
    let raw = original.replace("=\r\n", "");
    let mut bytes = Vec::new();
    let source = raw.as_bytes();
    let mut index = 0;
    while index < source.len() {
        let hex = source
            .get(index + 1..index + 3)
            .and_then(|pair| std::str::from_utf8(pair).ok())
            .and_then(|pair| u8::from_str_radix(pair, 16).ok());
        match (source[index], hex) {
            (b'=', Some(byte)) => {
                bytes.push(byte);
                index += 3;
            }
            (byte, _) => {
                bytes.push(byte);
                index += 1;
            }
        }
    }
    let mut text = String::from_utf8_lossy(&bytes).into_owned();
    let mut run = String::new();
    for line in raw.lines().chain(std::iter::once("")) {
        let line = line.trim();
        if line.len() >= 16
            && line
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"+/=".contains(&b))
        {
            run.push_str(line);
        } else if !run.is_empty() {
            if let Ok(decoded) = STANDARD.decode(&run) {
                text.push_str(&String::from_utf8_lossy(&decoded));
            }
            run.clear();
        }
    }
    text.push('\n');
    text.push_str(&subject(original));
    text
}

/// The subject line with its `=?utf-8?b?...?=` words decoded.
fn subject(raw: &str) -> String {
    const WORD: &str = "=?utf-8?b?";
    let mut lines = raw.split("\r\n");
    let mut header = String::new();
    while let Some(line) = lines.next() {
        if let Some(rest) = line.strip_prefix("Subject: ") {
            header.push_str(rest);
            for next in lines.by_ref() {
                if !next.starts_with([' ', '\t']) {
                    break;
                }
                header.push_str(next);
            }
            break;
        }
    }
    let mut out = Vec::new();
    let mut rest = header.as_str();
    let mut after_word = false;
    while let Some(at) = rest.to_ascii_lowercase().find(WORD) {
        let plain = &rest[..at];
        // Space between two encoded words is folding, not text.
        if !(after_word && plain.trim().is_empty()) {
            out.extend_from_slice(plain.as_bytes());
        }
        let word = &rest[at + WORD.len()..];
        let Some(end) = word.find("?=") else {
            break;
        };
        out.extend(STANDARD.decode(&word[..end]).unwrap_or_default());
        rest = &word[end + 2..];
        after_word = true;
    }
    out.extend_from_slice(rest.as_bytes());
    format!("Subject: {}", String::from_utf8_lossy(&out))
}
