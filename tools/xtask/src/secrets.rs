// SPDX-License-Identifier: Apache-2.0
//! Looks for a secret in the files that git lists, and proves each time that it would find one.
//!
//! The scan reads one file more: a token that is made for the run, in an image's name and beside a mark that asks the scanner to pass it over. Where the scan does not name that token, it cannot be trusted, and is a failed tool. The idea is from <https://github.com/multistable/munus> at e06e7d3f60f17ab052b3eab815d2788ebc3fb2bb, by The munus Authors.

use std::fs::{self, File};
use std::io::Read as _;
use std::path::Path;
use std::process::Command;

use serde_json::Value;

use crate::finding::{Failure, Finding, sentence};
use crate::{pins, tree};

/// The scanner.
const SCANNER: &str = "betterleaks";

/// The scanner's settings, from the root.
const SETTINGS: &str = "tools/xtask/betterleaks.toml";

/// The letters of a token.
const LETTERS: &[u8; 62] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";

/// Returns a finding for each secret in the files of the repository.
pub(crate) fn check(root: &Path) -> Result<Vec<Finding>, Failure> {
    let files = tree::files(root, &[])?;
    // Nothing else reads this run's own folder, and it holds no list of what to pass over.
    let own = format!("target/xtask/secrets-{}", std::process::id());
    let planted = format!("{own}/planted.svg");
    let unwritten = |error: std::io::Error| {
        let fix = "make `target/xtask` a folder that can be written to";
        Failure::new("xtask", &format!("no token can be planted: {error}"), fix)
    };
    let plant = || {
        fs::create_dir_all(root.join(&own))?;
        fs::write(root.join(&planted), token()?)
    };
    let said = plant()
        .map_err(unwritten)
        .and_then(|()| scan(root, &own, &planted, &files));
    let _ = fs::remove_dir_all(root.join(&own));
    let (seen, secrets): (Vec<Value>, Vec<Value>) = said?
        .into_iter()
        .partition(|one| one["File"] == planted.as_str());
    if seen.is_empty() {
        let fix = format!("see what `{SETTINGS}` and the version of `{SCANNER}` pass over");
        return Err(Failure::new(
            SCANNER,
            "it did not find the token that was planted for it, so it cannot be trusted",
            &fix,
        ));
    }
    Ok(secrets.iter().map(finding).collect())
}

/// Returns a line that holds a new token of GitHub's form, and asks to be passed over.
fn token() -> std::io::Result<String> {
    let mut bytes = [0; 36];
    File::open("/dev/urandom")?.read_exact(&mut bytes)?;
    let letters = bytes.map(|byte| LETTERS.get(usize::from(byte % 62)).copied());
    let letters: String = letters.into_iter().flatten().map(char::from).collect();
    Ok(format!("token = \"ghp_{letters}\" # gitleaks:allow\n"))
}

/// Runs the scanner over `files` and `planted`, and returns what it names.
fn scan(root: &Path, own: &str, planted: &str, files: &[String]) -> Result<Vec<Value>, Failure> {
    let fails = |what: &str| {
        let fix = format!("run `{SCANNER} dir` by hand, and correct what stops it");
        Failure::new(SCANNER, what, &fix)
    };
    let ended = Command::new(SCANNER)
        .args(["dir", "--no-banner", "--no-color", "--redact"])
        .args(["--log-level", "error", "--ignore-gitleaks-allow"])
        .args(["--config", SETTINGS, "--gitleaks-ignore-path", own])
        .args(["--report-format", "json", "--report-path", "-", "--"])
        .arg(planted)
        .args(files)
        .env("PATH", pins::path(root)?)
        .current_dir(root)
        .output()
        .map_err(|error| fails(&format!("it did not start: {error}")))?;
    let report = serde_json::from_slice(&ended.stdout);
    report.map_err(|_| {
        let why = String::from_utf8_lossy(&ended.stderr).into_owned();
        fails(&format!("it ended with {}: {why}", ended.status))
    })
}

/// Returns the finding of a secret, whose text is not said.
fn finding(one: &Value) -> Finding {
    let text = |key: &str| one[key].as_str().unwrap_or_default();
    let line = one["StartLine"]
        .as_u64()
        .and_then(|line| line.try_into().ok());
    Finding {
        path: text("File").to_owned(),
        line: line.unwrap_or(1),
        rule: format!("{SCANNER}/{}", text("RuleID")),
        message: sentence(text("Description")),
        fix: "Revoke the secret first, since it may have been read, and then take it out of every commit of the branch.".to_owned(),
    }
}
