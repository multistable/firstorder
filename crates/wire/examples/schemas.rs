// SPDX-License-Identifier: Apache-2.0
//! Writes the committed files that the crate's types and its table of the endpoints state: the generator of `contracts/`.
//!
//! Run from anywhere in the repository:
//!
//! - `cargo run --package firstorder-wire --example schemas` removes each entry of `contracts/` that is neither a folder nor a file at a name that `firstorder_wire::generated` lists, such as a link at any name, and prints `removed <path>`, never touching what a link points at; then it writes each file that is stale, and prints `wrote <path>`; a folder there it leaves, prints `stale <path>` for, and exits 6;
//! - with `-- --check` it changes nothing, prints `stale <path>` with what mends it for each such entry and each stale file, and exits 6 where there is one.
//!
//! Where a field of an object does not state what it must (OUT-004, OUT-005), it says each on standard error, one to a line, writes and judges nothing, and exits 1. Where it fails, as on a file that it cannot read, it exits 1 too, whatever it printed before: what it did not reach is not judged.

use std::io::{ErrorKind, Write as _};
use std::path::Path;
use std::process::ExitCode;

/// The folder that the files are written to: each entry in it is a file, not a link or a folder, at a name that `generated` lists, so that nothing is published that neither a type nor the table states, or that another file holds.
const FOLDER: &str = "contracts/";

/// The exit where an entry is stale, which `cargo xtask gen` tells from a failure's, 1.
const STALE: u8 = 6;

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
    // Asked before anything is written, so that no contract is published with a field that does not state what it must.
    let owed = firstorder_wire::object::unstated(&files);
    if !owed.is_empty() {
        let mut stderr = std::io::stderr().lock();
        for line in owed {
            writeln!(stderr, "{line}")?;
        }
        return Ok(ExitCode::FAILURE);
    }
    // Each entry that is not a file at a name that `generated` lists, whatever its kind and whatever it points at, as the folder holds it: a link is never followed. A folder sorts first, so that a write says it before it removes anything.
    let mut left = Vec::new();
    for entry in std::fs::read_dir(root.join(FOLDER))? {
        let entry = entry?;
        let path = format!("{FOLDER}{}", entry.file_name().to_string_lossy());
        let kind = entry.file_type()?;
        if !kind.is_file() || files.iter().all(|file| file.path != path) {
            left.push((!kind.is_dir(), path, entry.path()));
        }
    }
    left.sort();
    // The entries said to be stale, which the files are not read through: one entry is one finding, and a folder is never read as a file.
    let mut named = Vec::new();
    for (removed, path, place) in left {
        if check || !removed {
            exit = ExitCode::from(STALE);
            let mend = if removed {
                "run `cargo run --package firstorder-wire --example schemas`, which removes it"
            } else {
                "remove the folder, which no type writes and that command leaves"
            };
            writeln!(stdout, "stale {path}: {mend}, and commit what it changes")?;
            named.push(path);
        } else {
            std::fs::remove_file(place)?;
            writeln!(stdout, "removed {path}")?;
        }
    }
    for file in files {
        if named.iter().any(|path| *path == file.path) {
            continue;
        }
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
            exit = ExitCode::from(STALE);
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
