mod access;
mod clients;
mod company;
mod leads;
mod quotations;

use axum_test::multipart::{MultipartForm, Part};

/// A PNG header the size check can read; nothing decodes the pixels.
pub fn png(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
    bytes.extend(width.to_be_bytes());
    bytes.extend(height.to_be_bytes());
    bytes.extend([8, 2, 0, 0, 0]);
    // The checksum and the end chunk.
    bytes.extend(b"\0\0\0\0\0\0\0\0IEND\0\0\0\0");
    bytes
}

pub const PDF: &[u8] = b"%PDF-1.4\n%test\n";

pub fn with_file(form: MultipartForm, name: &str, bytes: Vec<u8>) -> MultipartForm {
    form.add_part("file", Part::bytes(bytes).file_name(name.to_owned()))
}
