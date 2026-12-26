// SPDX-License-Identifier: Apache-2.0
//! The generated files: `gen` writes each from its source, and each hub's first line and map; `gen --check` names each generated file that its source would write otherwise. Where a generator leaves an entry that it never removes, since no type writes it, `gen` fails as `gen --check` does, with the generator's own fix. A stale hub is named by `GUIDE-003` alone, in `cargo xtask guides`, so that one fault is one finding.

use std::path::Path;
use std::process::Command;

use crate::finding::{Failure, Finding};
use crate::registry;
use crate::tool::inside;

/// The programs that write the files, each by its words after `cargo`. With `--check`, each prints `stale <path>: <what to do>` and writes nothing; without it, each prints the same line for what it leaves.
const GENERATORS: [&str; 1] = ["run --locked --quiet --package firstorder-wire --example schemas"];

/// Writes every generated file, and returns what the generators said. Where a generator left an entry, the write fails, naming each such entry, with the generator's own fix.
pub(crate) fn write(root: &Path) -> Result<String, Failure> {
    // The hubs first: they need no build, and a hub that cannot be written is said before a generator runs.
    let hubs = super::guides::write(root)?;
    let written: String = GENERATORS
        .iter()
        .map(|words| run(root, words, &[]))
        .collect::<Result<_, _>>()?;
    let left: Vec<(&str, &str)> = stale(&written).collect();
    if let Some((_, mend)) = left.first() {
        let paths: Vec<String> = left.iter().map(|(path, _)| format!("`{path}`")).collect();
        let what = format!(
            "`gen` leaves {}, which no type writes and which it never removes",
            paths.join(", ")
        );
        return Err(Failure::new("xtask", &what, mend));
    }
    Ok(hubs + &written)
}

/// Returns a finding for each generated file that is stale.
pub(crate) fn check(root: &Path) -> Result<Vec<Finding>, Failure> {
    let fix = registry::fix("gen")?;
    let mut findings = Vec::new();
    for words in GENERATORS {
        let said = run(root, words, &["--", "--check"])?;
        findings.extend(stale(&said).map(|(path, _)| Finding {
            path: path.to_owned(),
            line: 1,
            rule: "gen".to_owned(),
            message: "It is not what its source writes now: a file that differs or is missing, a link, or a file or a folder that no type writes.".to_owned(),
            fix: fix.clone(),
        }));
    }
    Ok(findings)
}

/// Returns the path and the fix of each `stale <path>: <what to do>` line that a generator printed.
fn stale(said: &str) -> impl Iterator<Item = (&str, &str)> {
    said.lines()
        .filter_map(|line| line.strip_prefix("stale ")?.split_once(": "))
}

/// Runs a generator, and returns what it printed. With `--check` it exits 1 where a file is stale, and says so.
fn run(root: &Path, words: &str, more: &[&str]) -> Result<String, Failure> {
    let fails = |why: &str| {
        let fix = format!("run `cargo {words}`, and correct what it says");
        Failure::new("cargo", &format!("a generator failed: {why}"), &fix)
    };
    let mut cargo = Command::new("cargo");
    inside(&mut cargo, root);
    let cargo = cargo.args(words.split(' ')).args(more).current_dir(root);
    let said = cargo.output().map_err(|error| fails(&error.to_string()))?;
    let printed = String::from_utf8_lossy(&said.stdout).into_owned();
    if said.status.success() || printed.starts_with("stale ") {
        Ok(printed)
    } else {
        Err(fails(String::from_utf8_lossy(&said.stderr).trim()))
    }
}
