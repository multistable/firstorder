// SPDX-License-Identifier: Apache-2.0
//! What `land` reads in the words of a pull request: the commit that a record of a review names, the sections of its description, and the trailers of its commits.

use super::OURS;
use super::github::Said;
use crate::checks::{grown, weakened};
use crate::known;

/// The trailers of the commits that the merge's message carries, in our casing: the three that our checks read, as they name them, and the three that say who wrote a commit.
const CARRIED: &[&str] = &[
    weakened::TRAILER,
    known::TRAILER,
    grown::TRAILER,
    "Co-Authored-By",
    "Signed-off-by",
    "Assisted-by",
];

/// The openings of the lines that git writes itself, by which it reads a last paragraph as trailers where a quarter of its lines are.
const GITS_OWN: [&str; 2] = ["Signed-off-by: ", "(cherry picked from commit "];

/// The line of git's comments below which `git commit --verbose` writes the change, and from which git reads nothing.
const CUT: &str = "# ------------------------ >8 ------------------------\n";

/// The characters that git takes for blank space: its own, and never Unicode's wider set.
const BLANK: [char; 4] = [' ', '\t', '\n', '\r'];

/// How many characters a commit's full id holds.
const FULL: usize = 40;

/// Returns the commit that `said` names, where it is a record of a review: by an owner or a member, never edited, its first line `Accepted at` and a commit's full id, 40 lowercase hex characters, alone or in a code span. Whether it counts for the head is `land`'s to judge.
pub(super) fn recorded(said: &Said) -> Option<&str> {
    let ours = OURS.contains(&said.author_association.as_str());
    let unedited = said.created_at == said.updated_at;
    let first = said
        .body
        .as_deref()
        .unwrap_or_default()
        .lines()
        .next()
        .unwrap_or_default();
    let named = first
        .strip_prefix("Accepted at ")
        .and_then(|rest| rest.split_whitespace().next())
        .map(|id| id.trim_matches('`'))?;
    (ours && unedited && full(named)).then_some(named)
}

/// Whether `id` is a commit's full id, 40 lowercase hex characters: only an id is given to git, never a name that git would resolve, such as a short id or `<id>~0`.
pub(crate) fn full(id: &str) -> bool {
    id.len() == FULL
        && id
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

/// Returns each section of `template`, by its heading, that `body` leaves empty or does not hold.
pub(super) fn unfilled(template: &str, body: &str) -> Vec<String> {
    let headings = template.lines().filter(|line| line.starts_with("## "));
    let filled = |heading: &str| {
        let Some(at) = body.lines().position(|line| line.trim() == heading) else {
            return false;
        };
        let below = body
            .lines()
            .skip(at + 1)
            .take_while(|line| !line.starts_with("## "));
        below
            .map(str::trim)
            .any(|line| !line.is_empty() && !line.starts_with("<!--"))
    };
    headings
        .filter(|heading| !filled(heading))
        .map(|heading| heading.trim_start_matches("## ").to_owned())
        .collect()
}

/// Returns the trailers that `messages`, the commits' messages, say, each once, in their order: those that git reads as a message's trailers ([`trailers`]), and no line of its body. A key is matched in any casing, as GitHub writes `Co-authored-by`, and written in ours.
pub(super) fn carried<'a>(messages: impl Iterator<Item = &'a str>) -> String {
    let mut said: Vec<String> = Vec::new();
    for (key, value) in messages.flat_map(trailers) {
        let Some(ours) = CARRIED.iter().find(|one| one.eq_ignore_ascii_case(&key)) else {
            continue;
        };
        let line = format!("{ours}: {value}");
        if !said.iter().any(|one| one.eq_ignore_ascii_case(&line)) {
            said.push(line);
        }
    }
    said.join("\n")
}

