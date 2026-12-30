// SPDX-License-Identifier: Apache-2.0
//! A board as an object, against `contracts/boards.json`: made from its id alone, with each value in force that its spec leaves out and where it comes from, and never one that its spec gives.

use firstorder_wire::Sample;
use firstorder_wire::object::{BoardSpec, Generation, Id, Object};
use firstorder_wire::policy::{Board, Boards};
use serde_json::{Value, json};

use crate::contracts::{BOARDS, admits, definition, schema};

/// Returns the default board that the tests hand over: the policy's sample, of the prefix `FO`, nine columns, three types of card and a reopen window of 14 days.
fn default() -> Board {
    Boards::samples().remove(0).board.remove(0)
}

/// The sample board's nine columns, as JSON writes them.
fn columns() -> Value {
    json!([
        {"name": "Triage", "role": "intake"},
        {"name": "Backlog", "role": "waiting_for_yes"},
        {"name": "Todo", "role": "waiting_to_start"},
        {"name": "In Progress", "role": "working"},
        {"name": "Needs Input", "role": "needs_person"},
        {"name": "Awaiting Sign-off", "role": "awaiting_signoff"},
        {"name": "Releasing", "role": "landing"},
        {"name": "Done", "role": "done"},
        {"name": "Canceled", "role": "dropped"},
    ])
}

/// The sample board's three types of card, as JSON writes them.
fn types() -> Value {
    json!({"bug": {"gated": true}, "feature": {"gated": true}, "question": {"gated": false}})
}

/// A board made from its id alone takes each value from the default board, but its prefix, which is its id's letters in capitals, and says each with where it comes from.
///
/// Scenario: an empty spec of the board `core-services2` is put in force beside the default board.
///
/// Expected behavior:
/// - the board in force has the id `core-services2`, the prefix `CORESERVICES`, and the default board's columns, types of card, reopen window of 14 days, showing and openness;
/// - its defaults are each of the six fields, each from `binary`, with the value in force.
#[test]
fn a_board_is_made_from_its_id_alone_with_each_value_in_force_and_its_source() {
    let id = Id::try_from("core-services2".to_owned()).unwrap();

    let (board, defaults) = BoardSpec::default().in_force(&id, &default());

    assert_eq!(board.id.as_str(), "core-services2");
    assert_eq!(board.prefix.as_str(), "CORESERVICES");
    assert_eq!(
        (board.hidden, board.open, board.reopen_within_days),
        (false, true, 14),
        "showing, openness and reopen window"
    );
    assert_eq!(board.columns, default().columns);
    assert_eq!(board.types, default().types);
    assert_eq!(
        serde_json::to_value(defaults).unwrap(),
        json!({
            "columns": {"value": columns(), "from": "binary"},
            "hidden": {"value": false, "from": "binary"},
            "open": {"value": true, "from": "binary"},
            "prefix": {"value": "CORESERVICES", "from": "binary"},
            "reopen_within_days": {"value": 14, "from": "binary"},
            "types": {"value": types(), "from": "binary"},
        })
    );
}

/// A value that the spec gives is in force as it is, and is never among the defaults.
///
/// Scenario: a spec that gives every field, and closes its board, and then one that gives its prefix and its reopen window alone, are each put in force beside the default board.
///
/// Expected behavior:
/// - the first board in force is the spec's, field by field, and has no defaults;
/// - the second takes its prefix and its reopen window from the spec, and its defaults are its columns, its showing, its openness and its types alone.
#[test]
fn a_value_that_the_spec_gives_is_in_force_and_never_a_default() {
    let id = Id::try_from("ops".to_owned()).unwrap();
    let whole: BoardSpec = serde_json::from_value(json!({
        "prefix": "OPS",
        "hidden": true,
        "open": false,
        "columns": [{"name": "In", "role": "intake"}],
        "types": {"task": {"gated": false}},
        "reopen_within_days": 2,
    }))
    .unwrap();
    let some: BoardSpec =
        serde_json::from_value(json!({"prefix": "OP", "reopen_within_days": 0})).unwrap();

    let (board, defaults) = whole.in_force(&id, &default());
    let (other, others) = some.in_force(&id, &default());

    assert_eq!(
        (
            board.prefix.as_str(),
            board.hidden,
            board.open,
            board.reopen_within_days
        ),
        ("OPS", true, false, 2)
    );
    assert_eq!(
        serde_json::to_value(&board.columns).unwrap(),
        json!([{"name": "In", "role": "intake"}])
    );
    assert_eq!(
        serde_json::to_value(&board.types).unwrap(),
        json!({"task": {"gated": false}})
    );
    assert!(defaults.is_empty(), "{defaults:?}");
    assert_eq!((other.prefix.as_str(), other.reopen_within_days), ("OP", 0));
    assert_eq!(
        others.keys().map(String::as_str).collect::<Vec<_>>(),
        ["columns", "hidden", "open", "types"]
    );
}

