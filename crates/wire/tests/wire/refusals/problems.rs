// SPDX-License-Identifier: Apache-2.0
//! The one refusal that says every problem at once: its message, by where its first problem is, and its `details`, for a problem in a file and for one in none.

use std::num::NonZeroU32;

use firstorder_wire::policy::{Checked, refusal};
use firstorder_wire::{Code, Envelope, Location, Problem, Problems};
use serde_json::json;

use crate::contracts::{POLICY_CHECK, admits, schema};

/// Returns the problem that `message` says, at `location`, in no file.
fn in_none(location: Location, message: &str) -> Problem {
    Problem {
        file: None,
        location,
        message: message.to_owned(),
    }
}

/// Returns the place of line `line`, column `column`.
fn text(line: u32, column: u32) -> Location {
    Location::Text {
        line: NonZeroU32::new(line).unwrap(),
        column: NonZeroU32::new(column).unwrap(),
    }
}

/// The message of a refusal of one problem says where it is, its file first, and what is wrong; that of several says how many, and the first.
///
/// Scenario: one problem of a value is refused at a time: in a file, as a whole and at a line; in no file, at a pointer, at a line and as a whole; then the third with the first two after it.
///
/// Expected behavior:
/// - each message says the problem at its file in backquotes, then its line and its column, as `line 2, column 3`, or its pointer in backquotes, with a comma between them, and nothing of where for the whole of what is in no file;
/// - the refusal of three says that the value has 3 problems, each in `details`, and the first as one alone is said.
#[test]
fn a_refusal_says_where_its_first_problem_is_and_how_many_there_are() {
    let said = |first: &Problem, rest: &[Problem]| {
        Problems::refusal(Code::Invalid, "value", first, rest).to_string()
    };
    let pointed = in_none(Location::value(&["spec", "prefix"]), "It is too long.");

    assert_eq!(
        said(
            &Problem::new("a.toml", Location::Whole, "It is missing."),
            &[]
        ),
        "The value has a problem at `a.toml`: It is missing."
    );
    assert_eq!(
        said(
            &Problem::new("a.toml", text(2, 3), "A key is unknown."),
            &[]
        ),
        "The value has a problem at `a.toml`, line 2, column 3: A key is unknown."
    );
    assert_eq!(
        said(&pointed, &[]),
        "The value has a problem at `/spec/prefix`: It is too long."
    );
    assert_eq!(
        said(&in_none(text(2, 3), "A key is unknown."), &[]),
        "The value has a problem at line 2, column 3: A key is unknown."
    );
    assert_eq!(
        said(&in_none(Location::Whole, "It is no object."), &[]),
        "The value has a problem: It is no object."
    );
    assert_eq!(
        said(
            &pointed,
            &[
                in_none(Location::Whole, "It is no object."),
                in_none(text(2, 3), "A key is unknown."),
            ]
        ),
        "The value has 3 problems, each in `details`; the first is at `/spec/prefix`: It is too long."
    );
}

/// A problem in no file is written without `file`, and the contract of `policy check` admits it, where a `file` of null is refused.
///
/// Scenario: a refusal `bad_policy` is made of a problem of a value in no file and of one in a file, and written in an envelope of `policy check`; then its first problem is given a `file` of null.
///
/// Expected behavior:
/// - its details hold the first problem without `file`, and the second with its file;
/// - the contract admits it;
/// - the contract refuses the problem whose `file` is null.
#[test]
fn a_problem_in_no_file_is_written_without_one() {
    let contract = schema(POLICY_CHECK);
    let problems = [
        in_none(Location::value(&["board"]), "There is no board."),
        Problem::new("tags.toml", Location::Whole, "It is missing."),
    ];
    let refused = serde_json::to_value(Envelope::<Checked>::refused(
        "firstorder policy check",
        refusal(&problems).unwrap(),
        "Mend each problem, and check the policy again.",
        Vec::new(),
    ))
    .unwrap();
    let mut null = refused.clone();
    null["error"]["details"]["problems"][0]["file"] = json!(null);

    assert_eq!(
        refused["error"]["details"],
        json!({"problems": [
            {"location": "value", "pointer": "/board", "message": "There is no board."},
            {"file": "tags.toml", "location": "whole", "message": "It is missing."},
        ]})
    );
    assert!(admits(&contract, &refused), "{refused}");
    assert!(!admits(&contract, &null), "{null}");
}
