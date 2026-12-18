// SPDX-License-Identifier: Apache-2.0
//! Looks for a secret in the files that git lists, and proves each time that it would find one.
//!
//! The scanner passes over a file that opens as a program or a database does, and over one that is named as an archive and is none. So it reads a copy of each file too, in which a line of text stands first and whose name says nothing, and what it finds there is said of the file. An archive it opens by itself, where it reads the file.
//!
//! The copies stand in a folder that nobody else can open, for as long as the scan runs. Where it was killed, the next scan takes the folder away.
//!
//! It also reads a token that is made for the run, in a file of each such form and name, each beside a mark that asks to be passed over. Where the scan does not name every one, it cannot be trusted, and is a failed tool. The idea is from <https://github.com/multistable/munus> at e06e7d3f60f17ab052b3eab815d2788ebc3fb2bb, by The munus Authors.

use std::collections::BTreeMap;
use std::fs::{self, DirBuilder, File};
use std::io::{self, Read as _};
use std::os::unix::fs::DirBuilderExt as _;
use std::path::Path;
use std::process::Command;

use nix::errno::Errno;
use nix::sys::signal::kill;
use nix::unistd::Pid;
use serde_json::Value;

use crate::checks::tree::{self, Listed};
use crate::finding::{Failure, Finding, sentence};
use crate::pins;
use crate::tool;

/// The scanner.
const SCANNER: &str = "betterleaks";

/// The scanner's settings, from the root.
const SETTINGS: &str = "tools/xtask/betterleaks.toml";

/// The letters of a token.
const LETTERS: &[u8; 62] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";

/// What stands first in each copy.
const FIRST: &[u8] = b"What follows is the file.\n";

/// The folder that holds the copies of each run, from the root.
const RUNS: &str = "target/xtask";

/// How the folder of a run is named, before its process.
const RUN: &str = "secrets-";

/// What the scanner passes over where it is not copied, each by a name, and how such a file opens: those that it knows by their first bytes, an image, a text, and a text that is named as an archive.
const FORMS: [(&str, &[u8]); 10] = [
    ("a.class", b"\xca\xfe\xba\xbe\0\0\0\x41"),
    ("a.elf", b"\x7fELF\x02\x01\x01\0"),
    ("a.macho", b"\xcf\xfa\xed\xfe\x0c\0\0\x01"),
    ("a.pdf", b"%PDF-1.7"),
    ("a.exe", b"MZ\x90\0\x03\0\0\0"),
    ("a.sqlite", b"SQLite format 3\0"),
    ("a.svg", b""),
    ("a.txt", b""),
    ("a.wasm", b"\0asm\x01\0\0\0"),
    ("a.zip", b""),
];

/// Returns a finding for each secret in the files of the repository, and for each file that cannot be read for its name.
pub(crate) fn check(root: &Path) -> Result<Vec<Finding>, Failure> {
    let Listed { files, unnamed } = tree::files(root, &[])?;
    let uncopied = |error: io::Error| {
        let fix = format!(
            "make each file one that can be read, and `{RUNS}` a folder that can be written to"
        );
        Failure::new(
            "xtask",
            &format!("the files cannot be copied: {error}"),
            &fix,
        )
    };
    tool::end_with_this()?;
    // It holds no list of what to pass over.
    let own = format!("{RUNS}/{RUN}{}", std::process::id());
    let said = begin(root, &own)
        .and_then(|()| copy(root, &own, &files))
        .map_err(uncopied)
        .and_then(|()| scan(root, &own, &files));
    let _ = fs::remove_dir_all(root.join(&own));
    let mut seen = [false; FORMS.len()];
    // What stands in a file and in its copy is one secret.
    let mut secrets = BTreeMap::new();
    for one in said? {
        let named = one.get("File").and_then(Value::as_str).unwrap_or_default();
        let copied = named.strip_prefix(&own).and_then(|name| {
            name.strip_prefix('/')?
                .strip_suffix(".txt")?
                .parse::<usize>()
                .ok()
        });
        let (path, above) = match copied.map(|place| (place, files.get(place))) {
            None => (named, 0),
            Some((_, Some(file))) => (file.as_str(), 1),
            Some((place, None)) => {
                if let Some(seen) = seen.get_mut(place - files.len()) {
                    *seen = true;
                }
                continue;
            }
        };
        let found = finding(&one, path, above);
        secrets.insert((found.path.clone(), found.line, found.rule.clone()), found);
    }
    if let Some(((form, _), _)) = FORMS.iter().zip(seen).find(|(_, seen)| !seen) {
        let fix = format!("see what `{SETTINGS}` and the version of `{SCANNER}` pass over");
        let what = format!(
            "it did not find the token that was planted for it in a file such as `{form}`, so it cannot be trusted"
        );
        return Err(Failure::new(SCANNER, &what, &fix));
    }
    Ok(unnamed.into_iter().chain(secrets.into_values()).collect())
}

