// SPDX-License-Identifier: Apache-2.0
//! A listing, read from a list of the test's own: whole levels, the lowest first, while they fit in twelve; a group (of commands) read from its commands' words; and a line that names neither.

use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;

use serde_json::{Value, json};
use wire::{Effect, Envelope, Level};

use crate::answers::{Answer, answered};
use crate::commands::Command;
use crate::testing::{program, words};
use crate::words::Form;

/// Returns a command that no list of the program holds, of the words `words` and the level `level`, which takes nothing after them and answers nothing.
const fn at(words: &'static str, level: Level) -> Command {
    Command {
        words,
        says: "Answer nothing.",
        effect: Effect::Reads,
        reversible: true,
        external: false,
        level,
        examples: &[],
        given: "and nothing after it",
        form: Form::NOTHING,
        run: |_, _, _, _| Answer::of(&Envelope::answered("firstorder planted", (), Vec::new())),
    }
}

/// Returns the line that `list` answers `line` with, read as JSON, and the status to exit with.
fn answer(list: &[Command], line: &str) -> (Value, u8) {
    let answer = answered(
        list,
        &program(),
        &words(line),
        &mut std::io::empty(),
        &mut |_| true,
    )
    .unwrap();
    (serde_json::from_str(&answer.line).unwrap(), answer.exit)
}

/// Returns the words of each entry of the listing `said`, in its order.
fn listed(said: &Value) -> Vec<&str> {
    said["result"]["listed"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["words"].as_str().unwrap())
        .collect()
}

/// Five commands of each of the levels 1, 0 and 2, in that order, and one of level 3.
const LEVELS: &[Command] = &[
    at("one-a", Level::One),
    at("one-b", Level::One),
    at("one-c", Level::One),
    at("one-d", Level::One),
    at("one-e", Level::One),
    at("zero-a", Level::Zero),
    at("zero-b", Level::Zero),
    at("zero-c", Level::Zero),
    at("zero-d", Level::Zero),
    at("zero-e", Level::Zero),
    at("two-a", Level::Two),
    at("two-b", Level::Two),
    at("two-c", Level::Two),
    at("two-d", Level::Two),
    at("two-e", Level::Two),
    at("three", Level::Three),
];

/// The program's listing shows whole levels, the lowest first, while they fit in twelve, and says how many `--detail full` adds, which lists every one.
///
/// Scenario: a list of the test's own holds five commands of level 1, then five of level 0, then five of level 2, then one of level 3; it is run with no word, and then with `--detail full`.
///
/// Expected behavior:
/// - with no word, it lists the five of level 0 and then the five of level 1, in the list's order within each, and leaves out the level 2 whole, since its five would pass twelve, and the level 3 after it: `more` is 6, and it offers `--detail full`;
/// - with `--detail full`, it lists all sixteen, level by level, `more` is 0, and it offers nothing.
#[test]
fn whole_levels_are_listed_lowest_first_while_they_fit_in_twelve() {
    let (short, exit) = answer(LEVELS, "");
    let (full, full_exit) = answer(LEVELS, "--detail full");

    assert_eq!(exit, 0);
    assert_eq!(
        listed(&short),
        [
            "zero-a", "zero-b", "zero-c", "zero-d", "zero-e", "one-a", "one-b", "one-c", "one-d",
            "one-e",
        ]
    );
    assert_eq!(short["result"]["more"], 6);
    assert_eq!(
        short["next_actions"],
        json!([{
            "command": "firstorder --detail full",
            "description": "List every one, with those that this listing leaves out.",
        }])
    );
    assert_eq!(full_exit, 0);
    assert_eq!(full["command"], "firstorder");
    assert_eq!(listed(&full).len(), 16);
    assert_eq!(
        listed(&full).get(10..),
        Some(&["two-a", "two-b", "two-c", "two-d", "two-e", "three"][..])
    );
    assert_eq!(full["result"]["more"], 0);
    assert_eq!(full["next_actions"], json!([]));
}

/// Returns a list of the test's own: `zero` commands of level 0, `one` of level 1 and `two` of level 2, in that order.
fn counted(zero: usize, one: usize, two: usize) -> Vec<Command> {
    let of = |count, level, words| (0..count).map(move |_| at(words, level));
    of(zero, Level::Zero, "zero")
        .chain(of(one, Level::One, "one"))
        .chain(of(two, Level::Two, "two"))
        .collect()
}

/// A level that brings the listing to twelve entries exactly is listed, and one that would bring it to thirteen is not.
///
/// Scenario: two lists of the test's own, each run with no word: six commands of level 0, six of level 1 and one of level 2; then seven of level 0 and six of level 1.
///
/// Expected behavior:
/// - the first lists the six of level 0 and the six of level 1, twelve entries, and leaves out the one of level 2: `more` is 1;
/// - the second lists the seven of level 0 alone, since its six of level 1 would bring it to thirteen: `more` is 6.
#[test]
fn a_level_is_listed_where_it_brings_the_listing_to_twelve_and_not_to_thirteen() {
    let (twelve, _) = answer(&counted(6, 6, 1), "");
    let (thirteen, _) = answer(&counted(7, 6, 0), "");

    let expected: Vec<&str> = ["zero"; 6].into_iter().chain(["one"; 6]).collect();
    assert_eq!(listed(&twelve), expected);
    assert_eq!(twelve["result"]["more"], 1);
    assert_eq!(listed(&thirteen), ["zero"; 7]);
    assert_eq!(thirteen["result"]["more"], 6);
}

