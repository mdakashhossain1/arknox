//! Stands in for Tectonic in tests (`settings.pdf` in `config/test.yaml`): writes a PDF header
//! followed by the LaTeX source, so tests can read what the document would print.

use std::fs;

fn main() -> std::io::Result<()> {
    let mut pdf = b"%PDF-1.4\n".to_vec();
    pdf.extend(fs::read("main.tex")?);
    fs::write("main.pdf", pdf)
}
