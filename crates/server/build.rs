//! THIRD-PARTY-NOTICES.md (the repository root, written by tools/notices/notices.py) goes into the
//! binary deflate-compressed: src/notices.rs includes `$OUT_DIR/THIRD-PARTY-NOTICES.md.deflate`.
//! Compressed it is about a fifth of its size.

use std::io::Write as _;
use std::path::PathBuf;

fn main() {
    // Read when the script runs, not when it is compiled: a target folder shared by two checkouts
    // keeps one compiled script for both.
    let manifest = std::env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR");
    let source = PathBuf::from(manifest).join("../../THIRD-PARTY-NOTICES.md");
    println!("cargo:rerun-if-changed={}", source.display());
    let text = std::fs::read(&source).unwrap_or_else(|e| {
        panic!(
            "{} cannot be read ({e}). It is at the repository root; a build outside the repository \
             (a Docker stage, a copy of crates/) must copy it there too.",
            source.display()
        )
    });
    let mut encoder = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::best());
    encoder.write_all(&text).expect("compress");
    let out = PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR")).join("THIRD-PARTY-NOTICES.md.deflate");
    std::fs::write(&out, encoder.finish().expect("compress")).expect("write the compressed notices");
}
