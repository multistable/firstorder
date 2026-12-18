// SPDX-License-Identifier: Apache-2.0
//! The guard: the shell commands that a session does not run, and what to do instead.
//!
//! It reads the line and not what a script that it starts does.

use std::path::{Path, PathBuf};

use crate::hook::words::{self, SHELLS, name};

/// What may stand before the program of a command, which it starts as it is.
const BEFORE: [&str; 21] = [
    "!",
    "{",
    "caffeinate",
    "command",
    "do",
    "elif",
    "else",
    "env",
    "exec",
    "if",
    "nice",
    "nohup",
    "stdbuf",
    "sudo",
    "then",
    "time",
    "timeout",
    "until",
    "while",
    "xargs",
    "builtin",
];

/// The options of git that take the next word, before its command.
const GIT: [&str; 4] = ["--git-dir", "--work-tree", "--namespace", "--attr-source"];

/// The options of the commands that git's hooks judge, and of `gh`, that take the next word.
const VALUES: [&str; 16] = [
    "--author",
    "--body",
    "--body-file",
    "--cleanup",
    "--date",
    "--exec",
    "--file",
    "--fixup",
    "--message",
    "--push-option",
    "--receive-pack",
    "--repo",
    "--reuse-message",
    "--strategy",
    "--template",
    "--trailer",
];

/// The options that force a push.
const FORCES: [&str; 4] = [
    "--force",
    "--force-with-lease",
    "--force-if-includes",
    "--mirror",
];

/// Why a push to `main` is refused.
const TO_MAIN: &str = "This pushes to `main`, which takes a change by pull request alone. Push a branch, and open a pull request.";

/// Why a forced push is refused.
const FORCED: &str = "This push takes away commits that others may have read. Merge what is there, as `git pull --no-rebase` does, and push with no force.";

/// Why a merge is refused.
const MERGES: &str = "A pull request is merged by `cargo xtask land <number>` alone, which judges it from `main` as GitHub has it; a session merges none by `gh` or GitHub's API. Hand it over, with what you ran and what is left open: it lands once someone who did not write it has read it.";

/// Why an approving review is refused.
const APPROVES: &str = "An agent approves no review (`GOVERNANCE.md`). Say what you found in the conversation of the pull request, by `gh pr comment`, where `land` reads a record.";

/// Why a skipped hook is refused.
const SKIPS: &str = "This skips git's hooks, which judge what is pushed. Run it without that, and mend what they find.";

/// Why git's hooks stay where they are.
const MOVES: &str = "This points git away from the repository's hooks, or sets where they are by hand. `cargo xtask doctor --install` sets them.";

/// Returns why `line` is not run from the folder `at`, or nothing where it may be.
pub(super) fn judge(line: &str, at: &Path) -> Option<String> {
    let mut at = at.to_owned();
    words::commands(line).iter().find_map(|command| {
        let mut words = command.iter().map(String::as_str);
        let program = words.find_map(|word| match assigned(word) {
            Some(value) if moved(value) => Some(Err(MOVES)),
            Some(_) => None,
            None if BEFORE.contains(&name(word)) => None,
            None => Some(Ok(name(word))),
        })?;
        let mut rest: Vec<&str> = words.collect();
        let mut program = match program {
            Ok(program) => program,
            Err(why) => return Some(why.to_owned()),
        };
        // What stood before may take words of its own, such as the seconds of `timeout`.
        let known = |word: &str| {
            let name = name(word);
            ["cd", "gh", "git"].contains(&name) || SHELLS.contains(&name)
        };
        let is_plain = command.first().is_some_and(|first| name(first) == program);
        if !is_plain && !known(program) {
            let place = rest.iter().position(|word| known(word))?;
            program = name(rest.get(place)?);
            rest.drain(..=place);
        }
        match program {
            "cd" => {
                at.push(rest.first()?);
                None
            }
            "git" => git(&rest, &at).map(str::to_owned),
            "gh" => gh(&rest).map(str::to_owned),
            shell if SHELLS.contains(&shell) => {
                let given = |word: &&str| {
                    word.starts_with('-') && !word.starts_with("--") && word.contains('c')
                };
                let place = rest.iter().position(given)?;
                judge(rest.get(place + 1)?, &at)
            }
            _ => None,
        }
    })
}

/// Returns the value that a word gives to a variable, where it is such a word.
fn assigned(word: &str) -> Option<&str> {
    let (name, value) = word.split_once('=')?;
    let letter = |byte: u8| byte == b'_' || byte.is_ascii_alphanumeric();
    (!name.is_empty() && name.bytes().all(letter)).then_some(value)
}

/// Whether a text gives git's key of where the hooks are.
fn moved(text: &str) -> bool {
    text.to_ascii_lowercase().contains("core.hookspath")
}

/// Whether a word is one of `options`, or what git takes for it: its first letters, and its value after `=`.
fn is(word: &str, options: &[&str]) -> bool {
    let written = word.split_once('=').map_or(word, |(written, _)| written);
    written.len() > "--x".len() && options.iter().any(|option| option.starts_with(written))
}

