// SPDX-License-Identifier: Apache-2.0
//! The trailers of a commit's message, as git reads them, and those that a merge carries.

use std::io::Write as _;
use std::process::{Command, Stdio};

use super::{carried, trailers};

/// Messages whose last paragraph is, or is not, trailers to git. The twelfth to the eighteenth are as `git commit` keeps them, past its own cleanup.
const MESSAGES: [&str; 19] = [
    "a\n\nTest-Change: a reason\nCo-authored-by: A <a@b>",
    "a title\n\nA body's line.\nCo-Authored-By: A <a@b>",
    "a title\n\nA body's line.\nSigned-off-by: A <a@b>\nTest-Change: x\nKnown-Finding: y",
    "a title\n\nTest-Change: one\n  that goes on\nShape-Change: contracts/a.json none holds it",
    "Test-Change: in the title alone",
    "a title\n\nTest-Change: x\n\nA last paragraph of words.",
    "Merge a branch\n\n# Conflicts:\n#\tcrates/a.rs",
    "a title\n\nA body that says Test-Change: x in its words.\n\nCo-Authored-By: A <a@b>",
    "a title\n\nTest-Change: x\n# a comment\nCo-Authored-By: B <b@c>\n\n",
    "a title\n\nKey x: a value\nTest-Change: x",
    "a title\n\n  goes on from nothing\nTest-Change: x",
    "a title\n\nTest-Change:\n  a reason\nCo-Authored-By: A <a@b>\n",
    "a title\n\nSigned-off-by: A <a@b>\nTest-Change: x\n# c\n  more\n",
    "a title\n\nTest-Change: x\n",
    "a title\n\nTest-Change: one\n  two\n",
    "a title\n\nTest-Change: x\n\nConflicts:\n\tcrates/a.rs\n",
    "a title\n\nTest-Change: x\n# ------------------------ >8 ------------------------\ndiff --git a/x b/x\n",
    "a title\n\nTest-Change: x\n\u{a0}\nCo-Authored-By: A <a@b>\n",
    "t\n\nOne line.\nTwo line.\nThree line.\nFour line.\nSigned-off-by: A <a@b>",
];

/// Returns the trailers of `message` as git itself prints them, one `<key>: <value>` a line, with no setting of the machine's or of the user's.
fn gits(message: &str) -> Vec<String> {
    let mut git = Command::new("git")
        .args(["interpret-trailers", "--parse", "--no-divider"])
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    git.stdin
        .take()
        .unwrap()
        .write_all(message.as_bytes())
        .unwrap();
    let said = git.wait_with_output().unwrap();
    assert!(said.status.success(), "{message}");
    let said = String::from_utf8(said.stdout).unwrap();
    said.lines().map(str::to_owned).collect()
}

/// A message's trailers are those that git reads in it, in its order, each folded onto one line.
///
/// Scenario: each of nineteen messages is read here and by git's own `interpret-trailers`: trailers alone, a body's line beside them, one of git's own lines among a quarter of them, a line that goes on, a title alone, words after the trailers, git's comments alone, a trailer's words in the body, a comment and blank lines among them, a key of two words, and a line that goes on from no trailer; then, as `git commit` keeps them, a value that starts on the line below its key, a comment between a trailer and a line that would go on from it, a blank line of spaces and a folded line that ended in a carriage return (both as the cleanup leaves them), an old list of conflicts at the end, a line that cuts the message above a change, and a line of one no-break space, which git does not take for blank; last, one of git's own lines below four lines of words, fewer than the quarter of trailers that git asks for.
///
/// Expected behavior:
/// - for each, the two read the same keys and values, in the same order.
#[test]
fn a_messages_trailers_are_those_that_git_reads() {
    for message in MESSAGES {
        let ours: Vec<String> = trailers(message)
            .into_iter()
            .map(|(key, value)| format!("{key}: {value}"))
            .collect();

        assert_eq!(ours, gits(message), "{message:?}");
    }
}

/// A merge carries a trailer that a commit ends with, once and in our casing, and none that its body's words name.
///
/// Scenario: one commit names `Test-Change:` in a line of its body, above its last paragraph, and ends with `Co-authored-by:`; another ends with `Test-Change:` and `Co-Authored-By:`, the second as the first commit wrote it.
///
/// Expected behavior:
/// - what is carried is one `Co-Authored-By:`, which the first commit says first, and then the second commit's `Test-Change:`.
#[test]
fn a_merge_carries_the_trailers_alone() {
    let messages = [
        "a title\n\nTest-Change: a line of the body\nthat goes on in words.\n\nCo-authored-by: A <a@b>",
        "b title\n\nTest-Change: a reason\nCo-Authored-By: A <a@b>",
    ];

    assert_eq!(
        carried(messages.into_iter()),
        "Co-Authored-By: A <a@b>\nTest-Change: a reason"
    );
}
