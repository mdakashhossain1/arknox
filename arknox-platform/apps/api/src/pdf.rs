//! Compiles LaTeX documents to PDF with the Tectonic command line program, as a child process
//! in a fresh folder. See `docs/specs/sales-backend.md`, section PDF.
//!
//! Built so far: a private folder, server-named font copies, a cleared environment,
//! `--untrusted`, a time limit that waits for the kill, one compile at a time, an output size
//! limit, `prlimit` where Linux has it, and logs without document text. Still to
//! come: marking the API not dumpable.

pub mod labels;
pub mod latex;
pub mod places;
pub mod qr;
pub mod quotation;
pub mod receipt;
pub mod rich;
pub mod words;

use std::{
    path::{Path, PathBuf},
    process::Stdio,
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
/// The child's limits: 60 seconds of processor time, 2 GiB of address space (a compile uses
/// about 180 MB of memory) and files of 64 MiB.
const CHILD_LIMITS: [&str; 3] = ["--cpu=60", "--as=2147483648", "--fsize=67108864"];
/// The largest PDF kept.
const MAX_PDF: u64 = 20 * 1024 * 1024;

/// The fonts every document loads, as (name in the compile folder, file in `fonts_dir`).
pub const FONTS: [(&str, &str); 8] = [
    ("sans-regular.ttf", "NotoSans-Regular.ttf"),
    ("sans-bold.ttf", "NotoSans-Bold.ttf"),
    ("sans-italic.ttf", "NotoSans-Italic.ttf"),
    ("sans-bold-italic.ttf", "NotoSans-BoldItalic.ttf"),
    ("devanagari-regular.ttf", "NotoSansDevanagari-Regular.ttf"),
    ("devanagari-bold.ttf", "NotoSansDevanagari-Bold.ttf"),
    ("arabic-regular.ttf", "NotoNaskhArabic-Regular.ttf"),
    ("arabic-bold.ttf", "NotoNaskhArabic-Bold.ttf"),
];

/// The logo printed when Settings > Company has none: the `ArKnox` invoice logo of the
/// legacy app (`assets/images/invoice-logo.png` on the `arknox-legacy` branch).
pub const DEFAULT_LOGO: &[u8] = include_bytes!("../templates/pdf/default-logo.png");

/// The signature printed on receipts, invoices and credit notes: the owner's, with no name or
/// role under it.
pub const DEFAULT_SIGNATURE: &[u8] = include_bytes!("../templates/pdf/default-signature.png");

/// A picture the document places by its fixed name, such as `logo.png`. The name is the
/// program's, never a user's file name.
#[derive(Debug, Clone)]
pub struct Image {
    pub name: &'static str,
    pub bytes: Vec<u8>,
}

impl Image {
    /// A PNG or JPEG stored for the company, named for what it is.
    #[must_use]
    pub fn new(png: &'static str, jpeg: &'static str, bytes: Vec<u8>) -> Self {
        let name = if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
            jpeg
        } else {
            png
        };
        Self { name, bytes }
    }
}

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
    /// Never download: everything must be in Tectonic's cache. Off only in development.
    #[serde(default = "default_only_cached")]
    pub only_cached: bool,
    /// Where Tectonic keeps its cache; passed to the child as `TECTONIC_CACHE_DIR`.
    /// Empty: the server's `TECTONIC_CACHE_DIR`, else `~/.cache/Tectonic`.
    #[serde(default)]
    pub cache_dir: Option<PathBuf>,
}

fn default_tectonic() -> PathBuf {
    PathBuf::from("tectonic")
}

const fn default_only_cached() -> bool {
    true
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
            only_cached: true,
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
    /// `pdf_unavailable`: the compile program or the fonts are not installed on this server.
    Unavailable { reference: Uuid },
    /// `pdf_failed`; the reference is in the server log with the cause.
    Failed { reference: Uuid },
}

impl PdfError {
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Unsupported(_) => "unsupported_characters",
            Self::Busy => "pdf_busy",
            Self::Unavailable { .. } => "pdf_unavailable",
            Self::Failed { .. } => "pdf_failed",
        }
    }
}