/// Returns why a command of git is refused, from the words after `git`.
fn git(rest: &[&str], at: &Path) -> Option<&'static str> {
    let mut at = PathBuf::from(at);
    let mut words = rest.iter().copied();
    let command = loop {
        match words.next()? {
            "-C" => at.push(words.next()?),
            "-c" | "--config-env" if moved(words.next()?) => return Some(MOVES),
            "-c" | "--config-env" => {}
            option if GIT.contains(&option) => drop(words.next()),
            option if option.starts_with('-') => {
                if moved(option) {
                    return Some(MOVES);
                }
            }
            command => break command,
        }
    };
    let rest: Vec<&str> = words.collect();
    if command == "config" {
        let place = rest.iter().position(|word| moved(word))?;
        let given = rest.get(place + 1..).unwrap_or_default();
        let reads = |word: &&str| ["get", "--get", "--get-all"].contains(word);
        let unsets = rest
            .iter()
            .any(|word| word.trim_start_matches('-').starts_with("unset"));
        let sets = given.iter().any(|word| !word.starts_with('-'));
        return (unsets || sets && !rest.iter().any(reads)).then_some(MOVES);
    }
    if !["am", "commit", "merge", "pull", "push", "rebase"].contains(&command) {
        return None;
    }
    // The letters whose value follows them, in the word or as the next.
    let takes = match command {
        "am" => "Cp",
        "commit" => "mFCct",
        "push" => "o",
        _ => "smXFC",
    };
    // `commit -uno` and `-Skey` hold their value in the word alone.
    let holds = if command == "commit" { "uS" } else { "S" };
    let Options { long, short, named } = options(&rest, takes, holds);
    if long
        .iter()
        .any(|word| word.len() > "--no-".len() && is(word, &["--no-verify"]))
        || ["am", "commit"].contains(&command) && short.contains('n')
    {
        return Some(SKIPS);
    }
    if command != "push" {
        return None;
    }
    let to = named.get(1..).unwrap_or_default();
    if long.iter().any(|word| is(word, &FORCES))
        || short.contains('f')
        || to.iter().any(|to| to.starts_with('+'))
    {
        return Some(FORCED);
    }
    let branch = || {
        let said = crate::tool::git(&at, &["symbolic-ref", "--short", "HEAD"]).ok()?;
        Some(String::from_utf8_lossy(&said).trim() == "main")
    };
    let main = |to: &&str| {
        let to = to.rsplit(':').next().unwrap_or(to);
        let to = to.strip_prefix("refs/").unwrap_or(to);
        match to.strip_prefix("heads/").unwrap_or(to) {
            "HEAD" | "@" => branch() == Some(true),
            to => to == "main" || to.contains('*'),
        }
    };
    let every = long
        .iter()
        .any(|word| ["--all", "--branches"].contains(word));
    let bare = to.is_empty() && !long.contains(&"--tags") && branch() == Some(true);
    (every || bare || to.iter().any(main)).then_some(TO_MAIN)
}

/// The words of a command, told apart.
struct Options<'a> {
    /// The long options.
    long: Vec<&'a str>,
    /// The letters of the short ones, to the first that takes a value.
    short: String,
    /// What is no option, and no option's value.
    named: Vec<&'a str>,
}

/// Returns the words of a command of git or `gh`, told apart.
fn options<'a>(rest: &[&'a str], takes: &str, holds: &str) -> Options<'a> {
    let (mut long, mut short, mut named) = (Vec::new(), String::new(), Vec::new());
    let mut words = rest.iter().copied();
    while let Some(word) = words.next() {
        if word == "--" {
            named.extend(words.by_ref());
        } else if word.starts_with("--") {
            long.push(word);
            if !word.contains('=') && VALUES.contains(&word) {
                words.next();
            }
        } else if let Some(letters) = word.strip_prefix('-').filter(|letters| !letters.is_empty()) {
            // After one of these the rest of the word is its value, or the next word is.
            let value = letters.find(|letter| takes.contains(letter) || holds.contains(letter));
            short += letters
                .get(..value.unwrap_or(letters.len()))
                .unwrap_or_default();
            let follows = value
                .and_then(|value| letters.get(value..))
                .is_some_and(|rest| rest.len() == 1 && takes.contains(rest));
            if follows {
                words.next();
            }
        } else {
            named.push(word);
        }
    }
    Options { long, short, named }
}

/// Returns why a command of GitHub's `gh` is refused, from the words after `gh`.
fn gh(rest: &[&str]) -> Option<&'static str> {
    let Options { long, short, named } = options(rest, "bRtqXfFHp", "");
    let holds = |text: &str| rest.iter().any(|word| word.contains(text));
    match named.as_slice() {
        ["pr", "merge", ..] => Some(MERGES),
        ["pr", "review", ..] => {
            (long.contains(&"--approve") || short.contains('a')).then_some(APPROVES)
        }
        ["api", ..] => {
            let merges = [
                "mergePullRequest",
                "enablePullRequestAutoMerge",
                "enqueuePullRequest",
            ];
            let is_merge = |word: &&str| word.contains("/pulls/") && word.ends_with("/merge");
            if rest.iter().any(is_merge) || merges.iter().any(|name| holds(name)) {
                Some(MERGES)
            } else if holds("APPROVE") && writes(rest) {
                Some(APPROVES)
            } else {
                None
            }
        }
        _ => None,
    }
}

/// Whether a call of `gh api` sends what it holds, and so writes: it names a method that writes, or a field.
fn writes(rest: &[&str]) -> bool {
    let method = rest.windows(2).any(
        |pair| matches!(pair, ["-X" | "--method", method] if !method.eq_ignore_ascii_case("GET")),
    );
    let fields = ["-f", "-F", "--field", "--raw-field", "--input"];
    method
        || rest
            .iter()
            .any(|word| fields.iter().any(|field| word.starts_with(field)))
}
