// SPDX-License-Identifier: Apache-2.0
//! The committed files against the types that they are written from.

use firstorder_wire::board::Entry;
use firstorder_wire::{Generated, Sample, generated};
use serde_json::{Value, json};

use crate::contracts::{COMMANDS, DESCRIBE, DEV_CASES, EVENTS, admits, schema};

/// Returns the file that the crate generates for `describe`, the first that it lists.
fn describe() -> Option<Generated> {
    generated().into_iter().next()
}

/// The committed schema of `describe` is what its type says now.
///
/// Scenario: the file that the crate generates is compared with the one in the repository.
///
/// Expected behavior:
/// - its path is `contracts/describe.json`;
/// - the committed text is not stale.
#[test]
fn the_committed_schema_is_what_the_type_says() {
    let file = describe().unwrap();

    assert_eq!(file.path, "contracts/describe.json");
    assert!(
        !file.stale(Some(DESCRIBE)),
        "run `cargo run --package firstorder-wire --example schemas`, and commit what it writes"
    );
}

/// A schema that was edited by hand, or left behind by a change of its type, is stale.
///
/// Scenario: the committed schema is planted with one fault at a time: a field's name changed, the last line feed lost, and no file at all.
///
/// Expected behavior:
/// - each is stale.
#[test]
fn a_planted_schema_is_stale() {
    let file = describe().unwrap();
    let renamed = DESCRIBE.replace("\"version\"", "\"release\"");
    assert_ne!(renamed, DESCRIBE);

    assert!(file.stale(Some(&renamed)));
    assert!(file.stale(Some(DESCRIBE.trim_end())));
    assert!(file.stale(None));
}

/// Each committed contract is what its type writes now.
///
/// Scenario: each file that the crate generates is compared with the one that the repository holds at its path.
///
/// Expected behavior:
/// - the crate generates the four contracts, at their paths;
/// - no committed one is stale.
#[test]
fn each_committed_contract_is_what_its_type_writes() {
    let committed = [
        ("contracts/describe.json", DESCRIBE),
        ("contracts/dev-cases.json", DEV_CASES),
        ("contracts/events.json", EVENTS),
        ("contracts/commands.json", COMMANDS),
    ];
    let files = generated();

    assert_eq!(
        files.iter().map(|file| file.path).collect::<Vec<_>>(),
        committed.map(|(path, _)| path)
    );
    for (file, (_, text)) in files.iter().zip(committed) {
        assert!(!file.stale(Some(text)), "{} is stale", file.path);
    }
}

/// Returns where, at or below `node` at `path`, a whole number's schema lacks a least or a greatest value.
fn unbounded(node: &Value, path: &str) -> Vec<String> {
    let below: Vec<String> = match node {
        Value::Object(fields) => fields
            .iter()
            .flat_map(|(name, field)| unbounded(field, &format!("{path}/{name}")))
            .collect(),
        Value::Array(items) => items
            .iter()
            .enumerate()
            .flat_map(|(at, item)| unbounded(item, &format!("{path}/{at}")))
            .collect(),
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => Vec::new(),
    };
    let lacks = node["type"] == "integer"
        && (node.get("minimum").is_none() || node.get("maximum").is_none());
    lacks
        .then(|| path.to_owned())
        .into_iter()
        .chain(below)
        .collect()
}

/// Each whole number in a contract is bounded as its type reads it, but for the one that `describe` and `dev cases` published unbounded.
///
/// Scenario: every whole number's schema in each committed contract is asked for its bounds; then one is planted without its greatest; then a line's number among its card's lines is given at its greatest and past it.
///
/// Expected behavior:
/// - in the events' and the commands' contracts, each whole number has a least and a greatest;
/// - in `describe` and `dev cases`, only the scalar's number, published before the bounds, has neither;
/// - the planted number is found;
/// - the events' contract and the type each read a line numbered 4294967295 among its card's lines, and each refuses 4294967296.
#[test]
fn each_whole_number_in_a_contract_is_bounded_as_its_type_reads_it() {
    let contracts = [DESCRIBE, DEV_CASES, EVENTS, COMMANDS].map(schema);
    let mut planted = schema(COMMANDS);
    planted["$defs"]["accept"]["properties"]["brief_version"]
        .as_object_mut()
        .unwrap()
        .remove("maximum");
    let line = |n: u64| {
        let mut line = serde_json::to_value(&Entry::samples()[0]).unwrap();
        line["n"] = json!(n);
        line
    };

    assert_eq!(
        contracts
            .iter()
            .map(|root| unbounded(root, ""))
            .collect::<Vec<_>>(),
        [
            vec!["/$defs/Scalar/anyOf/0".to_owned()],
            vec!["/$defs/Scalar/anyOf/0".to_owned()],
            Vec::new(),
            Vec::new(),
        ]
    );
    assert_eq!(
        unbounded(&planted, ""),
        ["/$defs/accept/properties/brief_version"]
    );
    assert!(admits(&contracts[2], &line(4_294_967_295)));
    assert!(serde_json::from_value::<Entry>(line(4_294_967_295)).is_ok());
    assert!(!admits(&contracts[2], &line(4_294_967_296)));
    assert!(serde_json::from_value::<Entry>(line(4_294_967_296)).is_err());
}
