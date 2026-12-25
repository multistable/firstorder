// SPDX-License-Identifier: Apache-2.0
//! Writes the committed files that the crate's types state: the generator of `contracts/`.
//!
//! Run from anywhere in the repository:
//!
//! - `cargo run --package firstorder-wire --example schemas` writes each file that is stale, and prints `wrote <path>`, and removes each file or link of `contracts/` that no type writes, and prints `removed <path>`; a folder there it leaves, prints `stale <path>` for, and exits 1;
//! - with `-- --check` it changes nothing, prints `stale <path>` with what mends it for each entry, and exits 1.

use std::io::{ErrorKind, Write as _};
use std::path::Path;
use std::process::ExitCode;

/// The folder that the files are written to: each entry in it, a file, a link or a folder, is one that a type writes, so that no schema is published that no type states.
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
    // Each entry that no type writes, whatever its kind, as the folder holds it: a link is never followed. A folder sorts first, so that a write says it before it removes anything.
    let mut left = Vec::new();
    for entry in std::fs::read_dir(root.join(FOLDER))? {
        let entry = entry?;
        let path = format!("{FOLDER}{}", entry.file_name().to_string_lossy());
        if files.iter().all(|file| file.path != path) {
            left.push((!entry.file_type()?.is_dir(), path, entry.path()));
        }
    }
    left.sort();
    for (removed, path, place) in left {
        if check || !removed {
            exit = ExitCode::FAILURE;
            let mend = if removed {
                "run `cargo run --package firstorder-wire --example schemas`, which removes it"
            } else {
                "remove the folder, which no type writes and that command leaves"
            };
            writeln!(stdout, "stale {path}: {mend}, and commit what it changes")?;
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
