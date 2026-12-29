// SPDX-License-Identifier: Apache-2.0
//! Runs a program whose answer is read, as a check is run: for no longer than its limit, in a process group of its own.

use std::ffi::OsStr;
use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};

use super::{ended, inside, log};
use crate::finding::Form;

/// Runs `words`, the program and its arguments, from `root` with the programs of `path` and no input, for `limit` seconds at most, as `run` runs a check: in a process group of its own, which is ended at its limit or where this program is told to end. Its streams go to files named by `name`, which are taken away.
///
/// Returns its standard output where it succeeded, or else why not.
pub(crate) fn asked(
    place: (&Path, &OsStr),
    name: &str,
    words: &[&str],
    limit: u64,
) -> Result<String, Unanswered> {
    asked_with(place, name, (words, &[]), limit)
}

/// Runs `words` as `asked` does, with the variables `given` too: so a secret reaches the program, and none of its arguments holds it.
pub(crate) fn asked_with(
    (root, path): (&Path, &OsStr),
    name: &str,
    (words, given): (&[&str], &[(&str, &str)]),
    limit: u64,
) -> Result<String, Unanswered> {
    let (program, arguments) = words.split_first().unwrap_or((&"", &[]));
    let mut on_path = std::env::split_paths(path).map(|folder| folder.join(program));
    if !on_path.any(|file| file.is_file()) {
        return Err(Unanswered::Absent);
    }
    let mut tool = Command::new(program);
    inside(&mut tool, root);
    tool.args(arguments)
        .current_dir(root)
        .env("PATH", path)
        .envs(given.iter().copied())
        .stdin(Stdio::null());
    let log = log(name);
    let streams = ["out", "err"].map(|stream| root.join(&log).with_extension(stream));
    let status = ended(&mut tool, &streams, Some(limit), (program, &log));
    let [stdout, stderr] = streams.map(|stream| {
        // What a tool prints is read from the run's own files, and none there is nothing printed.
        let bytes = fs::read(&stream).unwrap_or_default();
        let _ = fs::remove_file(stream);
        String::from_utf8_lossy(&bytes).into_owned()
    });
    let said = match status {
        Err(failure) => failure.print(Form::Text),
        Ok(None) => return Err(Unanswered::Stopped(limit)),
        Ok(Some(status)) if status.success() => return Ok(stdout),
        Ok(Some(status)) => {
            let text = Some(stderr.trim())
                .filter(|text| !text.is_empty())
                .unwrap_or_else(|| stdout.trim());
            let mut quoted: String = text.chars().take(QUOTED).collect();
            if quoted.len() < text.len() {
                quoted.push('…');
            }
            format!("it ended with {status}, and printed: {quoted}")
        }
    };
    Err(Unanswered::Said(said))
}

/// The most of what a program that is asked printed that its failure quotes, in characters.
const QUOTED: usize = 4000;

/// Why a program that was asked gave no answer.
pub(crate) enum Unanswered {
    /// No such program is on `PATH`.
    Absent,
    /// It ran for its limit, in seconds, and was stopped with all that it started.
    Stopped(u64),
    /// It failed, or could not be waited for: in words, with what it printed, its standard error whole or its standard output where that is empty, cut at `QUOTED` characters.
    Said(String),
}

impl std::fmt::Display for Unanswered {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Absent => write!(out, "it is not on `PATH`"),
            Self::Stopped(limit) => {
                write!(out, "it ran for its limit of {limit} s, and was stopped")
            }
            Self::Said(why) => write!(out, "{why}"),
        }
    }
}
