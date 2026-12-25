// SPDX-License-Identifier: Apache-2.0
//! Writes the committed files that the crate's types state: the generator of `contracts/`.
//!
//! Run from anywhere in the repository:
//!
//! - `cargo run --package firstorder-wire --example schemas` writes each file that is stale, and prints `wrote <path>`, and removes each file of `contracts/` that no type writes, and prints `removed <path>`;
//! - with `-- --check` it changes nothing, prints `stale <path>` with the command that mends it for each, and exits 1.

use std::io::{ErrorKind, Write as _};
use std::path::Path;
use std::process::ExitCode;

/// The folder that the files are written to: each file in it is one that a type writes, so that no schema is published that no type states.
const FOLDER: &str = "contracts/";

#[expect(
    clippy::disallowed_methods,
    reason = "this command's report is read by a person and by CI"
)]
fn main() -> Result<ExitCode, Box<dyn std::error::Error>> {
    let words: Vec<_> = std::env::args_os().skip(1).collect();
    let check = words == ["--check"];
    if !check && !words.is_empty() {
        return Err("give nothing, which writes the files, or `--check`".into());
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut stdout = std::io::stdout().lock();
    let mut exit = ExitCode::SUCCESS;
    let files = firstorder_wire::generated();
    let mut left = Vec::new();
    for entry in std::fs::read_dir(root.join(FOLDER))? {
        let entry = entry?;
        let path = format!("{FOLDER}{}", entry.file_name().to_string_lossy());
        if entry.file_type()?.is_file() && files.iter().all(|file| file.path != path) {
            left.push((path, entry.path()));
        }
    }
    left.sort();
    for (path, place) in left {
        if check {
            exit = ExitCode::FAILURE;
            writeln!(
                stdout,
                "stale {path}: run `cargo run --package firstorder-wire --example schemas`, which removes it, and commit what it changes"
            )?;
        } else {
            std::fs::remove_file(place)?;
            writeln!(stdout, "removed {path}")?;
        }
    }
    for file in files {
        let place = root.join(file.path);
        let committed = match std::fs::read_to_string(&place) {
            Ok(text) => Some(text),
            Err(error) if error.kind() == ErrorKind::NotFound => None,
            Err(error) => return Err(error.into()),
        };
        if !file.stale(committed.as_deref()) {
            continue;
        }
        if check {
            exit = ExitCode::FAILURE;
            writeln!(
                stdout,
                "stale {}: run `cargo run --package firstorder-wire --example schemas`, and commit what it writes",
                file.path
            )?;
        } else {
            std::fs::write(&place, &file.text)?;
            writeln!(stdout, "wrote {}", file.path)?;
        }
    }
    Ok(exit)
}