/// Returns the trailers of `message`, each key with its value, as git reads them for `%(trailers:unfold)`, which the change's checks read.
///
/// Git reads the message down to a line that cuts it ([`CUT`]), and passes over what ends it: comments, empty lines, and an old list of conflicts, `Conflicts:` and the paths below it, each after a tab. The trailers are the lines of its last paragraph, past its title, where git takes that paragraph for trailers: where each of its lines is one, or goes on from one, or where a quarter of them are and one is a line that git writes itself ([`GITS_OWN`]). A line that opens with `#` is git's comment: it stands for nothing, and ends the trailer above it. A line is blank where it holds nothing but git's blank space ([`BLANK`]). A trailer is a key of letters, digits and `-`, then `:`, maybe after spaces; a line that opens with blank space goes on from a trailer above it, and its value is folded onto one line as git folds it. Git also reads the trailers that its settings name, which none of ours does.
pub(super) fn trailers(message: &str) -> Vec<(String, String)> {
    let lines = read(message);
    // The title is the first paragraph, and holds no trailer.
    let title = lines
        .iter()
        .position(|line| !line.starts_with('#') && blank(line))
        .unwrap_or(lines.len());
    let (mut trailing, mut other, mut going_on) = (0, 0, 0);
    let (mut gits, mut seen) = (false, false);
    let mut start = None;
    for (at, line) in lines.iter().enumerate().skip(title).rev() {
        if line.starts_with('#') {
            other += going_on;
            going_on = 0;
            continue;
        }
        if blank(line) {
            if !seen {
                continue;
            }
            other += going_on;
            let taken = (gits && trailing * 3 >= other) || (trailing > 0 && other == 0);
            start = taken.then_some(at + 1);
            break;
        }
        seen = true;
        if GITS_OWN.iter().any(|opening| line.starts_with(opening)) {
            (trailing, going_on, gits) = (trailing + 1, 0, true);
        } else if key(line).is_some() {
            (trailing, going_on) = (trailing + 1, 0);
        } else if line.starts_with(BLANK) {
            going_on += 1;
        } else {
            (other, going_on) = (other + 1 + going_on, 0);
        }
    }
    let Some(start) = start else {
        return Vec::new();
    };
    // Each trailer with the lines that go on from it, and each other line alone.
    let mut said: Vec<String> = Vec::new();
    // Whether the last line read is a trailer's, which a line that opens with blank space goes on from.
    let mut above = false;
    for line in lines.get(start..).unwrap_or_default() {
        match said.last_mut() {
            Some(trailer) if above && line.starts_with(BLANK) => trailer.push_str(line),
            _ => {
                above = key(line).is_some();
                said.push((*line).to_owned());
            }
        }
    }
    said.iter()
        .filter_map(|one| key(one))
        .map(|(key, value)| (key.to_owned(), unfolded(value)))
        .collect()
}

/// Returns the lines of `message` that git reads for its trailers, each with its newline: those above a line that cuts it ([`CUT`]), less the comments, empty lines and old list of conflicts that end it.
fn read(message: &str) -> Vec<&str> {
    let mut lines: Vec<&str> = message.split_inclusive('\n').collect();
    if let Some(cut) = lines.iter().position(|line| *line == CUT) {
        lines.truncate(cut);
    }
    // Where what git passes over at the end begins, and whether it is in a list of conflicts.
    let (mut ending, mut conflicts) = (None, false);
    for (at, line) in lines.iter().enumerate() {
        if line.starts_with('#') || *line == "\n" {
            ending.get_or_insert(at);
        } else if *line == "Conflicts:\n" {
            conflicts = true;
            ending.get_or_insert(at);
        } else if !(conflicts && line.starts_with('\t')) {
            // Any line but a path of the list of conflicts ends what git would pass over.
            (ending, conflicts) = (None, false);
        }
    }
    lines.truncate(ending.unwrap_or(lines.len()));
    lines
}

/// Whether `line` holds nothing but git's blank space.
fn blank(line: &str) -> bool {
    line.chars().all(|one| BLANK.contains(&one))
}

/// Returns `value` as git folds it: its blank space taken off its ends, and each newline, with the blank space after it, made one space.
fn unfolded(value: &str) -> String {
    let mut folded = String::new();
    let mut characters = value.trim_matches(BLANK).chars().peekable();
    while let Some(one) = characters.next() {
        if one == '\n' {
            while characters.next_if(|next| BLANK.contains(next)).is_some() {}
            folded.push(' ');
        } else {
            folded.push(one);
        }
    }
    folded.trim_matches(BLANK).to_owned()
}

/// Returns the key and the value of `line`, where it is a trailer: a key of letters, digits and `-`, then `:`, maybe after spaces.
fn key(line: &str) -> Option<(&str, &str)> {
    let (key, value) = line.split_once(':')?;
    let named = key.trim_end_matches([' ', '\t']);
    let worded = named
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-');
    (!named.is_empty() && worded).then_some((named, value))
}

#[cfg(test)]
mod tests;
