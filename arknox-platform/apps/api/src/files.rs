//! Private files: upload checks and storage.
//!
//! A file is checked by its content, not by its name or the type the browser sends. It is
//! stored under a random key, never one built from its name, and only ever leaves through
//! an API route that has checked access, as an attachment.

use std::{fmt::Write as _, path::Path};

use axum::{
    body::{Body, Bytes},
    http::{header, HeaderValue, StatusCode},
    response::Response,
};

use loco_rs::prelude::*;
use sea_orm::ActiveValue::Set;
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::{
    controllers::coded_error,
    models::{files, staff},
};

/// The largest file accepted.
pub const MAX_SIZE: usize = 10 * 1024 * 1024;
/// The largest PDF the server makes and keeps (`pdf::compile` refuses larger).
pub const GENERATED_MAX_SIZE: usize = 20 * 1024 * 1024;
/// The body limit of an upload route: the file plus its form fields.
pub const UPLOAD_LIMIT: usize = 11 * 1024 * 1024;
/// `XeTeX` needs pixels it can place on A4; larger images are refused.
const MAX_SIDE: u32 = 4000;

/// What a file is for. Each purpose accepts its own types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Logo,
    Signature,
    Certificate,
    Lead,
    Proof,
    /// An issued quotation's PDF, made by the server.
    Quotation,
}

impl Kind {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Logo => "logo",
            Self::Signature => "signature",
            Self::Certificate => "certificate",
            Self::Lead => "lead",
            Self::Proof => "proof",
            Self::Quotation => "quotation",
        }
    }

    const fn accepts(self, kind: Type) -> bool {
        match self {
            Self::Logo | Self::Signature => matches!(kind, Type::Png | Type::Jpeg),
            Self::Certificate | Self::Proof => matches!(kind, Type::Pdf | Type::Png | Type::Jpeg),
            Self::Quotation => matches!(kind, Type::Pdf),
            Self::Lead => true,
        }
    }
}

/// The types a file may have, decided from its first bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Type {
    Pdf,
    Png,
    Jpeg,
    Docx,
    Xlsx,
}

impl Type {
    #[must_use]
    pub const fn content_type(self) -> &'static str {
        match self {
            Self::Pdf => "application/pdf",
            Self::Png => "image/png",
            Self::Jpeg => "image/jpeg",
            Self::Docx => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
            Self::Xlsx => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        }
    }

    const fn extension(self) -> &'static str {
        match self {
            Self::Pdf => "pdf",
            Self::Png => "png",
            Self::Jpeg => "jpg",
            Self::Docx => "docx",
            Self::Xlsx => "xlsx",
        }
    }
}

/// An upload that passed every check and may be stored.
#[derive(Debug)]
pub struct Checked {
    kind: Kind,
    file_type: Type,
    name: String,
    bytes: Bytes,
}

#[must_use]
pub fn too_large() -> Error {
    coded_error(
        StatusCode::PAYLOAD_TOO_LARGE,
        "file_too_large",
        "file_too_large",
    )
}

fn wrong_type() -> Error {
    coded_error(StatusCode::BAD_REQUEST, "file_type", "file_type")
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack
        .windows(needle.len())
        .any(|window| window == needle)
}

fn be_u16(bytes: &[u8], at: usize) -> Option<u32> {
    let pair = bytes.get(at..at + 2)?;
    Some(u32::from(u16::from_be_bytes([pair[0], pair[1]])))
}

fn png_size(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.get(12..16)? != b"IHDR" {
        return None;
    }
    let number = |at: usize| -> Option<u32> {
        let four = bytes.get(at..at + 4)?;
        Some(u32::from_be_bytes([four[0], four[1], four[2], four[3]]))
    };
    Some((number(16)?, number(20)?))
}

/// Walks the JPEG markers to the first start of frame.
fn jpeg_size(bytes: &[u8]) -> Option<(u32, u32)> {
    let mut at = 2;
    loop {
        if *bytes.get(at)? != 0xFF {
            return None;
        }
        let marker = *bytes.get(at + 1)?;
        match marker {
            0xFF => at += 1,
            0x01 | 0xD0..=0xD7 => at += 2,
            0xC0..=0xCF if !matches!(marker, 0xC4 | 0xC8 | 0xCC) => {
                let height = be_u16(bytes, at + 5)?;
                let width = be_u16(bytes, at + 7)?;
                return Some((width, height));
            }
            0xD9 | 0xDA => return None,
            _ => at += 2 + usize::try_from(be_u16(bytes, at + 2)?).ok()?,
        }
    }
}

/// The type of a file from its content, or `None` when it is not one we take.
#[must_use]
pub fn sniff(bytes: &[u8]) -> Option<Type> {
    if bytes.starts_with(b"%PDF-") {
        Some(Type::Pdf)
    } else if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some(Type::Png)
    } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some(Type::Jpeg)
    } else if bytes.starts_with(b"PK\x03\x04") {
        // Office files are zip archives; a macro project makes one we do not take.
        let office = contains(bytes, b"[Content_Types].xml") && !contains(bytes, b"vbaProject");
        if office && contains(bytes, b"word/document.xml") {
            Some(Type::Docx)
        } else if office && contains(bytes, b"xl/workbook.xml") {
            Some(Type::Xlsx)
        } else {
            None
        }
    } else {
        None
    }
}

