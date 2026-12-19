//! Compiles LaTeX documents to PDF with the Tectonic command line program, as a child process
//! in a fresh folder. See `docs/specs/sales-backend.md`, section PDF.
//!
//! Built so far: the folder, server-named font copies, a cleared environment, `--untrusted`,
//! a time limit with kill on drop, one compile at a time and an output size limit. Still to
//! come with the image step: `prlimit` and marking the API not dumpable.

pub mod labels;
pub mod latex;
pub mod quotation;

use std::{
    path::{Path, PathBuf},
    sync::OnceLock,
    time::Duration,
};

use serde::Deserialize;
use tokio::{process::Command, sync::Semaphore};
use uuid::Uuid;

/// How long a compile may run before it is killed.
const COMPILE_LIMIT: Duration = Duration::from_secs(30);
/// How long a request waits for the one compile slot.
const QUEUE_LIMIT: Duration = Duration::from_secs(30);
/// The largest PDF kept.
const MAX_PDF: u64 = 20 * 1024 * 1024;

/// The fonts every document loads, as (name in the compile folder, file in `fonts_dir`).
pub const FONTS: [(&str, &str); 6] = [
    ("sans-regular.ttf", "NotoSans-Regular.ttf"),
    ("sans-bold.ttf", "NotoSans-Bold.ttf"),
    ("devanagari-regular.ttf", "NotoSansDevanagari-Regular.ttf"),
    ("devanagari-bold.ttf", "NotoSansDevanagari-Bold.ttf"),
    ("arabic-regular.ttf", "NotoNaskhArabic-Regular.ttf"),
    ("arabic-bold.ttf", "NotoNaskhArabic-Bold.ttf"),
];

/// The shared preamble of every document.
pub const PREAMBLE: &str = include_str!("../templates/pdf/preamble.tex");

/// `settings.pdf` in the config.
#[derive(Debug, Clone, Deserialize)]
pub struct PdfSettings {
    /// The Tectonic program.
    #[serde(default = "default_tectonic")]
    pub tectonic: PathBuf,
    /// A bundle other than Tectonic's default, such as a local folder of TeX files.
    #[serde(default)]
    pub bundle: Option<String>,
    /// Folder holding the Noto files named in [`FONTS`].
    #[serde(default = "default_fonts_dir")]
    pub fonts_dir: PathBuf,
    /// Never download: everything must be in Tectonic's cache. On in the image.
    #[serde(default)]
    pub only_cached: bool,
    /// Where Tectonic keeps its cache; passed to the child as `TECTONIC_CACHE_DIR`.
    /// Empty: the server's `TECTONIC_CACHE_DIR`, else `~/.cache/Tectonic`.
    #[serde(default)]
    pub cache_dir: Option<PathBuf>,
}

fn default_tectonic() -> PathBuf {
    PathBuf::from("tectonic")
}

fn default_fonts_dir() -> PathBuf {
    PathBuf::from("/usr/share/fonts/truetype/noto")
}

impl Default for PdfSettings {
    fn default() -> Self {
        Self {
            tectonic: default_tectonic(),
            bundle: None,
            fonts_dir: default_fonts_dir(),
            only_cached: false,
            cache_dir: None,
        }
    }
}

#[derive(Debug)]
pub enum PdfError {
    /// `unsupported_characters`
    Unsupported(Vec<char>),
    /// `pdf_busy`
    Busy,
    /// `pdf_failed`; the reference is in the server log with the cause.
    Failed { reference: Uuid },
}

impl PdfError {
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Unsupported(_) => "unsupported_characters",
            Self::Busy => "pdf_busy",
            Self::Failed { .. } => "pdf_failed",
        }
    }
}

impl std::fmt::Display for PdfError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Failed { reference } => write!(f, "pdf_failed ({reference})"),
            other => f.write_str(other.code()),
        }
    }
}

impl std::error::Error for PdfError {}

fn failed(cause: &str) -> PdfError {
    let reference = Uuid::new_v4();
    tracing::error!(%reference, cause, "pdf compile failed");
    PdfError::Failed { reference }
}

fn slot() -> &'static Semaphore {
    static SLOT: OnceLock<Semaphore> = OnceLock::new();
    SLOT.get_or_init(|| Semaphore::new(1))
}

