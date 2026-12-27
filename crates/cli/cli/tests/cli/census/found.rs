// SPDX-License-Identifier: Apache-2.0
//! The census of how a command is found: a search for a command's words finds it first, and offers none of what it found.

use std::ffi::OsString;

use firstorder_cli::{COMMANDS, run};
use serde_json::{Value, json};
use wire::Listing;

use firstorder_cli::testing::{self, program};

use super::{answered, faults};

/// Returns what is wrong with `said`, what a search answers: more commands than a listing holds, a count of those left out where there was room for one, an entry that is no command, and anything offered to run but the program's listing.
fn misfound(said: &Value) -> Vec<&'static str> {
    let mut faults = Vec::new();
    let result = &said["result"];
    let listed = result["listed"].as_array().map_or(&[][..], Vec::as_slice);
    if listed.len() > Listing::MOST {
        faults.push("the search lists more commands than a listing holds");
    }
    if result["more"] != 0 && listed.len() < Listing::MOST {
        faults.push("the search says that it leaves out what it had room for");
    }
    if listed.iter().any(|entry| {
        COMMANDS
            .iter()
            .all(|command| entry["words"] != command.words)
    }) {
        faults.push("the search lists what is no command");
    }
    if testing::next_lines(said) != ["firstorder"] {
        faults.push("the search offers to run what is not the program's listing");
    }
    faults
}

/// Each command is found first by a search for its own words, and what a search answers offers none of what it found.
///
/// Scenario: `search` is given the words of each command of the list, as one word of the line.
///
/// Expected behavior:
/// - each exits 0, with no fault of an answer and none of a search, says under `args` what it was asked, and lists that command first.
#[test]
fn each_command_is_found_first_by_its_words() {
    for command in COMMANDS {
        let line = ["search", command.words].map(OsString::from);
        let mut printed = Vec::new();

        let exit = run(&program(), &line, std::io::empty(), &mut printed).unwrap();

        let printed = String::from_utf8(printed).unwrap();
        let said: Value = serde_json::from_str(&printed).unwrap();
        assert_eq!(exit, 0, "{}", command.words);
        assert_eq!(faults(exit, &printed), [""; 0], "{}", command.words);
        assert_eq!(misfound(&said), [""; 0], "{}", command.words);
        assert_eq!(said["args"], json!({"intent": command.words}));
        assert_eq!(said["result"]["listed"][0]["words"], command.words);
    }
}

/// The census refuses what a search answers that breaks one of its rules.
///
/// Scenario: the answer of `search card` is planted with one fault at a time: thirteen commands; its first hit alone, with a count of one left out; an entry that is no command; and its first hit offered to run after the program's listing.
///
/// Expected behavior:
/// - the answer has no fault, and each plant is refused for its own fault alone.
#[test]
fn a_planted_search_is_refused() {
    let good: Value = serde_json::from_str(&answered("search card").1).unwrap();
    let first = good["result"]["listed"][0].clone();
    let with = |place: &str, value: Value| {
        let mut planted = good.clone();
        *planted.pointer_mut(place).unwrap() = value;
        planted
    };
    let hit = json!([
        {"command": "firstorder", "description": "List."},
        {"command": "firstorder card show", "description": "Show."},
    ]);
    let planted = [
        (
            with("/result/listed", json!(vec![&first; 13])),
            "the search lists more commands than a listing holds",
        ),
        (
            with("/result", json!({"listed": [first], "more": 1})),
            "the search says that it leaves out what it had room for",
        ),
        (
            with("/result/listed/0/words", json!("depict")),
            "the search lists what is no command",
        ),
        (
            with("/next_actions", hit),
            "the search offers to run what is not the program's listing",
        ),
    ];

    assert_eq!(misfound(&good), [""; 0]);
    for (said, why) in planted {
        assert_eq!(misfound(&said), [why], "{said}");
    }
}