/// The name shown when the file is downloaded.
///
/// It has no folders, control or direction characters, at most 200 characters, and always
/// the extension of the type found in the content, so a download never saves as something
/// the system would run.
#[must_use]
pub fn clean_name(name: &str, file_type: Type) -> String {
    let base = plain_name(name);
    let extension = Path::new(&base)
        .extension()
        .and_then(|extension| extension.to_str())
        .map(str::to_ascii_lowercase);
    let fits = match (file_type, extension.as_deref()) {
        (Type::Jpeg, Some("jpg" | "jpeg")) => true,
        (_, Some(found)) => found == file_type.extension(),
        (_, None) => false,
    };
    if base.is_empty() {
        format!("file.{}", file_type.extension())
    } else if fits {
        base
    } else {
        let kept: String = base.chars().take(194).collect();
        format!("{kept}.{}", file_type.extension())
    }
}

fn plain_name(name: &str) -> String {
    let base = name.rsplit(['/', '\\']).next().unwrap_or_default();
    let cleaned: String = base
        .chars()
        .filter(|c| {
            !c.is_control()
                && !matches!(c, '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '"')
        })
        .take(200)
        .collect();
    let cleaned = cleaned.trim();
    if cleaned.chars().all(|c| c == '.') {
        String::new()
    } else {
        cleaned.to_owned()
    }
}

/// # Errors
///
/// `file_too_large` above 10 MB or 4,000 pixels a side, `file_type` for anything this
/// purpose does not take.
pub fn check(kind: Kind, name: &str, bytes: Bytes) -> Result<Checked> {
    // A PDF the server made may be as large as the renderer allows.
    let limit = if kind == Kind::Quotation {
        GENERATED_MAX_SIZE
    } else {
        MAX_SIZE
    };
    if bytes.len() > limit {
        return Err(too_large());
    }
    let file_type = sniff(&bytes)
        .filter(|file_type| kind.accepts(*file_type))
        .ok_or_else(wrong_type)?;
    let size = match file_type {
        Type::Png => Some(png_size(&bytes).ok_or_else(wrong_type)?),
        Type::Jpeg => Some(jpeg_size(&bytes).ok_or_else(wrong_type)?),
        _ => None,
    };
    if let Some((width, height)) = size {
        if width == 0 || height == 0 {
            return Err(wrong_type());
        }
        if width > MAX_SIDE || height > MAX_SIDE {
            return Err(too_large());
        }
    }
    Ok(Checked {
        kind,
        file_type,
        name: clean_name(name, file_type),
        bytes,
    })
}

/// Stores the bytes, then writes the row. A row is never written for bytes that were not
/// stored; bytes of a transaction that rolls back are left unreferenced.
///
/// # Errors
///
/// When storage or the database fails.
pub async fn save<C: ConnectionTrait>(
    ctx: &AppContext,
    db: &C,
    by: &staff::Model,
    checked: Checked,
) -> Result<files::Model> {
    let key = format!("files/{}", Uuid::new_v4());
    ctx.storage
        .upload(Path::new(&key), &checked.bytes)
        .await
        .map_err(|err| Error::Message(format!("could not store a file: {err}")))?;
    let sha256 =
        Sha256::digest(&checked.bytes)
            .iter()
            .fold(String::with_capacity(64), |mut hex, byte| {
                let _ = write!(hex, "{byte:02x}");
                hex
            });
    Ok(files::ActiveModel {
        kind: Set(checked.kind.as_str().to_owned()),
        storage_key: Set(key),
        name: Set(checked.name),
        content_type: Set(checked.file_type.content_type().to_owned()),
        size: Set(i64::try_from(checked.bytes.len()).unwrap_or(i64::MAX)),
        sha256: Set(sha256),
        by_pid: Set(by.pid),
        by_name: Set(by.name.clone()),
        ..Default::default()
    }
    .insert(db)
    .await?)
}

/// The stored bytes of a file. Call only after access has been checked.
///
/// # Errors
///
/// When the stored bytes cannot be read.
pub async fn bytes(ctx: &AppContext, file: &files::Model) -> Result<Vec<u8>> {
    ctx.storage
        .download(Path::new(&file.storage_key))
        .await
        .map_err(|err| Error::Message(format!("could not read a stored file: {err}")))
}

/// Removes the stored bytes of a file whose row is already gone. A failure is logged and
/// leaves only unreferenced bytes behind.
pub async fn discard(ctx: &AppContext, file: &files::Model) {
    if let Err(err) = ctx.storage.delete(Path::new(&file.storage_key)).await {
        tracing::warn!(file = %file.pid, error = %err, "could not remove stored bytes");
    }
}

/// `filename*` in RFC 5987 form, so any name survives without breaking the header.
fn disposition(name: &str) -> HeaderValue {
    let encoded: String = name
        .bytes()
        .map(|byte| {
            if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
                char::from(byte).to_string()
            } else {
                format!("%{byte:02X}")
            }
        })
        .collect();
    HeaderValue::from_str(&format!("attachment; filename*=UTF-8''{encoded}"))
        .unwrap_or_else(|_| HeaderValue::from_static("attachment"))
}

