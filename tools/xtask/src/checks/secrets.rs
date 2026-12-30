// SPDX-License-Identifier: Apache-2.0
//! Looks for a secret in the files that git lists, and proves each time that it would find one.
//!
//! The scanner passes over a file whose name its own settings list, as an image's or a lock file's, and over most that open or are named as an archive and are none. So it reads a copy of each file too, in which a line of text stands first and whose name says nothing, and what it finds there is said of the file. An archive it opens by itself, where it reads the file.
//!
//! The copies stand in a folder that nobody else can open, for as long as the scan runs. Where it was killed, the next scan takes the folder away.
//!
//! It also reads a token that is made for the run, in a file of each such form and name, each beside a mark that asks to be passed over. Where the scan does not name every one, it cannot be trusted, and is a failed tool. The idea is from <https://github.com/multistable/munus> at e06e7d3f60f17ab052b3eab815d2788ebc3fb2bb, by The munus Authors.

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{self, Read as _};
use std::path::Path;
use std::process::{Command, ExitStatus};

use serde::Deserialize;
use serde_json::Value;

use crate::checks::tree::{self, Listed};
use crate::finding::{Failure, Finding, sentence};
use crate::pins;
use crate::registry;
use crate::tool::{self, Scratch};

/// The scanner.
const SCANNER: &str = "betterleaks";

/// The scanner's settings, from the root.
const SETTINGS: &str = "tools/xtask/betterleaks.toml";

/// The flags by which no secret that is found leaves this machine, whatever a variable says: the scanner can send each to the service that it opens, to say whether it is good and what it may do there. That shows only where a service answers, so no test holds that the scanner heeds them, and review does.
const UNSENT: [&str; 2] = ["--validate=false", "--analyze=false"];

/// The letters of a token: each digit and each letter but `L` and `l`, so that the filter that the pinned scanner runs over the findings of every rule passes over no token. The filter is thirteen patterns, each held to the whole of a secret, and two fixed texts that a secret may hold anywhere. No pattern matches what opens with `ghp_`. The first text is the alphabet in order, in any case: a token of every letter could hold it, and one with no `l` cannot. The second holds hyphens, and a token holds none. The filter stands in the scanner's own settings: read it again, whole, where the pin moves.
const LETTERS: &[u8; 60] = b"0123456789ABCDEFGHIJKMNOPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";

/// What stands first in each copy.
const FIRST: &[u8] = b"What follows is the file.\n";

/// The forms of file that a token is planted in, each by a name, and how such a file opens: those that are known by their first bytes, an image, a text, and a text that is named as an archive.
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

/// What the scanner prints, as far as it is read.
#[derive(Deserialize)]
struct Report {
    /// Each secret that it found, as it says it.
    findings: Vec<Value>,
}

/// Returns a finding for each secret in the files of the repository, and for each file that cannot be read for its name.
pub(crate) fn check(root: &Path) -> Result<Vec<Finding>, Failure> {
    let Listed { files, unnamed } = tree::files(root, &[])?;
    let read = |_, file: &str| {
        // Git holds where a link points, and not what is there.
        let path = root.join(file);
        let held = path.symlink_metadata().map(|held| held.is_file());
        held.and_then(|held| held.then(|| fs::read(path)).transpose())
            .map_err(|error| tool::unreadable(file, &error))
    };
    let found = judged(root, &files, &files, read)?;
    Ok(unnamed.into_iter().chain(found).collect())
}

