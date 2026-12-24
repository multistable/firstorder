// SPDX-License-Identifier: Apache-2.0
//! The programs that the tests start, each run once before any test is timed.
//!
//! A system may check a newly built program on its first run, before it lets it start, and that check can take seconds on a machine at work. Every test that starts the program then waits on that one run together, and a test's limit of a few seconds ends each of them, though nothing in the test is slow. A program that has run once starts at once, so this command runs each one first, outside any limit of a test, in CI as on a laptop.
//!
//! Nextest's listing builds the tests as its run builds them, and runs each test binary once to list it, which is all that a test needs that starts its own binary again. Each program of the workspace that the listing names, which a test starts by `CARGO_BIN_EXE_<name>`, is then run once, with no words and no input, and what it does is not read. The tests' check, which comes next, finds the build done, and runs the very files that ran here.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::Value;

use crate::finding::{Failure, Finding};
use crate::tool::inside;

/// The words of nextest's listing, after the program: the build of the tests' check, `test` in `members.toml`, whose other words change what it prints and not what it builds. Where crates are named, each `--package` stands in the place of `--workspace`.
const LISTING: [&str; 6] = [
    "nextest",
    "list",
    "--locked",
    "--workspace",
    "--message-format",
    "json",
];

/// What to do where the listing cannot be run or read.
const FIX: &str = "Run it as `cargo xtask verify` runs it, with the pinned tools on `PATH`, which `cargo xtask doctor --install` puts in place";

/// Runs once each program that the tests of the crates `named` start, or of every crate where none is named, and returns no finding. A build that fails is the tests' check's to say, as it builds the same; where the listing cannot be run, or what it printed cannot be read, the failure says so.
pub(crate) fn check(root: &Path, named: &[String]) -> Result<Vec<Finding>, Failure> {
    let packages = named.iter().flat_map(|name| ["--package", name.as_str()]);
    let packages: Vec<&str> = packages.collect();
    let words = LISTING.iter().flat_map(|word| match *word {
        "--workspace" if !packages.is_empty() => packages.clone(),
        _ => vec![*word],
    });
    let words: Vec<&str> = words.collect();
    let line = format!("cargo-nextest {}", words.join(" "));
    let mut nextest = Command::new("cargo-nextest");
    inside(&mut nextest, root);
    let listed = nextest
        .args(&words)
        .current_dir(root)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .map_err(|error| {
            let what = format!("`{line}` cannot be run: {error}");
            Failure::new("cargo-nextest", &what, FIX)
        })?;
    if !listed.status.success() {
        return Ok(Vec::new());
    }
    let programs = programs(&listed.stdout).ok_or_else(|| {
        let what = format!("what `{line}` printed is not a listing that names its programs");
        Failure::new("cargo-nextest", &what, FIX)
    })?;
    for program in programs {
        // The run is the point: what the program says, and how it ends, are not read.
        let _ = Command::new(program)
            .current_dir(root)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    Ok(Vec::new())
}

/// Returns the whole path of each program of the workspace that nextest's listing, `printed`, names, or none where it is not a listing.
fn programs(printed: &[u8]) -> Option<Vec<PathBuf>> {
    let listed: Value = serde_json::from_slice(printed).ok()?;
    let built = listed.get("rust-build-meta")?;
    let target = Path::new(built.get("target-directory")?.as_str()?);
    let mut all = Vec::new();
    for of_a_package in built.get("non-test-binaries")?.as_object()?.values() {
        for binary in of_a_package.as_array()? {
            if binary.get("kind")?.as_str()? == "bin-exe" {
                all.push(target.join(binary.get("path")?.as_str()?));
            }
        }
    }
    Some(all)
}

#[cfg(test)]
mod tests {
    //! The programs that a listing names.

    use std::path::PathBuf;

    use super::programs;

    /// Each program of the workspace that a listing names is found under the build's folder, and nothing else that it names is.
    ///
    /// Scenario: a listing, as nextest prints one, names two packages' programs and a library of one of them; then a line that is no listing.
    ///
    /// Expected behavior:
    /// - the programs are the two, each under the build's folder;
    /// - of the line that is no listing there are none.
    #[test]
    fn the_programs_are_those_of_the_workspace_that_the_listing_names() {
        let listing = r#"{"rust-build-meta": {"target-directory": "/w/target", "non-test-binaries": {
            "a": [{"name": "a", "kind": "bin-exe", "path": "debug/a"}, {"name": "a", "kind": "cdylib", "path": "debug/liba.dylib"}],
            "b": [{"name": "b", "kind": "bin-exe", "path": "debug/b"}]
        }}, "rust-suites": {}}"#;

        let named = programs(listing.as_bytes());
        let none = programs(b"error: no listing");

        let built = |name: &str| PathBuf::from("/w/target/debug").join(name);
        assert_eq!(named, Some(vec![built("a"), built("b")]));
        assert_eq!(none, None);
    }
}