/// The lowest level is listed whole, however many it holds, so that nothing that a newcomer meets first is left out; the census refuses a listing past twelve.
///
/// Scenario: a list of the test's own holds thirteen commands of level 0 and one of level 1; it is run with no word.
///
/// Expected behavior:
/// - it lists the thirteen, and leaves out the one of level 1: `more` is 1.
#[test]
fn the_lowest_level_is_listed_whole() {
    let list: Vec<Command> = (0..13)
        .map(|_| at("zero", Level::Zero))
        .chain([at("one", Level::One)])
        .collect();

    let (said, _) = answer(&list, "");

    assert_eq!(listed(&said), ["zero"; 13]);
    assert_eq!(said["result"]["more"], 1);
}

/// A group (of commands) is the commands whose words open with one word and go on with another that is no flag; a command whose words go on with a flag stands beside the groups; and a group alone lists its commands as the program lists its groups.
///
/// Scenario: a list of the test's own holds `planted --flag` of level 3, `card create` and `card show` of level 0, and `card deep one` of level 2; it is run with no word, with `card`, with `planted`, and with `card --detail more`.
///
/// Expected behavior:
/// - with no word, it lists the group `card`, of level 0 and three commands, and then `planted --flag`, with its sentence, and offers to list `card`;
/// - `card` lists `card create` and `card show`, and then the group `card deep`, of level 2 and one command;
/// - `planted` names no command and no group, and is refused `usage`, exit 2;
/// - `card --detail more` is refused `usage`, exit 2, for `card`, with `full` as the one value under `valid`, and offers `describe` alone, as a line that a form does not take does.
#[test]
fn a_group_is_read_from_its_commands_words_and_lists_them() {
    let list = [
        at("planted --flag", Level::Three),
        at("card create", Level::Zero),
        at("card show", Level::Zero),
        at("card deep one", Level::Two),
    ];

    let (program, _) = answer(&list, "");
    let (card, _) = answer(&list, "card");
    let planted = answer(&list, "planted");
    let (unread, unread_exit) = answer(&list, "card --detail more");

    assert_eq!(
        program["result"],
        json!({
            "listed": [
                {"words": "card", "level": 0, "commands": 3},
                {"words": "planted --flag", "level": 3, "says": "Answer nothing."},
            ],
            "more": 0,
        })
    );
    assert_eq!(program["next_actions"][0]["command"], "firstorder card");
    assert_eq!(card["command"], "firstorder card");
    assert_eq!(
        card["result"]["listed"],
        json!([
            {"words": "card create", "level": 0, "says": "Answer nothing."},
            {"words": "card show", "level": 0, "says": "Answer nothing."},
            {"words": "card deep", "level": 2, "commands": 1},
        ])
    );
    assert_eq!(
        (planted.1, &planted.0["error"]["code"]),
        (2, &json!("usage"))
    );
    assert_eq!(unread_exit, 2);
    assert_eq!(unread["command"], "firstorder card");
    assert_eq!(
        unread["error"]["details"],
        json!({"argument": "--detail", "valid": ["full"]})
    );
    let offered: Vec<&Value> = unread["next_actions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|next| &next["command"])
        .collect();
    assert_eq!(offered, [&json!("firstorder describe")]);
}

/// A group's line that gives a word that is no UTF-8 text after the group's words is refused as a command's line is: the group is named, and the word is said to be no text.
///
/// Scenario: a list of the test's own holds `card create` and `card show`, of level 0; it is run with `card --detail` and then a word of the bytes `ff fe`, which are no UTF-8 text.
///
/// Expected behavior:
/// - it is refused `usage`, exit 2, for `firstorder card`;
/// - its message says that the line gives `card` a word that is no UTF-8 text, and its fix says what `card` takes;
/// - it offers `describe` alone, as a line that a form does not take does.
#[test]
fn a_groups_word_that_is_no_text_is_refused_as_such() {
    let list = [at("card create", Level::Zero), at("card show", Level::Zero)];
    let line = [
        OsString::from("card"),
        OsString::from("--detail"),
        OsString::from_vec(vec![0xff, 0xfe]),
    ];

    let answer = answered(&list, &program(), &line, &mut std::io::empty(), &mut |_| {
        true
    })
    .unwrap();
    let said: Value = serde_json::from_str(&answer.line).unwrap();

    assert_eq!(answer.exit, 2);
    assert_eq!(said["command"], "firstorder card");
    assert_eq!(said["error"]["code"], "usage");
    assert_eq!(
        said["error"]["message"],
        "This line gives `card` a word that is no UTF-8 text."
    );
    assert_eq!(said["fix"], "Give `card` and at most `--detail full`.");
    let offered: Vec<&Value> = said["next_actions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|next| &next["command"])
        .collect();
    assert_eq!(offered, [&json!("firstorder describe")]);
}
