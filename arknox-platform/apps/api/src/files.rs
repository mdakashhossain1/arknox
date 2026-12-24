//! Private files: upload checks and storage.
//!
//! A file is checked by its content, not by its name or the type the browser sends. It is
//! stored under a random key, never one built from its name, and only ever leaves through
//! an API route that has checked access, as an attachment.

use std::{fmt::Write as _, path::Path};

use axum::{
    body::{Body, Bytes},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::Response,
};

use loco_rs::prelude::*;
use sea_orm::ActiveValue::Set;
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::{
    controllers::coded_error,
    http_cache,
    models::{files, staff, users},
};

/// The largest file accepted.
pub const MAX_SIZE: usize = 10 * 1024 * 1024;
/// The largest PDF the server makes and keeps (`pdf::compile` refuses larger).
pub const GENERATED_MAX_SIZE: usize = 20 * 1024 * 1024;
/// The body limit of an upload route: the file plus its form fields.
pub const UPLOAD_LIMIT: usize = 11 * 1024 * 1024;
/// The largest profile photo accepted.
pub const AVATAR_MAX_SIZE: usize = 2 * 1024 * 1024;
/// The body limit of the profile photo route: the photo plus the form around it.
/// The largest store product file.
pub const PRODUCT_MAX_SIZE: usize = 25 * 1024 * 1024;
/// The request body limit for a product file upload.
pub const PRODUCT_UPLOAD_LIMIT: usize = PRODUCT_MAX_SIZE + 64 * 1024;
pub const AVATAR_UPLOAD_LIMIT: usize = AVATAR_MAX_SIZE + 64 * 1024;
/// The largest website image accepted; the website shows it to every visitor.
pub const CONTENT_MAX_SIZE: usize = 5 * 1024 * 1024;
/// The body limit of the website image route.
pub const CONTENT_UPLOAD_LIMIT: usize = CONTENT_MAX_SIZE + 64 * 1024;
/// `XeTeX` needs pixels it can place on A4; larger images are refused.
const MAX_SIDE: u32 = 4000;
/// A profile photo is shown small; the panel scales a larger one down before sending it.
const AVATAR_MAX_SIDE: u32 = 1024;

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
    /// A client's profile photo, seen only by that person.
    Avatar,
    /// A screenshot or PDF of a bank transfer a client reports, seen by billing staff.
    Transfer,
    /// An image of the public website (a blog cover, a portfolio picture, a testimonial
    /// photo, a banner), public once the item that uses it is published.
    Content,
    /// A store product's picture, shown to anyone while the product is on sale.
    ProductImage,
    /// What a store product delivers; only buyers of a paid order download it.
    ProductFile,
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
            Self::Avatar => "avatar",
            Self::Transfer => "transfer",
            Self::Content => "content",
            Self::ProductImage => "product_image",
            Self::ProductFile => "product_file",
        }
    }

    const fn accepts(self, kind: Type) -> bool {
        match self {
            Self::Logo | Self::Signature | Self::Avatar | Self::Content | Self::ProductImage => {
                matches!(kind, Type::Png | Type::Jpeg)
            }
            Self::Certificate | Self::Proof | Self::Transfer => {
                matches!(kind, Type::Pdf | Type::Png | Type::Jpeg)
            }
            Self::Quotation => matches!(kind, Type::Pdf),
            Self::Lead => !matches!(kind, Type::Zip),
            Self::ProductFile => true,
        }
    }

    const fn max_size(self) -> usize {
        match self {
            // A PDF the server made may be as large as the renderer allows.
            Self::Quotation => GENERATED_MAX_SIZE,
            Self::Avatar => AVATAR_MAX_SIZE,
            Self::Content => CONTENT_MAX_SIZE,
            Self::ProductFile => PRODUCT_MAX_SIZE,
            _ => MAX_SIZE,
        }
    }

    const fn max_side(self) -> u32 {
        match self {
            Self::Avatar => AVATAR_MAX_SIDE,
            _ => MAX_SIDE,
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
    /// A plain zip archive, not an Office file; only store product files take it.
    Zip,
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
            Self::Zip => "application/zip",
        }
    }

    const fn extension(self) -> &'static str {
        match self {
            Self::Pdf => "pdf",
            Self::Png => "png",
            Self::Jpeg => "jpg",
            Self::Docx => "docx",
            Self::Xlsx => "xlsx",
            Self::Zip => "zip",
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
        } else if !contains(bytes, b"[Content_Types].xml") {
            Some(Type::Zip)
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

/// A JPEG without the segments that carry metadata, and nothing after its end.
///
/// Before the first scan, every `APPn` segment (EXIF and XMP live in APP1) is dropped
/// except the JFIF header (APP0), an ICC colour profile (APP2) and Adobe's colour
/// transform flag (APP14); comments go too. Each scan's coded data is walked byte by byte
/// (stuffed `FF00`, restart markers and fill bytes) to the next marker; between scans only
/// the segments that decode the image stay (tables, restart interval, the next scan),
/// never an `APPn` or comment. The image ends at the first end marker, so whatever follows
/// it (a second image, an MPF preview) is dropped. `None` when the markers cannot be walked
/// or there is no end marker.
fn strip_jpeg(bytes: &[u8]) -> Option<Vec<u8>> {
    let mut kept = Vec::with_capacity(bytes.len());
    kept.extend_from_slice(bytes.get(..2)?);
    let mut at = 2;
    let mut scanned = false;
    loop {
        if *bytes.get(at)? != 0xFF {
            return None;
        }
        let marker = *bytes.get(at + 1)?;
        match marker {
            // Fill bytes before a marker.
            0xFF => at += 1,
            0xD9 => {
                kept.extend_from_slice(&[0xFF, 0xD9]);
                return Some(kept);
            }
            0x01 | 0xD0..=0xD7 => {
                kept.extend_from_slice(&[0xFF, marker]);
                at += 2;
            }
            // Nothing but data may hold a second start of image.
            0x00 | 0xD8 => return None,
            _ => {
                let length = usize::try_from(be_u16(bytes, at + 2)?).ok()?;
                if length < 2 {
                    return None;
                }
                let segment = bytes.get(at..at + 2 + length)?;
                let body = &segment[4..];
                let keep = match marker {
                    0xE0..=0xEF | 0xFE if scanned => false,
                    0xE0 => body.starts_with(b"JFIF\0") || body.starts_with(b"JFXX\0"),
                    0xE2 => body.starts_with(b"ICC_PROFILE\0"),
                    0xEE => body.starts_with(b"Adobe"),
                    0xE1 | 0xE3..=0xED | 0xEF | 0xFE => false,
                    _ => true,
                };
                if keep {
                    kept.extend_from_slice(segment);
                }
                at += 2 + length;
                if marker == 0xDA {
                    scanned = true;
                    at = copy_scan(bytes, at, &mut kept)?;
                }
            }
        }
    }
}

/// Copies one scan's entropy-coded data starting at `at`, and answers where the marker
/// that ends it starts. Stuffed bytes (`FF00`) and restart markers are data; fill bytes
/// before a marker are dropped.
fn copy_scan(bytes: &[u8], mut at: usize, kept: &mut Vec<u8>) -> Option<usize> {
    loop {
        let byte = *bytes.get(at)?;
        if byte != 0xFF {
            kept.push(byte);
            at += 1;
            continue;
        }
        match *bytes.get(at + 1)? {
            next @ (0x00 | 0xD0..=0xD7) => {
                kept.extend_from_slice(&[0xFF, next]);
                at += 2;
            }
            0xFF => at += 1,
            _ => return Some(at),
        }
    }
}

/// A PNG with only the chunks that draw the image: header, palette, data, end,
/// transparency and the colour chunks (`gAMA`, `cHRM`, `sRGB`, `iCCP`, `sBIT`, `bKGD`) and
/// pixel size (`pHYs`). Everything else (text, EXIF, time, any private chunk) is dropped.
/// `None` when the chunks cannot be walked or there is no end chunk.
fn strip_png(bytes: &[u8]) -> Option<Vec<u8>> {
    const KEPT: [&[u8; 4]; 12] = [
        b"IHDR", b"PLTE", b"IDAT", b"IEND", b"tRNS", b"gAMA", b"cHRM", b"sRGB", b"iCCP", b"pHYs",
        b"sBIT", b"bKGD",
    ];
    let mut kept = Vec::with_capacity(bytes.len());
    kept.extend_from_slice(bytes.get(..8)?);
    let mut at = 8;
    loop {
        let length = bytes.get(at..at + 4)?;
        let length = usize::try_from(u32::from_be_bytes([
            length[0], length[1], length[2], length[3],
        ]))
        .ok()?;
        // Length, type, data and checksum.
        let chunk = bytes.get(at..at.checked_add(12)?.checked_add(length)?)?;
        let kind = &chunk[4..8];
        if KEPT.iter().any(|known| kind == known.as_slice()) {
            kept.extend_from_slice(chunk);
        }
        at += chunk.len();
        if kind == b"IEND" {
            return Some(kept);
        }
    }
}

/// The image without the metadata it carries (camera, place, time, comments), so a photo
/// says no more than its pixels.
fn strip_metadata(file_type: Type, bytes: &[u8]) -> Option<Vec<u8>> {
    match file_type {
        Type::Jpeg => strip_jpeg(bytes),
        Type::Png => strip_png(bytes),
        _ => Some(bytes.to_vec()),
    }
}

/// # Errors
///
/// `file_too_large` above the purpose's size (10 MB for most, 2 MB for a profile photo) or
/// pixels a side (4,000, or 1,024 for a profile photo), `file_type` for anything this
/// purpose does not take.
pub fn check(kind: Kind, name: &str, bytes: Bytes) -> Result<Checked> {
    if bytes.len() > kind.max_size() {
        return Err(too_large());
    }
    let file_type = sniff(&bytes)
        .filter(|file_type| kind.accepts(*file_type))
        .ok_or_else(wrong_type)?;
    // A photo of a screen can carry where and when it was taken; only the pixels are kept.
    // Store pictures are public, like the website's, so they lose it too.
    let bytes = match kind {
        Kind::Avatar | Kind::Transfer | Kind::Content | Kind::ProductImage
            if file_type != Type::Pdf =>
        {
            Bytes::from(strip_metadata(file_type, &bytes).ok_or_else(wrong_type)?)
        }
        // Printed on every document, so a picture cut short is refused here; its bytes stay.
        Kind::Logo | Kind::Signature => {
            strip_metadata(file_type, &bytes).ok_or_else(wrong_type)?;
            bytes
        }
        _ => bytes,
    };
    let size = match file_type {
        Type::Png => Some(png_size(&bytes).ok_or_else(wrong_type)?),
        Type::Jpeg => Some(jpeg_size(&bytes).ok_or_else(wrong_type)?),
        _ => None,
    };
    if let Some((width, height)) = size {
        if width == 0 || height == 0 {
            return Err(wrong_type());
        }
        if width > kind.max_side() || height > kind.max_side() {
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

/// Who stored a file: a staff member, or a client storing their own profile photo.
pub trait Uploader: Sync {
    fn uploader_pid(&self) -> Uuid;
    fn uploader_name(&self) -> &str;
}

impl Uploader for staff::Model {
    fn uploader_pid(&self) -> Uuid {
        self.pid
    }

    fn uploader_name(&self) -> &str {
        &self.name
    }
}

impl Uploader for users::Model {
    fn uploader_pid(&self) -> Uuid {
        self.pid
    }

    fn uploader_name(&self) -> &str {
        &self.name
    }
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
    by: &impl Uploader,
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
        by_pid: Set(by.uploader_pid()),
        by_name: Set(by.uploader_name().to_owned()),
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
    respond(ctx, file, disposition(&file.name)).await
}

/// The file shown in the page rather than downloaded. Call only after access has been
/// checked, and only for a file whose purpose takes images alone.
///
/// # Errors
///
/// When the stored bytes cannot be read.
pub async fn inline(ctx: &AppContext, file: &files::Model) -> Result<Response> {
    respond(ctx, file, HeaderValue::from_static("inline")).await
}

/// An image to show in the page, such as a profile photo.
///
/// `None` when its stored bytes cannot be read (logged as a warning), so a missing photo
/// reads as no photo rather than a server error. Call only after access has been checked,
/// and only for a file whose purpose takes images alone.
///
/// # Errors
///
/// When the response cannot be built.
pub async fn inline_if_stored(ctx: &AppContext, file: &files::Model) -> Result<Option<Response>> {
    match bytes(ctx, file).await {
        Ok(bytes) => build(file, HeaderValue::from_static("inline"), bytes).map(Some),
        Err(err) => {
            tracing::warn!(file = %file.pid, error = %err, "stored bytes of a shown file are missing");
            Ok(None)
        }
    }
}

const PUBLIC_IMAGE_CACHE: &str = "public, max-age=31536000, immutable";

/// A website image that anyone may see.
///
/// Its bytes never change under its public id, so it may be kept for a year; the stored checksum is its `ETag`, and a caller that holds it
/// gets `304` without the bytes being read. Call only after checking that a published item
/// uses it.
///
/// # Errors
///
/// When the stored bytes cannot be read.
pub async fn public_image(
    ctx: &AppContext,
    file: &files::Model,
    request: &HeaderMap,
) -> Result<Response> {
    let etag = format!("\"{}\"", file.sha256);
    if http_cache::is_current(request, &etag) {
        return http_cache::not_modified(&etag, PUBLIC_IMAGE_CACHE);
    }
    let bytes = bytes(ctx, file).await?;
    Response::builder()
        .header(header::CONTENT_TYPE, file.content_type.as_str())
        .header(header::ETAG, etag)
        .header(header::CONTENT_DISPOSITION, "inline")
        .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
        .header(header::CACHE_CONTROL, PUBLIC_IMAGE_CACHE)
        .header(
            header::CONTENT_SECURITY_POLICY,
            "default-src 'none'; sandbox",
        )
        .header("cross-origin-resource-policy", "cross-origin")
        .body(Body::from(bytes))
        .map_err(|err| Error::Message(err.to_string()))
}

/// A PDF the server made, such as a receipt, as a download named `name`. Call only after
/// access has been checked.
///
/// # Errors
///
/// When the response cannot be built.
pub fn pdf_download(name: &str, bytes: Vec<u8>) -> Result<Response> {
    Response::builder()
        .header(header::CONTENT_TYPE, Type::Pdf.content_type())
        .header(header::CONTENT_DISPOSITION, disposition(name))
        .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
        .header(header::CACHE_CONTROL, "private, no-store")
        .header(
            header::CONTENT_SECURITY_POLICY,
            "default-src 'none'; sandbox",
        )
        .body(Body::from(bytes))
        .map_err(|err| Error::Message(err.to_string()))
}

async fn respond(ctx: &AppContext, file: &files::Model, shown: HeaderValue) -> Result<Response> {
    let bytes = bytes(ctx, file).await?;
    build(file, shown, bytes)
}

fn build(file: &files::Model, shown: HeaderValue, bytes: Vec<u8>) -> Result<Response> {
    Response::builder()
        .header(header::CONTENT_TYPE, file.content_type.as_str())
        .header(header::CONTENT_DISPOSITION, shown)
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
        assert_eq!(sniff(b"PK\x03\x04 plain.zip"), Some(Type::Zip));
        let zip = || Bytes::from_static(b"PK\x03\x04 plain.zip");
        // Only a store product file takes a plain archive.
        assert!(check(Kind::ProductFile, "theme.zip", zip()).is_ok());
        assert!(check(Kind::Lead, "theme.zip", zip()).is_err());
        assert!(check(Kind::Proof, "theme.zip", zip()).is_err());
        assert!(check(Kind::ProductImage, "a.pdf", Bytes::from_static(b"%PDF-1.4")).is_err());
    }

    #[test]
    fn image_sizes_are_read_and_limited() {
        assert_eq!(png_size(&png(120, 40)), Some((120, 40)));
        assert_eq!(jpeg_size(&jpeg(300, 200)), Some((300, 200)));
        assert!(check(Kind::Logo, "a.png", Bytes::from(whole(png(4000, 4000)))).is_ok());
        assert!(check(Kind::Logo, "a.png", Bytes::from(whole(png(4001, 10)))).is_err());
        assert!(check(Kind::Logo, "a.jpg", Bytes::from(jpeg(10, 4001))).is_err());
        assert!(check(Kind::Logo, "a.pdf", Bytes::from_static(b"%PDF-1.4")).is_err());
        assert!(check(Kind::Certificate, "a.pdf", Bytes::from_static(b"%PDF-1.4")).is_ok());
    }

    /// The header's checksum and the end chunk.
    fn whole(mut png: Vec<u8>) -> Vec<u8> {
        png.extend(b"\0\0\0\0\0\0\0\0IEND\0\0\0\0");
        png
    }

    #[test]
    fn a_picture_for_documents_is_whole_and_kept_as_it_is() {
        let mut logo = png(16, 16)[..8].to_vec();
        logo.extend(chunk(*b"IHDR", &[0, 0, 0, 16, 0, 0, 0, 16, 8, 2, 0, 0, 0]));
        logo.extend(chunk(*b"tEXt", b"Author\0Asha"));
        logo.extend(chunk(*b"IDAT", b"pixels"));
        logo.extend(chunk(*b"IEND", b""));
        let mut photo = jpeg(300, 200);
        photo.extend([0xFF, 0xDA, 0, 2, 0x12, 0x34, 0xFF, 0xD9]);
        for kind in [Kind::Logo, Kind::Signature] {
            for (name, picture) in [("a.png", &logo), ("a.jpg", &photo)] {
                let kept = check(kind, name, Bytes::from(picture.clone())).unwrap();
                assert_eq!(kept.bytes.to_vec(), *picture);
                let cut = picture[..picture.len() - 9].to_vec();
                assert!(check(kind, name, Bytes::from(cut)).is_err());
            }
        }
    }

    fn segment(marker: u8, body: &[u8]) -> Vec<u8> {
        let mut bytes = vec![0xFF, marker];
        bytes.extend(u16::try_from(body.len() + 2).unwrap().to_be_bytes());
        bytes.extend(body);
        bytes
    }

    fn chunk(kind: [u8; 4], data: &[u8]) -> Vec<u8> {
        let mut bytes = u32::try_from(data.len()).unwrap().to_be_bytes().to_vec();
        bytes.extend(kind);
        bytes.extend(data);
        bytes.extend([0, 0, 0, 0]);
        bytes
    }

    #[test]
    fn photos_lose_their_metadata() {
        let mut photo = vec![0xFF, 0xD8];
        photo.extend(segment(0xE0, b"JFIF\0\x01\x01"));
        photo.extend(segment(0xE1, b"Exif\0\0GPS 28.6139N 77.2090E"));
        photo.extend(segment(0xE1, b"http://ns.adobe.com/xap/1.0/\0<x:xmpmeta/>"));
        photo.extend(segment(0xE2, b"ICC_PROFILE\0\x01\x01"));
        photo.extend(segment(0xED, b"Photoshop 3.0\0IPTC"));
        photo.extend(segment(0xFE, b"taken at home"));
        photo.extend(segment(0xC0, &[8, 0, 20, 0, 30, 1, 1, 0x11, 0]));
        photo.extend([0xFF, 0xDA, 0, 2, 0x12, 0x34, 0xFF, 0xD9]);
        let checked = check(Kind::Avatar, "me.jpg", Bytes::from(photo)).unwrap();
        let kept = checked.bytes.to_vec();
        assert!(!contains(&kept, b"Exif"));
        assert!(!contains(&kept, b"GPS"));
        assert!(!contains(&kept, b"xmpmeta"));
        assert!(!contains(&kept, b"IPTC"));
        assert!(!contains(&kept, b"taken at home"));
        assert!(contains(&kept, b"JFIF"));
        assert!(contains(&kept, b"ICC_PROFILE"));
        assert_eq!(jpeg_size(&kept), Some((30, 20)));
        assert!(kept.ends_with(&[0xFF, 0xDA, 0, 2, 0x12, 0x34, 0xFF, 0xD9]));

        let mut image = png(16, 16)[..8].to_vec();
        image.extend(chunk(*b"IHDR", &[0, 0, 0, 16, 0, 0, 0, 16, 8, 2, 0, 0, 0]));
        image.extend(chunk(*b"tEXt", b"Author\0Asha"));
        image.extend(chunk(*b"eXIf", b"MM\0*GPS"));
        image.extend(chunk(*b"tIME", &[7, 234, 12, 21, 10, 0, 0]));
        image.extend(chunk(*b"IDAT", b"pixels"));
        image.extend(chunk(*b"IEND", b""));
        let kept = check(Kind::Avatar, "me.png", Bytes::from(image))
            .unwrap()
            .bytes
            .to_vec();
        assert!(!contains(&kept, b"Asha"));
        assert!(!contains(&kept, b"eXIf"));
        assert!(!contains(&kept, b"tIME"));
        assert!(contains(&kept, b"IDAT"));
        assert_eq!(png_size(&kept), Some((16, 16)));

        // A store picture is public, so it loses its metadata too.
        let mut picture = png(16, 16)[..8].to_vec();
        picture.extend(chunk(*b"IHDR", &[0, 0, 0, 16, 0, 0, 0, 16, 8, 2, 0, 0, 0]));
        picture.extend(chunk(*b"eXIf", b"MM\0*GPS"));
        picture.extend(chunk(*b"IDAT", b"pixels"));
        picture.extend(chunk(*b"IEND", b""));
        let kept = check(Kind::ProductImage, "kit.png", Bytes::from(picture))
            .unwrap()
            .bytes
            .to_vec();
        assert!(!contains(&kept, b"eXIf"));
        assert!(contains(&kept, b"IDAT"));
    }

    #[test]
    fn a_jpeg_keeps_its_scans_and_nothing_after_its_end() {
        let mut photo = vec![0xFF, 0xD8];
        photo.extend(segment(0xE0, b"JFIF\0\x01\x01"));
        photo.extend(segment(0xDB, &[0; 65]));
        photo.extend(segment(0xC2, &[8, 0, 20, 0, 30, 1, 1, 0x11, 0]));
        photo.extend(segment(0xC4, &[0; 17]));
        photo.extend(segment(0xDD, &[0, 4]));
        // First scan: a stuffed byte, a restart marker and fill bytes before the next marker.
        let first_scan = [0xFF, 0xDA, 0, 2, 0x12, 0xFF, 0x00, 0x34, 0xFF, 0xD0, 0x56];
        photo.extend(first_scan);
        photo.extend([0xFF, 0xFF]);
        // Between scans: metadata is dropped, a table stays.
        photo.extend(segment(0xE1, b"Exif\0\0GPS between scans"));
        photo.extend(segment(0xFE, b"comment between scans"));
        photo.extend(segment(0xC4, &[1; 17]));
        photo.extend([0xFF, 0xDA, 0, 2, 0x78, 0xFF, 0xD9]);
        // A second image after the end, as MPF and some phones add.
        photo.extend([0xFF, 0xD8]);
        photo.extend(segment(0xE1, b"Exif\0\0hidden preview"));
        photo.extend([0xFF, 0xD9, b'x', b'y']);

        let kept = strip_jpeg(&photo).unwrap();
        assert!(!contains(&kept, b"Exif"));
        assert!(!contains(&kept, b"comment between scans"));
        assert!(!contains(&kept, b"hidden preview"));
        assert!(contains(&kept, &first_scan));
        assert!(
            contains(&kept, &[0x56, 0xFF, 0xC4]),
            "fill bytes are dropped"
        );
        assert!(contains(&kept, &segment(0xC4, &[1; 17])));
        assert!(contains(&kept, &segment(0xDD, &[0, 4])));
        assert!(kept.ends_with(&[0xFF, 0xDA, 0, 2, 0x78, 0xFF, 0xD9]));
        assert_eq!(jpeg_size(&kept), Some((30, 20)));

        // No end marker, or a marker where data should be, is not a JPEG we take.
        let mut truncated = vec![0xFF, 0xD8];
        truncated.extend([0xFF, 0xDA, 0, 2, 0x12, 0x34]);
        assert_eq!(strip_jpeg(&truncated), None);
    }

    #[test]
    fn a_png_keeps_only_the_chunks_that_draw_it() {
        let mut image = png(16, 16)[..8].to_vec();
        image.extend(chunk(*b"IHDR", &[0, 0, 0, 16, 0, 0, 0, 16, 8, 3, 0, 0, 0]));
        image.extend(chunk(*b"gAMA", &[0, 0, 0xB1, 0x8F]));
        image.extend(chunk(*b"pHYs", &[0, 0, 0x0B, 0x13, 0, 0, 0x0B, 0x13, 1]));
        image.extend(chunk(*b"PLTE", &[0, 0, 0]));
        image.extend(chunk(*b"tRNS", &[0]));
        image.extend(chunk(*b"zTXt", b"Comment\0\0secret"));
        image.extend(chunk(*b"prVt", b"camera serial"));
        image.extend(chunk(*b"IDAT", b"pixels"));
        image.extend(chunk(*b"IEND", b""));
        image.extend(b"trailing");
        let kept = strip_png(&image).unwrap();
        for known in [
            b"IHDR", b"gAMA", b"pHYs", b"PLTE", b"tRNS", b"IDAT", b"IEND",
        ] {
            assert!(contains(&kept, known));
        }
        assert!(!contains(&kept, b"zTXt"));
        assert!(!contains(&kept, b"secret"));
        assert!(!contains(&kept, b"prVt"));
        assert!(!contains(&kept, b"camera serial"));
        assert!(!contains(&kept, b"trailing"));
        assert_eq!(png_size(&kept), Some((16, 16)));
    }

    #[test]
    fn photos_are_small_images_only() {
        assert!(check(Kind::Avatar, "a.pdf", Bytes::from_static(b"%PDF-1.4")).is_err());
        let mut wide = png(1025, 10)[..8].to_vec();
        wide.extend(chunk(*b"IHDR", &[0, 0, 4, 1, 0, 0, 0, 10, 8, 2, 0, 0, 0]));
        wide.extend(chunk(*b"IEND", b""));
        assert!(check(Kind::Avatar, "a.png", Bytes::from(wide)).is_err());
        // Chunks that run past the end are not a PNG we take.
        assert!(check(Kind::Avatar, "a.png", Bytes::from(png(10, 10))).is_err());
        let mut large = vec![0u8; AVATAR_MAX_SIZE + 1];
        large[..3].copy_from_slice(&[0xFF, 0xD8, 0xFF]);
        assert!(check(Kind::Avatar, "a.jpg", Bytes::from(large)).is_err());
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