/// The file as a download. Call only after access has been checked.
///
/// # Errors
///
/// When the stored bytes cannot be read.
pub async fn download(ctx: &AppContext, file: &files::Model) -> Result<Response> {
    let bytes: Vec<u8> = ctx
        .storage
        .download(Path::new(&file.storage_key))
        .await
        .map_err(|err| Error::Message(format!("could not read a stored file: {err}")))?;
    Response::builder()
        .header(header::CONTENT_TYPE, file.content_type.as_str())
        .header(header::CONTENT_DISPOSITION, disposition(&file.name))
        .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
        .header(header::CACHE_CONTROL, "private, no-store")
        .header(
            header::CONTENT_SECURITY_POLICY,
            "default-src 'none'; sandbox",
        )
        .body(Body::from(bytes))
        .map_err(|err| Error::Message(err.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png(width: u32, height: u32) -> Vec<u8> {
        let mut bytes = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
        bytes.extend(width.to_be_bytes());
        bytes.extend(height.to_be_bytes());
        bytes.extend([8, 2, 0, 0, 0]);
        bytes
    }

    fn jpeg(width: u16, height: u16) -> Vec<u8> {
        let mut bytes = vec![0xFF, 0xD8, 0xFF, 0xE0, 0, 4, 0, 0, 0xFF, 0xC0, 0, 11, 8];
        bytes.extend(height.to_be_bytes());
        bytes.extend(width.to_be_bytes());
        bytes.extend([1, 1, 0x11, 0]);
        bytes
    }

    #[test]
    fn types_come_from_the_content() {
        assert_eq!(sniff(b"%PDF-1.7\n"), Some(Type::Pdf));
        assert_eq!(sniff(&png(10, 10)), Some(Type::Png));
        assert_eq!(sniff(&jpeg(10, 10)), Some(Type::Jpeg));
        assert_eq!(sniff(b"<svg xmlns='http://www.w3.org/2000/svg'/>"), None);
        assert_eq!(sniff(b"GIF89a"), None);
        let docx = b"PK\x03\x04 [Content_Types].xml word/document.xml";
        assert_eq!(sniff(docx), Some(Type::Docx));
        let macros = b"PK\x03\x04 [Content_Types].xml word/document.xml word/vbaProject.bin";
        assert_eq!(sniff(macros), None);
        assert_eq!(
            sniff(b"PK\x03\x04 [Content_Types].xml xl/workbook.xml"),
            Some(Type::Xlsx)
        );
        assert_eq!(sniff(b"PK\x03\x04 plain.zip"), None);
    }

    #[test]
    fn image_sizes_are_read_and_limited() {
        assert_eq!(png_size(&png(120, 40)), Some((120, 40)));
        assert_eq!(jpeg_size(&jpeg(300, 200)), Some((300, 200)));
        assert!(check(Kind::Logo, "a.png", Bytes::from(png(4000, 4000))).is_ok());
        assert!(check(Kind::Logo, "a.png", Bytes::from(png(4001, 10))).is_err());
        assert!(check(Kind::Logo, "a.jpg", Bytes::from(jpeg(10, 4001))).is_err());
        assert!(check(Kind::Logo, "a.pdf", Bytes::from_static(b"%PDF-1.4")).is_err());
        assert!(check(Kind::Certificate, "a.pdf", Bytes::from_static(b"%PDF-1.4")).is_ok());
    }

    #[test]
    fn names_lose_folders_and_hidden_characters() {
        assert_eq!(clean_name("../../etc/passwd", Type::Pdf), "passwd.pdf");
        assert_eq!(clean_name("C:\\docs\\quote.pdf", Type::Pdf), "quote.pdf");
        assert_eq!(
            clean_name("evil\u{202E}fdp.exe", Type::Pdf),
            "evilfdp.exe.pdf"
        );
        assert_eq!(clean_name("Quote.pdf.cmd", Type::Pdf), "Quote.pdf.cmd.pdf");
        assert_eq!(clean_name("photo.JPEG", Type::Jpeg), "photo.JPEG");
        assert_eq!(clean_name("scope", Type::Docx), "scope.docx");
        assert_eq!(clean_name("..", Type::Png), "file.png");
        assert_eq!(clean_name("a\"b\r\n.pdf", Type::Pdf), "ab.pdf");
        assert_eq!(clean_name(&"x".repeat(300), Type::Pdf).chars().count(), 198);
    }

    #[test]
    fn download_names_are_encoded() {
        assert_eq!(
            disposition("ré sumé.pdf"),
            "attachment; filename*=UTF-8''r%C3%A9%20sum%C3%A9.pdf"
        );
    }
}