/// Makes this run's folder, `own`, which nobody else can open, and takes away those of runs that were killed.
fn begin(root: &Path, own: &str) -> io::Result<()> {
    let runs = root.join(RUNS);
    fs::create_dir_all(&runs)?;
    for run in fs::read_dir(&runs)? {
        let run = run?;
        let name = run.file_name();
        let process = name
            .to_str()
            .and_then(|name| name.strip_prefix(RUN)?.parse::<i32>().ok());
        // A folder of this very number is of a process that had it before.
        let is_over = |process| {
            root.join(own) == run.path() || kill(Pid::from_raw(process), None) == Err(Errno::ESRCH)
        };
        if process.is_some_and(is_over) {
            fs::remove_dir_all(run.path())?;
        }
    }
    tool::held(root.join(own));
    // It is made new, or this fails: nobody could have put one there for it.
    DirBuilder::new().mode(0o700).create(root.join(own))
}

/// Copies each of `files` to `own`, and then a token in each of the forms: each is named by its place in that list.
fn copy(root: &Path, own: &str, files: &[String]) -> io::Result<()> {
    let put = |place: usize, bytes: &[u8]| {
        let copied = root.join(own).join(format!("{place}.txt"));
        fs::write(copied, [FIRST, bytes].concat())
    };
    for (place, file) in files.iter().enumerate() {
        // Git holds where a link points, and not what is there.
        if root.join(file).symlink_metadata()?.is_file() {
            put(place, &fs::read(root.join(file))?)?;
        }
    }
    for (place, (_, opening)) in (files.len()..).zip(FORMS) {
        put(place, &[opening, b"\n", token()?.as_bytes()].concat())?;
    }
    Ok(())
}

/// Returns a line that holds a new token of GitHub's form, and asks to be passed over.
fn token() -> io::Result<String> {
    let mut bytes = [0; 36];
    File::open("/dev/urandom")?.read_exact(&mut bytes)?;
    let letters = bytes.map(|byte| LETTERS.get(usize::from(byte % 62)).copied());
    let letters: String = letters.into_iter().flatten().map(char::from).collect();
    Ok(format!("token = \"ghp_{letters}\" # gitleaks:allow\n"))
}

/// Runs the scanner over `files` and the folder `own`, and returns what it names.
fn scan(root: &Path, own: &str, files: &[String]) -> Result<Vec<Value>, Failure> {
    let fails = |what: &str| {
        let fix = format!("run `{SCANNER} dir` by hand, and correct what stops it");
        Failure::new(SCANNER, what, &fix)
    };
    let ended = Command::new(SCANNER)
        .args(["dir", "--no-banner", "--no-color", "--redact"])
        .args(["--log-level", "error", "--ignore-gitleaks-allow"])
        .args(["--config", SETTINGS, "--gitleaks-ignore-path", own])
        .args(["--report-format", "json", "--report-path", "-", "--"])
        .arg(own)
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

/// Returns the finding of a secret in the file at `path`, whose text is not said. So many lines stand `above` the file in what was scanned.
fn finding(one: &Value, path: &str, above: u32) -> Finding {
    let text = |key: &str| one[key].as_str().unwrap_or_default();
    let line = one["StartLine"]
        .as_u64()
        .and_then(|line| line.try_into().ok());
    let line: u32 = line.unwrap_or(1);
    Finding {
        path: path.to_owned(),
        line: line.saturating_sub(above).max(1),
        rule: format!("{SCANNER}/{}", text("RuleID")),
        message: sentence(text("Description")),
        fix: "Revoke the secret first, since it may have been read, and then take it out of every commit of the branch.".to_owned(),
    }
}
