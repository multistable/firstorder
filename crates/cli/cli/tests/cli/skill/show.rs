// SPDX-License-Identifier: Apache-2.0
//! `skill show`, and the lines that it and `skill install` do not take.

use serde_json::{Value, json};

use firstorder_cli::testing::{answered_json, describe_action, program, words};

/// The page as the repository holds it, its stamp empty.
const PAGE: &str = include_str!("../../../src/skill/using-the-board.md");

/// Runs the words of `line`, parted by a space, and returns the exit status and the one line printed, parsed.
fn answered(line: &str) -> (u8, Value) {
    answered_json(&program(), &words(line), std::io::empty()).unwrap()
}

/// `skill show` gives the skill's page whole, stamped with the version of the program that gives it.
///
/// Scenario: a program of version `1.2.3` is run with `skill show using-the-board`.
///
/// Expected behavior:
/// - it exits 0, names the skill as its argument, and offers nothing to run next;
/// - its result is the skill's name, the version `1.2.3`, and the text of the page as the repository holds it, but that the empty stamp in its opening holds `1.2.3`, a space and 12 digits in hexadecimal.
#[test]
fn the_page_is_given_whole_with_the_programs_stamp() {
    let (before, after) = PAGE.split_once("{firstorder: \"\"}").unwrap();

    let (exit, said) = answered("skill show using-the-board");

    let text = said["result"]["text"].as_str().unwrap();
    let stamped = text.strip_prefix(before).unwrap();
    let stamp = stamped.strip_suffix(after).unwrap();
    let digest = stamp.strip_prefix("{firstorder: \"1.2.3 ").unwrap();
    let digest = digest.strip_suffix("\"}").unwrap();
    assert_eq!(digest.len(), 12, "{stamp}");
    assert!(
        digest
            .chars()
            .all(|digit| "0123456789abcdef".contains(digit)),
        "{stamp}"
    );
    assert_eq!(
        said,
        json!({
            "ok": true,
            "command": "firstorder skill show",
            "args": {"skill": "using-the-board"},
            "result": {"name": "using-the-board", "version": "1.2.3", "text": text},
            "next_actions": [],
        })
    );
    assert_eq!(exit, 0);
}

/// A skill that the program does not carry is refused with the one that it does.
///
/// Scenario: `skill show` is given `using-the-bord`, a letter short.
///
/// Expected behavior:
/// - it is refused `usage`, exits 2, and gives `using-the-board` as the one valid value;
/// - it offers `describe` to run next.
#[test]
fn a_skill_that_the_program_does_not_carry_is_refused_with_the_one_that_it_does() {
    let (exit, said) = answered("skill show using-the-bord");

    assert_eq!(said["error"]["code"], "usage", "{said}");
    assert_eq!(
        said["error"]["details"]["valid"],
        json!(["using-the-board"])
    );
    assert_eq!(said["next_actions"], json!([describe_action()]));
    assert_eq!(exit, 2);
}

/// A line that gives `skill show` no skill, or `skill install` a word, is refused as a wrong command line, before anything is written.
///
/// Scenario: `skill show` is run with nothing after it, and `skill install` with the skill's name.
///
/// Expected behavior:
/// - each is refused `usage` and exits 2;
/// - the fix of `skill show` says that it takes one skill, and `skill install`, which takes nothing after its words, is the first of the closest commands of the line that gives it a word.
#[test]
fn a_line_that_gives_a_word_too_few_or_too_many_is_refused() {
    let (few_exit, few) = answered("skill show");
    let (many_exit, many) = answered("skill install using-the-board");

    assert_eq!((few_exit, &few["error"]["code"]), (2, &json!("usage")));
    assert_eq!(few["fix"], "Give `skill show` and one skill.");
    assert_eq!((many_exit, &many["error"]["code"]), (2, &json!("usage")));
    assert_eq!(many["error"]["details"]["closest"][0], "skill install");
}
