// SPDX-License-Identifier: Apache-2.0
//! A card's move, as an entry writes it: its one ground, and the name of each code of the platform's.

use firstorder_wire::Sample;
use firstorder_wire::board::{CardMoved, Why};
use serde_json::{Value, json};

use crate::contracts::{EVENTS, schema};

/// A move is written with the platform's code, with a citation, or with neither, and one with both is refused when it is read.
///
/// Scenario: the three sample moves are written, one on each ground; then a move with both the platform's code and a citation is read.
///
/// Expected behavior:
/// - the platform's move is written with `why` alone, the cited one with `cites` alone, and the mover's own with neither;
/// - the move with both is not read.
#[test]
fn a_move_is_written_with_its_one_ground() {
    let written: Vec<String> = CardMoved::samples()
        .iter()
        .map(|moved| serde_json::to_string(moved).unwrap())
        .collect();
    let both = json!({
        "from": "working",
        "to": "needs_person",
        "why": "handed_on",
        "cites": "00000000-0000-0000-0000-000000000015",
    });

    assert_eq!(
        written,
        [
            r#"{"from":"waiting_for_yes","to":"waiting_to_start","why":"accepted"}"#,
            r#"{"from":"waiting_for_yes","to":"dropped","cites":"00000000-0000-0000-0000-000000000015"}"#,
            r#"{"from":"working","to":"needs_person"}"#,
        ]
    );
    assert!(serde_json::from_value::<CardMoved>(both).is_err());
}

/// Each code of the platform's moves is named as an entry writes it.
///
/// Scenario: each code that the contract of events knows is read, asked its name, and written.
///
/// Expected behavior:
/// - each code's name is the text that it was read from, and that it is written as;
/// - the contract knows sixteen codes.
#[test]
fn each_code_of_the_platforms_moves_is_named_as_an_entry_writes_it() {
    let contract = schema(EVENTS);
    let known: Vec<&str> = contract["$defs"]["Why"]["examples"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_str)
        .collect();

    for written in &known {
        let why: Why = serde_json::from_value(json!(written)).unwrap();

        assert_eq!(why.name(), *written);
        assert_eq!(serde_json::to_value(why).unwrap(), json!(written));
    }
    assert_eq!(known.len(), 16);
}
