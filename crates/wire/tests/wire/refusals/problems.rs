// SPDX-License-Identifier: Apache-2.0
//! The one refusal that says every problem at once: its message, by where its first problem is, and its `details`, for a problem in a file and for one in none.

use std::num::NonZeroU32;

use firstorder_wire::policy::{Checked, refusal};
use firstorder_wire::{Code, Envelope, Location, Problem, Problems, Refusal};
use serde_json::json;

use crate::contracts::{POLICY_CHECK, admits, schema};

/// Returns the place of line `line`, column `column`.
fn text(line: u32, column: u32) -> Location {
    Location::Text {
        line: NonZeroU32::new(line).unwrap(),
        column: NonZeroU32::new(column).unwrap(),
    }
}

/// The message of a refusal of one problem says where it is, its file first, and what is wrong; that of several says how many, and the first.
///
/// Scenario: one problem of a value is refused at a time: in a file, as a whole, at a line and at the top of the file's value, whose pointer is empty; in no file, at a pointer, at a line, as a whole and at the top of the value; then the one at a pointer with the two in no file at a line and as a whole after it, and the one at the top of the value in no file with the one at a pointer after it.
///
/// Expected behavior:
/// - each message says the problem at its file in backquotes, then its line and its column, as `line 2, column 3`, or its pointer in backquotes, with a comma between them, and nothing of where for the whole of what is in no file;
/// - a problem at the top of the value is said as the whole is: at its file alone, and with nothing of where in no file, never at an empty pointer in backquotes;
/// - the refusal of three says that the value has 3 problems, each in `details`, and the first as one alone is said, and so does the refusal of two whose first is at the top of the value.
#[test]
fn a_refusal_says_where_its_first_problem_is_and_how_many_there_are() {
    let said = |first: &Problem, rest: &[Problem]| {
        Problems::refusal(Code::Invalid, "value", first, rest).to_string()
    };
    let pointed = Problem::at(Location::value(&["spec", "prefix"]), "It is too long.");
    let top = Problem::at(Location::value(&[]), "It is not the newest.");

    assert_eq!(
        said(
            &Problem::new("a.toml", Location::value(&[]), "It is not the newest."),
            &[]
        ),
        "The value has a problem at `a.toml`: It is not the newest."
    );
    assert_eq!(
        said(&top, &[]),
        "The value has a problem: It is not the newest."
    );
    assert_eq!(
        said(&top, std::slice::from_ref(&pointed)),
        "The value has 2 problems, each in `details`; the first is: It is not the newest."
    );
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
        said(&Problem::at(text(2, 3), "A key is unknown."), &[]),
        "The value has a problem at line 2, column 3: A key is unknown."
    );
    assert_eq!(
        said(&Problem::at(Location::Whole, "It is no object."), &[]),
        "The value has a problem: It is no object."
    );
    assert_eq!(
        said(
            &pointed,
            &[
                Problem::at(Location::Whole, "It is no object."),
                Problem::at(text(2, 3), "A key is unknown."),
            ]
        ),
        "The value has 3 problems, each in `details`; the first is at `/spec/prefix`: It is too long."
    );
}

/// A refusal of problems that each have a code of their own is of its first problem's code, which each problem holds, so that the refusal's code and its first problem's are one value.
///
/// Scenario: three problems of a plan, each beside its code, `plan_without_aim`, `budget_over_ceiling` and `piece_cycle`, are refused at once; then the third alone.
///
/// Expected behavior:
/// - the refusal of three is `plan_without_aim`, and its `details` hold the three in their order, each with its own code;
/// - the refusal of the third alone is `piece_cycle`, its one problem of that code.
#[test]
fn a_refusal_of_coded_problems_is_of_its_first_problems_code() {
    let found = |code: Code, pointer: &str, message: &str| {
        (code, Problem::at(Location::value(&[pointer]), message))
    };
    let aim = found(Code::PlanWithoutAim, "aim", "No aim.");
    let budget = found(Code::BudgetOverCeiling, "budget", "Too much.");
    let cycle = found(Code::PieceCycle, "piece", "A circle.");
    let written = |refusal: Refusal| serde_json::to_value(refusal).unwrap();
    let three = written(Problems::coded("plan", aim, [budget, cycle.clone()]));
    let one = written(Problems::coded("plan", cycle, []));

    assert_eq!(
        (&three["code"], &three["details"]),
        (
            &json!("plan_without_aim"),
            &json!({"problems": [
                {"location": "value", "pointer": "/aim", "message": "No aim.", "code": "plan_without_aim"},
                {"location": "value", "pointer": "/budget", "message": "Too much.", "code": "budget_over_ceiling"},
                {"location": "value", "pointer": "/piece", "message": "A circle.", "code": "piece_cycle"},
            ]})
        )
    );
    assert_eq!(
        (&one["code"], &one["details"]),
        (
            &json!("piece_cycle"),
            &json!({"problems": [
                {"location": "value", "pointer": "/piece", "message": "A circle.", "code": "piece_cycle"},
            ]})
        )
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
        Problem::at(Location::value(&["board"]), "There is no board."),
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