impl std::fmt::Display for PdfError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Failed { reference } | Self::Unavailable { reference } => {
                write!(f, "{} ({reference})", self.code())
            }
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

fn missing(what: &str, cause: &std::io::Error) -> PdfError {
    let reference = Uuid::new_v4();
    tracing::error!(%reference, %cause, what, "pdf compile is not set up on this server");
    PdfError::Unavailable { reference }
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

/// The LaTeX source of a finished document.
///
/// # Errors
///
/// [`PdfError::Unsupported`] when a character is in no font.
pub fn source(document: latex::Document) -> Result<String, PdfError> {
    document
        .finish()
        .map_err(|latex::Unsupported(chars)| PdfError::Unsupported(chars))
}

/// Compiles a finished document.
///
/// # Errors
///
/// [`PdfError`]: characters no font covers, the slot is taken, or the compile failed.
pub async fn compile(
    settings: &PdfSettings,
    document: latex::Document,
    images: Vec<Image>,
) -> Result<Vec<u8>, PdfError> {
    compile_source(settings, source(document)?, images).await
}

/// Compiles LaTeX source made by [`source`].
///
/// # Errors
///
/// [`PdfError`]: the slot is taken, or the compile failed.
pub async fn compile_source(
    settings: &PdfSettings,
    source: String,
    images: Vec<Image>,
) -> Result<Vec<u8>, PdfError> {
    let _slot = tokio::time::timeout(QUEUE_LIMIT, slot().acquire())
        .await
        .map_err(|_| PdfError::Busy)?
        .map_err(|_| PdfError::Busy)?;

    let folder = Folder(std::env::temp_dir().join(format!("arknox-pdf-{}", Uuid::new_v4())));
    let (fonts, path) = (settings.fonts_dir.clone(), folder.0.clone());
    tokio::task::spawn_blocking(move || prepare(&fonts, &path, &source, &images))
        .await
        .map_err(|err| failed(&err.to_string()))?
        .map_err(|err| {
            if err.kind() == std::io::ErrorKind::NotFound {
                missing("fonts folder or font file", &err)
            } else {
                failed(&err.to_string())
            }
        })?;
    let log = std::fs::File::create(folder.0.join("tectonic.log"))
        .and_then(|file| Ok((file.try_clone()?, file)))
        .map_err(|err| failed(&err.to_string()))?;

    let mut command = limited(&program(&settings.tectonic));
    command
        .current_dir(&folder.0)
        .env_clear()
        .env("HOME", &folder.0)
        .args(["-X", "compile", "--untrusted"])
        .stdin(Stdio::null())
        .stdout(log.0)
        .stderr(log.1)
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

    let mut child = command.spawn().map_err(|err| {
        if err.kind() == std::io::ErrorKind::NotFound {
            missing("tectonic program", &err)
        } else {
            failed(&format!("could not start tectonic: {err}"))
        }
    })?;
    let status = if let Ok(status) = tokio::time::timeout(COMPILE_LIMIT, child.wait()).await {
        status.map_err(|err| failed(&err.to_string()))?
    } else {
        // Wait for the kill, so nothing writes into the folder after it is removed.
        let _ = child.start_kill();
        let _ = child.wait().await;
        return Err(failed("timed out"));
    };
    if !status.success() {
        let log = std::fs::read(folder.0.join("tectonic.log")).unwrap_or_default();
        return Err(failed(&errors_only(&String::from_utf8_lossy(&log))));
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

/// The compile program, under `prlimit` where the system has it (util-linux): it limits the
/// processor time, memory and file size, then becomes the program, so a kill still ends the
/// compile.
fn limited(tectonic: &Path) -> Command {
    let prlimit = program(Path::new("prlimit"));
    if cfg!(target_os = "linux") && prlimit.is_absolute() {
        let mut command = Command::new(prlimit);
        command.args(CHILD_LIMITS).arg("--").arg(tectonic);
        command
    } else {
        Command::new(tectonic)
    }
}

/// The child gets no `PATH`, so a bare program name is found with the server's.
fn program(tectonic: &Path) -> PathBuf {
    if tectonic.components().count() > 1 {
        // The child runs in the compile folder, so a relative path is made absolute first.
        return std::env::current_dir()
            .map_or_else(|_| tectonic.to_path_buf(), |dir| dir.join(tectonic));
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

/// The error lines of a failed compile. TeX's context lines (`l.12 ...`) echo the document,
/// which holds client and bank details, so they never reach the log.
fn errors_only(log: &str) -> String {
    log.lines()
        .filter(|line| line.starts_with('!') || line.starts_with("error:"))
        .take(10)
        .collect::<Vec<_>>()
        .join("\n")
}

fn prepare(fonts_dir: &Path, folder: &Path, source: &str, images: &[Image]) -> std::io::Result<()> {
    #[cfg_attr(not(unix), allow(unused_mut))]
    let mut builder = std::fs::DirBuilder::new();
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(folder)?;
    fill(fonts_dir, folder, source, images)
}

/// Writes a document's LaTeX source, fonts and pictures into a folder that exists, as a compile
/// finds them. The image build warms Tectonic's cache with it.
///
/// # Errors
///
/// Characters no font covers, or a file that cannot be read or written.
pub fn write_source(
    fonts_dir: &Path,
    folder: &Path,
    document: latex::Document,
    images: &[Image],
) -> std::io::Result<()> {
    let source = document.finish().map_err(|latex::Unsupported(chars)| {
        std::io::Error::other(format!("unsupported characters: {chars:?}"))
    })?;
    fill(fonts_dir, folder, &source, images)
}

fn fill(fonts_dir: &Path, folder: &Path, source: &str, images: &[Image]) -> std::io::Result<()> {
    for (name, file) in FONTS {
        std::fs::copy(fonts_dir.join(file), folder.join(name))?;
    }
    for image in images {
        std::fs::write(folder.join(image.name), &image.bytes)?;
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
        settings.only_cached = std::env::var_os("TECTONIC_ONLINE").is_none();
        settings
    }

    #[tokio::test]
    async fn uncovered_characters_stop_before_compiling() {
        let mut doc = latex::Document::new();
        doc.markup(PREAMBLE)
            .markup("\\begin{document}")
            .text("漢")
            .markup("\\end{document}");
        let err = compile(&settings(), doc, Vec::new()).await.unwrap_err();
        assert_eq!(err.code(), "unsupported_characters");
    }

    #[tokio::test]
    async fn a_missing_program_or_font_folder_is_unavailable_not_failed() {
        let mut doc = latex::Document::new();
        doc.markup(PREAMBLE)
            .markup("\\begin{document}x\\end{document}");
        let absent = PdfSettings {
            fonts_dir: std::env::temp_dir().join("arknox-no-such-fonts"),
            ..PdfSettings::default()
        };
        let err = compile(&absent, doc, Vec::new()).await.unwrap_err();
        assert_eq!(err.code(), "pdf_unavailable");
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
            "\n\nstarts with blank lines\n\n\nand -- keeps \"quotes\" ``as'' typed\n",
        ] {
            doc.text(value).markup("\\par\n");
        }
        doc.begin_rtl()
            .text("المجموع INR 1,000.00 (नमूना)")
            .end_rtl();
        for html in [
            "<p><strong><a href=\"https://x.org/a b?a=1&amp;b=2#f\">link</a> after</strong></p>",
            "<strong><p>a</p><p>b</p></strong><u><ul><li>c</li></ul></u>",
            "<a href=\"https://x.org\"><p>d</p></a><ul></ul><ul>x<br><li>e</li></ul>",
            "<strong><h2>f</h2></strong><ol><li>g<ul><li>h</li></ul></li></ol>",
        ] {
            rich::write(&mut doc, html);
        }
        doc.markup("\\end{document}\n");
        let pdf = compile(&settings(), doc, Vec::new()).await.unwrap();
        assert!(pdf.starts_with(b"%PDF"));
    }
}