/// Returns a finding for each secret in a file that one of `commits` holds and no branch of `remote` has, by the path that it stood at. A secret that a later commit takes out is found too.
pub(crate) fn pushed(
    root: &Path,
    remote: &str,
    commits: &[String],
) -> Result<Vec<Finding>, Failure> {
    let git = |words: &[&str]| {
        let fails = |why: String| Failure::new("git", &why, "see that the commits are there");
        tool::git(root, words).map_err(fails)
    };
    let not = format!("--remotes={remote}");
    let mut words = vec![
        "rev-list",
        "--objects",
        "--filter=object:type=blob",
        "--filter-provided-objects",
    ];
    words.extend(commits.iter().map(String::as_str));
    words.extend(["--not", &not]);
    let listed = String::from_utf8_lossy(&git(&words)?).into_owned();
    let (blobs, files): (Vec<&str>, Vec<String>) = listed
        .lines()
        .filter_map(|line| line.split_once(' '))
        .map(|(blob, path)| (blob, path.to_owned()))
        .unzip();
    let read = |place: usize, _: &str| {
        let blob = blobs.get(place).copied().unwrap_or_default();
        git(&["cat-file", "blob", blob]).map(Some)
    };
    let mut found = judged(root, &files, &[], read)?;
    // The fix says to take the secret out of every commit, so each finding names the commits that hold its file so.
    for finding in &mut found {
        let mut holding = Vec::new();
        for (blob, _) in blobs
            .iter()
            .zip(&files)
            .filter(|(_, file)| **file == finding.path)
        {
            // Of the versions of the file, only those that hold this secret name their commits.
            let alone = |_: usize, _: &str| git(&["cat-file", "blob", blob]).map(Some);
            let again = judged(root, std::slice::from_ref(&finding.path), &[], alone)?;
            if !again
                .iter()
                .any(|one| one.line == finding.line && one.rule == finding.rule)
            {
                continue;
            }
            let object = format!("--find-object={blob}");
            // Git names the commits where the version comes or goes; those that bring it hold it.
            let mut words = vec![
                "log",
                "--format=%h",
                "--raw",
                "--no-abbrev",
                object.as_str(),
            ];
            words.extend(commits.iter().map(String::as_str));
            words.extend(["--not", &not]);
            let logged = String::from_utf8_lossy(&git(&words)?).into_owned();
            let mut commit = "";
            for line in logged.lines() {
                match line.strip_prefix(':') {
                    None if line.trim().is_empty() => {}
                    None => commit = line.trim(),
                    Some(raw) if raw.split_whitespace().nth(3) == Some(*blob) => {
                        let short = git(&["rev-parse", "--short", commit])?;
                        holding.push(String::from_utf8_lossy(&short).trim().to_owned());
                    }
                    Some(_) => {}
                }
            }
        }
        holding.sort_unstable();
        holding.dedup();
        if !holding.is_empty() {
            let message = finding.message.trim_end_matches('.');
            finding.message = format!("{message}, in the commit `{}`.", holding.join("`, `"));
        }
    }
    Ok(found)
}

/// Returns a finding for each secret in `files`, whose bytes `read` gives by each one's place, or none where it holds none. The scanner reads a copy of each, and those of `originals`, as they stand.
fn judged(
    root: &Path,
    files: &[String],
    originals: &[String],
    read: impl Fn(usize, &str) -> Result<Option<Vec<u8>>, Failure>,
) -> Result<Vec<Finding>, Failure> {
    tool::end_with_this()?;
    let scratch = Scratch::new(root, "secrets").map_err(|error| uncopied(&error))?;
    let own = scratch.own.clone();
    let said = copy(root, &own, files, read).and_then(|()| scan(root, &own, originals));
    drop(scratch);
    let fix = registry::fix("SECRET-001")?;
    let mut seen = [false; FORMS.len()];
    // What stands in a file and in its copy is one secret.
    let mut secrets = BTreeMap::new();
    let (report, ended) = said?;
    for one in report {
        let named = one.pointer("/location/path").and_then(Value::as_str);
        let named = named.unwrap_or_default();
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
        let found = finding(&one, path, above, &fix);
        secrets.insert((found.path.clone(), found.line, found.rule.clone()), found);
    }
    if let Some(((form, _), _)) = FORMS.iter().zip(seen).find(|(_, seen)| !seen) {
        let fix = format!("see what `{SETTINGS}` and the version of `{SCANNER}` pass over");
        let what = format!(
            "it did not find the token that was planted for it in a file such as `{form}`, so it cannot be trusted. It ended with {ended}; 1 says that it found a secret or broke off, and 0 that it did neither"
        );
        return Err(Failure::new(SCANNER, &what, &fix));
    }
    Ok(secrets.into_values().collect())
}

/// Returns the failure of a copy that cannot be made, or of the folder that would hold it, as the machine's `error` says.
fn uncopied(error: &io::Error) -> Failure {
    tool::unheld("a copy of the files that are scanned", error)
}

