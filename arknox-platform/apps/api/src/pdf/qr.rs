//! A QR code as LaTeX rules, so a document needs no image file for it.

use std::fmt::Write;

use qrcode::{Color, EcLevel, QrCode};

const QUIET: usize = 3;

/// The code for `text` as a `picture`, 0.5 mm to the module, or `None` when the text does not
/// fit in a code.
#[must_use]
pub fn picture(text: &str) -> Option<String> {
    let code = QrCode::with_error_correction_level(text.as_bytes(), EcLevel::M).ok()?;
    let width = code.width();
    let size = width + 2 * QUIET;
    let colors = code.to_colors();
    let mut out =
        format!("{{\\setlength{{\\unitlength}}{{0.5mm}}\\begin{{picture}}({size},{size})(0,0)\n");
    for row in 0..width {
        let mut column = 0;
        while column < width {
            if colors[row * width + column] != Color::Dark {
                column += 1;
                continue;
            }
            let start = column;
            while column < width && colors[row * width + column] == Color::Dark {
                column += 1;
            }
            let _ = writeln!(
                out,
                "\\put({},{}){{\\rule{{{}\\unitlength}}{{1.05\\unitlength}}}}",
                start + QUIET,
                size - QUIET - row - 1,
                column - start
            );
        }
    }
    out.push_str("\\end{picture}}");
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_text_becomes_rules() {
        let picture = picture("https://panel.example.org/verify/receipt/x").unwrap();
        assert!(picture.starts_with("{\\setlength"));
        assert!(picture.matches("\\put(").count() > 50);
        assert!(picture.contains("\\end") && picture.ends_with("}}"));
    }

    #[test]
    fn a_text_too_long_for_a_code_has_none() {
        assert!(picture(&"x".repeat(5000)).is_none());
    }
}