/// The contract of a board as an object admits each sample, and each reads back as it was written.
///
/// Scenario: the two samples, a board made by hand from its id alone and one that a Terraform workspace manages whose removal has begun, are each written, checked against the object that `contracts/boards.json` defines and read again; the first is read field by field.
///
/// Expected behavior:
/// - each is admitted by the contract, and reads as the one that was written;
/// - the first has the id `main`, the etag `b7c1f0`, the generation 1, no manager, an empty spec, the six defaults, and a status that observed generation 1 and waits on nothing;
/// - the second names its manager, `terraform` and `infra-main`, and its one condition, `Removing`.
#[test]
fn the_contract_admits_each_sample_and_each_reads_back() {
    let contract = definition(&schema(BOARDS), "Object");
    let samples = Object::<BoardSpec>::samples();
    let written: Vec<Value> = samples
        .iter()
        .map(|object| serde_json::to_value(object).unwrap())
        .collect();

    for (value, object) in written.iter().zip(&samples) {
        assert!(admits(&contract, value), "{value}");
        assert_eq!(
            &serde_json::from_value::<Object<BoardSpec>>(value.clone()).unwrap(),
            object
        );
    }
    assert_eq!(
        (
            &written[0]["id"],
            &written[0]["etag"],
            &written[0]["generation"],
            written[0].get("managed_by"),
            &written[0]["spec"],
            &written[0]["status"],
        ),
        (
            &json!("main"),
            &json!("b7c1f0"),
            &json!(1),
            None,
            &json!({}),
            &json!({"observed": 1, "conditions": []}),
        )
    );
    assert_eq!(
        written[0]["defaults"]
            .as_object()
            .unwrap()
            .keys()
            .collect::<Vec<_>>(),
        [
            "columns",
            "hidden",
            "open",
            "prefix",
            "reopen_within_days",
            "types"
        ]
    );
    assert_eq!(
        written[1]["managed_by"],
        json!({"manager": "terraform", "id": "infra-main"})
    );
    assert_eq!(written[1]["status"]["conditions"][0]["type"], "Removing");
}

/// An object's id is a slug of 63 characters at most, which ends with a letter or a digit, and the contract says the same.
///
/// Scenario: ids are read at the bounds of the rule, and the contract's definition of an id is asked of each: one of 63 characters and one of 64; one that begins with a digit, with a hyphen, or with a capital; one that ends with a hyphen; one that holds an underscore; and the empty one.
///
/// Expected behavior:
/// - `a`, `a-1` and one of 63 characters are read, and the contract admits each;
/// - the rest are refused `bad_ref`, and the contract admits none.
#[test]
fn an_id_is_a_slug_of_63_characters_at_most() {
    let contract = definition(&schema(BOARDS), "Id");
    let longest = format!("a{}", "b".repeat(62));
    let longer = format!("a{}", "b".repeat(63));

    for good in ["a", "a-1", longest.as_str()] {
        assert!(Id::try_from(good.to_owned()).is_ok(), "{good}");
        assert!(admits(&contract, &json!(good)), "{good}");
    }
    for bad in [longer.as_str(), "1a", "-a", "Ab", "a-", "a_b", ""] {
        let refused = Id::try_from(bad.to_owned()).unwrap_err();
        assert_eq!(
            serde_json::to_value(&refused).unwrap()["code"],
            "bad_ref",
            "{bad}"
        );
        assert!(!admits(&contract, &json!(bad)), "{bad}");
    }
}

/// A generation is a whole number from 1 to 2^53 − 1, and the contract says the same.
///
/// Scenario: generations are read at both bounds and just past each, and the contract's definition of a generation is asked of each.
///
/// Expected behavior:
/// - 1 and 9007199254740991 are read and admitted, and 1 is the first generation;
/// - 0 and 9007199254740992 are refused and not admitted;
/// - the generation after the first is 2, and there is none after the greatest.
#[test]
fn a_generation_runs_from_1_to_the_greatest_exact_number() {
    let contract = definition(&schema(BOARDS), "Generation");

    for good in [1_u64, 9_007_199_254_740_991] {
        assert!(Generation::try_from(good).is_ok(), "{good}");
        assert!(admits(&contract, &json!(good)), "{good}");
    }
    for bad in [0_u64, 9_007_199_254_740_992] {
        assert!(Generation::try_from(bad).is_err(), "{bad}");
        assert!(!admits(&contract, &json!(bad)), "{bad}");
    }
    assert_eq!(Generation::try_from(1).unwrap(), Generation::FIRST);
    assert_eq!(
        Generation::FIRST.next(),
        Some(Generation::try_from(2).unwrap())
    );
    let greatest = Generation::try_from(9_007_199_254_740_991).unwrap();
    assert_eq!(greatest.next(), None);
}