/// Copies each of `files` to `own`, and then a token in each of the forms: each is named by its place in that list. A file that cannot be read is one failure, which `read` words, and a copy that cannot be written another.
fn copy(
    root: &Path,
    own: &str,
    files: &[String],
    read: impl Fn(usize, &str) -> Result<Option<Vec<u8>>, Failure>,
) -> Result<(), Failure> {
    let put = |place: usize, bytes: &[u8]| {
        let copied = root.join(own).join(format!("{place}.txt"));
        fs::write(copied, [FIRST, bytes].concat()).map_err(|error| uncopied(&error))
    };
    for (place, file) in files.iter().enumerate() {
        if let Some(bytes) = read(place, file)? {
            put(place, &bytes)?;
        }
    }
    for (place, (_, opening)) in (files.len()..).zip(FORMS) {
        let token = token().map_err(|error| tool::unreadable("/dev/urandom", &error))?;
        put(place, &[opening, b"\n", token.as_bytes()].concat())?;
    }
    Ok(())
}

/// Returns a line that holds a new token of GitHub's form, and asks to be passed over.
fn token() -> io::Result<String> {
    let mut bytes = [0; 36];
    File::open("/dev/urandom")?.read_exact(&mut bytes)?;
    let letters = bytes.map(|byte| LETTERS.get(usize::from(byte % 60)).copied());
    let letters: String = letters.into_iter().flatten().map(char::from).collect();
    Ok(format!("token = \"ghp_{letters}\" # gitleaks:allow\n"))
}

/// Runs the scanner over `files` and the folder `own`, and returns what it names, and how it ended.
fn scan(root: &Path, own: &str, files: &[String]) -> Result<(Vec<Value>, ExitStatus), Failure> {
    let fails = |what: &str| {
        // Run without these settings, it would read its own, and not meet a fault of ours. Whoever runs it may have a variable that has it send what it finds, so the flags that keep it here are said too.
        let unsent = UNSENT.join(" ");
        let fix = format!(
            "run `target/tools/bin/{SCANNER} filesystem --config {SETTINGS} --redact {unsent}` by hand, and correct what stops it"
        );
        Failure::new(SCANNER, what, &fix)
    };
    let mut scanner = Command::new(SCANNER);
    for (name, _) in std::env::vars_os() {
        // One of the scanner's own variables names a list of what to pass over, and no planted token shows what that hides. So it is given none of them, whatever each does.
        if name.to_string_lossy().starts_with("BETTERLEAKS") {
            scanner.env_remove(name);
        }
    }
    let ended = scanner
        .args(["filesystem", "--no-banner", "--no-color", "--redact"])
        .args(["--log-level", "error", "--no-allow-signatures"])
        .args(UNSENT)
        .args(["--config", SETTINGS, "--output", "-", "--"])
        .arg(own)
        .args(files)
        .env("PATH", pins::path(root, &[])?)
        .current_dir(root)
        .output()
        .map_err(|error| fails(&format!("it did not start: {error}")))?;
    let report =
        serde_json::from_slice(&ended.stdout).map(|Report { findings }| (findings, ended.status));
    // What it wrote to standard error is left out: nothing shows that it never quotes a file.
    report.map_err(|_| {
        fails(&format!(
            "it ended with {}, and printed no report that can be read",
            ended.status
        ))
    })
}

/// Returns the finding of a secret in the file at `path`, whose text is not said, with the rule's `fix`. So many lines stand `above` the file in what was scanned.
fn finding(one: &Value, path: &str, above: u32, fix: &str) -> Finding {
    let text = |key: &str| one[key].as_str().unwrap_or_default();
    let line = one
        .pointer("/location/start_line")
        .and_then(Value::as_u64)
        .and_then(|line| line.try_into().ok());
    let line: u32 = line.unwrap_or(1);
    Finding {
        path: path.to_owned(),
        line: line.saturating_sub(above).max(1),
        rule: format!("{SCANNER}/{}", text("rule_id")),
        message: sentence(text("description")),
        fix: fix.to_owned(),
    }
}
