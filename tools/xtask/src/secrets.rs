// SPDX-License-Identifier: Apache-2.0
//! Looks for a secret in the files that git lists, and proves each time that it would find one.
//!
//! The scanner passes over a file that opens as a program, an archive or a database does. So it reads a copy of each file too, in which a line of text stands first, and what it finds there is said of the file.
//!
//! It also reads a token that is made for the run, in a file of each such form, each in an image's name and beside a mark that asks to be passed over. Where the scan does not name every one, it cannot be trusted, and is a failed tool. The idea is from <https://github.com/multistable/munus> at e06e7d3f60f17ab052b3eab815d2788ebc3fb2bb, by The munus Authors.

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{self, Read as _};
use std::path::Path;
use std::process::Command;

use serde_json::Value;

use crate::finding::{Failure, Finding, sentence};
use crate::pins;
use crate::tree::{self, Listed};

/// The scanner.
const SCANNER: &str = "betterleaks";

/// The scanner's settings, from the root.
const SETTINGS: &str = "tools/xtask/betterleaks.toml";

/// The letters of a token.
const LETTERS: &[u8; 62] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";

/// What stands first in each copy.
const FIRST: &[u8] = b"What follows is the file.\n";

/// How each form of file opens that the scanner knows by its first bytes and passes over, and a text.
const FORMS: [(&str, &[u8]); 8] = [
    ("class", b"\xca\xfe\xba\xbe\0\0\0\x41"),
    ("elf", b"\x7fELF\x02\x01\x01\0"),
    ("mach-o", b"\xcf\xfa\xed\xfe\x0c\0\0\x01"),
    ("pdf", b"%PDF-1.7"),
    ("pe", b"MZ\x90\0\x03\0\0\0"),
    ("sqlite", b"SQLite format 3\0"),
    ("text", b""),
    ("wasm", b"\0asm\x01\0\0\0"),
];

/// Returns a finding for each secret in the files of the repository, and for each file that cannot be read for its name.
pub(crate) fn check(root: &Path) -> Result<Vec<Finding>, Failure> {
    let Listed { files, unnamed } = tree::files(root, &[])?;
    // Nothing else reads this run's own folder, and it holds no list of what to pass over.
    let own = format!("target/xtask/secrets-{}", std::process::id());
    let (copies, planted) = (format!("{own}/files/"), format!("{own}/planted/"));
    let copy = || {
        for file in &files {
            // Git holds where a link points, and not what is there.
            if root.join(file).symlink_metadata()?.is_file() {
                put(&root.join(&copies).join(file), &fs::read(root.join(file))?)?;
            }
        }
        for (form, opening) in FORMS {
            let path = root.join(&planted).join(form).with_extension("svg");
            put(&path, &[opening, b"\n", token()?.as_bytes()].concat())?;
        }
        Ok(())
    };
    let uncopied = |error: io::Error| {
        let fix = "make each file one that can be read, and `target/xtask` a folder that can be written to";
        Failure::new(
            "xtask",
            &format!("the files cannot be copied: {error}"),
            fix,
        )
    };
    let said = copy()
        .map_err(uncopied)
        .and_then(|()| scan(root, &own, &files));
    let _ = fs::remove_dir_all(root.join(&own));
    let (seen, secrets): (Vec<Value>, Vec<Value>) = said?.into_iter().partition(|one| {
        one["File"]
            .as_str()
            .is_some_and(|file| file.starts_with(&planted))
    });
    let is_seen = |form: &str| {
        seen.iter()
            .any(|one| one["File"] == format!("{planted}{form}.svg"))
    };
    if let Some((form, _)) = FORMS.iter().find(|(form, _)| !is_seen(form)) {
        let fix = format!("see what `{SETTINGS}` and the version of `{SCANNER}` pass over");
        let what = format!(
            "it did not find the token that was planted for it in a file of the form `{form}`, so it cannot be trusted"
        );
        return Err(Failure::new(SCANNER, &what, &fix));
    }
    // What stands in a file and in its copy is one secret.
    let secrets = secrets.iter().map(|one| {
        let one = finding(one, &copies);
        ((one.path.clone(), one.line, one.rule.clone()), one)
    });
    let secrets: BTreeMap<_, Finding> = secrets.collect();
    Ok(unnamed.into_iter().chain(secrets.into_values()).collect())
}

/// Writes a file whose first line is a text, and whose rest is `bytes`.
fn put(path: &Path, bytes: &[u8]) -> io::Result<()> {
    path.parent().map_or(Ok(()), fs::create_dir_all)?;
    fs::write(path, [FIRST, bytes].concat())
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

/// Returns the finding of a secret, whose text is not said. One in a copy, below `copies`, is of the file, where each line is one less.
fn finding(one: &Value, copies: &str) -> Finding {
    let text = |key: &str| one[key].as_str().unwrap_or_default();
    let line = one["StartLine"]
        .as_u64()
        .and_then(|line| line.try_into().ok());
    let line: u32 = line.unwrap_or(1);
    let (path, line) = match text("File").strip_prefix(copies) {
        Some(path) => (path, line.saturating_sub(1).max(1)),
        None => (text("File"), line),
    };
    Finding {
        path: path.to_owned(),
        line,
        rule: format!("{SCANNER}/{}", text("RuleID")),
        message: sentence(text("Description")),
        fix: "Revoke the secret first, since it may have been read, and then take it out of every commit of the branch.".to_owned(),
    }
}
