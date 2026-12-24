test-only-google-signer.der is an RSA key made only to sign tokens in `tests/models/job_tokens.rs`.
It signs nothing real and is trusted nowhere.

`fake_tectonic.rs` stands in for Tectonic in tests, on every system: it writes a PDF header
followed by the LaTeX source, so tests can check what a document prints. It is the binary
`fake-tectonic` in `Cargo.toml`, which `cargo test` builds. `fonts/` holds empty files with the Noto
names the renderer copies; the stand-in never reads them.