/// Removes the compile folder however the compile ends.
struct Folder(PathBuf);

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Compiles a finished document.
///
/// # Errors
///
/// [`PdfError`]: characters no font covers, the slot is taken, or the compile failed.
pub async fn compile(
    settings: &PdfSettings,
    document: latex::Document,
) -> Result<Vec<u8>, PdfError> {
    let source = document
        .finish()
        .map_err(|latex::Unsupported(chars)| PdfError::Unsupported(chars))?;
    let _slot = tokio::time::timeout(QUEUE_LIMIT, slot().acquire())
        .await
        .map_err(|_| PdfError::Busy)?
        .map_err(|_| PdfError::Busy)?;

    let folder = Folder(std::env::temp_dir().join(format!("arknox-pdf-{}", Uuid::new_v4())));
    prepare(settings, &folder.0, &source).map_err(|err| failed(&err.to_string()))?;

    let mut command = Command::new(program(&settings.tectonic));
    command
        .current_dir(&folder.0)
        .env_clear()
        .env("HOME", &folder.0)
        .args(["-X", "compile", "--untrusted"])
        .kill_on_drop(true);
    if let Some(cache) = cache_dir(settings) {
        command.env("TECTONIC_CACHE_DIR", cache);
    }
    if settings.only_cached {
        command.arg("--only-cached");
    }
    if let Some(bundle) = &settings.bundle {
        command.args(["--bundle", bundle]);
    }
    command.arg("main.tex");

    let output = tokio::time::timeout(COMPILE_LIMIT, command.output())
        .await
        .map_err(|_| failed("timed out"))?
        .map_err(|err| failed(&format!("could not start tectonic: {err}")))?;
    if !output.status.success() {
        let log = format!(
            "{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        let tail: String = log
            .lines()
            .rev()
            .take(30)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect::<Vec<_>>()
            .join("\n");
        return Err(failed(&tail));
    }
    let pdf = folder.0.join("main.pdf");
    let size = std::fs::metadata(&pdf)
        .map_err(|err| failed(&err.to_string()))?
        .len();
    if size > MAX_PDF {
        return Err(failed("output too large"));
    }
    std::fs::read(&pdf).map_err(|err| failed(&err.to_string()))
}

/// The child gets no `PATH`, so a bare program name is found with the server's.
fn program(tectonic: &Path) -> PathBuf {
    if tectonic.components().count() > 1 {
        return tectonic.to_path_buf();
    }
    std::env::var_os("PATH")
        .and_then(|path| {
            std::env::split_paths(&path)
                .map(|dir| dir.join(tectonic))
                .find(|candidate| candidate.is_file())
        })
        .unwrap_or_else(|| tectonic.to_path_buf())
}

/// The child's `HOME` is the compile folder, so the cache is named explicitly.
fn cache_dir(settings: &PdfSettings) -> Option<PathBuf> {
    settings
        .cache_dir
        .clone()
        .or_else(|| std::env::var_os("TECTONIC_CACHE_DIR").map(PathBuf::from))
        .or_else(|| {
            std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".cache/Tectonic"))
        })
}

fn prepare(settings: &PdfSettings, folder: &Path, source: &str) -> std::io::Result<()> {
    std::fs::create_dir(folder)?;
    for (name, file) in FONTS {
        std::fs::copy(settings.fonts_dir.join(file), folder.join(name))?;
    }
    std::fs::write(folder.join("main.tex"), source)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings() -> PdfSettings {
        let mut settings = PdfSettings::default();
        if let Some(program) = std::env::var_os("TECTONIC") {
            settings.tectonic = PathBuf::from(program);
        }
        if let Some(fonts) = std::env::var_os("PDF_FONTS_DIR") {
            settings.fonts_dir = PathBuf::from(fonts);
        }
        settings.bundle = std::env::var("TECTONIC_BUNDLE").ok();
        settings
    }

    #[tokio::test]
    async fn uncovered_characters_stop_before_compiling() {
        let mut doc = latex::Document::new();
        doc.markup(PREAMBLE)
            .markup("\\begin{document}")
            .text("漢")
            .markup("\\end{document}");
        let err = compile(&settings(), doc).await.unwrap_err();
        assert_eq!(err.code(), "unsupported_characters");
    }

    /// Test 14 in the spec, and 12 for the compiler: hostile text prints as text.
    #[tokio::test]
    #[ignore = "needs Tectonic and the Noto fonts: cargo test -- --ignored"]
    async fn hostile_text_and_all_scripts_compile() {
        let mut doc = latex::Document::new();
        doc.markup(PREAMBLE).markup("\\begin{document}\n");
        for value in [
            r"\input{/etc/passwd} \write18{id} ^^5c ^^5cinput }}}{{ \end{document}",
            "₹2,40,000.00 नमूना ट्रेडर्स مكتب دبي 12",
        ] {
            doc.text(value).markup("\\par\n");
        }
        doc.begin_rtl()
            .text("المجموع INR 1,000.00 (नमूना)")
            .end_rtl();
        doc.markup("\\end{document}\n");
        let pdf = compile(&settings(), doc).await.unwrap();
        assert!(pdf.starts_with(b"%PDF"));
    }
}
