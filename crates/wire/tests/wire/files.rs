// SPDX-License-Identifier: Apache-2.0
//! The committed files against the types that they are written from.

use firstorder_wire::board::GREATEST_EXACT;
use firstorder_wire::log::Entry;
use firstorder_wire::{Generated, Listing, Sample, generated};
use serde_json::{Value, json};

use crate::contracts::{
    BOARDS, CARD_VIEW, COMMANDS, COMMITTED, DESCRIBE, DEV_CASES, DEV_READ, DOCTOR_REPLAY, EVENTS,
    LISTING, ORGANISATION_ID, PERMISSIONS, PLAN, POLICY_CHECK, RECEIPT, REFUSAL, SERVE,
    SERVE_SAYINGS, admits, schema,
};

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
/// - the crate generates the eighteen contracts, at their paths;
/// - no committed one is stale.
#[test]
fn each_committed_contract_is_what_its_type_writes() {
    let committed = [
        ("contracts/describe.json", DESCRIBE),
        ("contracts/listing.json", LISTING),
        ("contracts/dev-cases.json", DEV_CASES),
        ("contracts/dev-read.json", DEV_READ),
        ("contracts/events.json", EVENTS),
        ("contracts/commands.json", COMMANDS),
        ("contracts/policy-check.json", POLICY_CHECK),
        ("contracts/receipt.json", RECEIPT),
        ("contracts/serve.json", SERVE),
        ("contracts/serve-sayings.json", SERVE_SAYINGS),
        ("contracts/card-view.json", CARD_VIEW),
        ("contracts/committed.json", COMMITTED),
        ("contracts/doctor-replay.json", DOCTOR_REPLAY),
        ("contracts/organisation-id.json", ORGANISATION_ID),
        ("contracts/permissions.json", PERMISSIONS),
        ("contracts/boards.json", BOARDS),
        ("contracts/plan.json", PLAN),
        ("contracts/refusal.json", REFUSAL),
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

/// The listing's published sentence says the most entries that a listing holds, which `Listing::MOST` is.
///
/// Scenario: `Listing::MOST` is asked, and the description of `Listing` in the committed listing contract is read.
///
/// Expected behavior:
/// - `Listing::MOST` is 12, so that a change of it fails here until the published sentence says the new number;
/// - the description says that each level above the lowest is listed while the listing holds twelve at most.
#[test]
fn the_listings_sentence_says_the_most_that_it_holds() {
    let root = schema(LISTING);
    let said = root["$defs"]["Listing"]["description"].as_str().unwrap();

    assert_eq!(
        Listing::MOST,
        12,
        "say the new number in `Listing`'s sentence, then here"
    );
    assert!(
        said.contains("each above it while the listing holds twelve at most"),
        "{said}"
    );
}

/// Returns each whole number's schema at or below `node` at `path`, with where it stands.
fn whole_numbers<'a>(node: &'a Value, path: &str) -> Vec<(String, &'a Value)> {
    let below: Vec<(String, &Value)> = match node {
        Value::Object(fields) => fields
            .iter()
            .flat_map(|(name, field)| whole_numbers(field, &format!("{path}/{name}")))
            .collect(),
        Value::Array(items) => items
            .iter()
            .enumerate()
            .flat_map(|(at, item)| whole_numbers(item, &format!("{path}/{at}")))
            .collect(),
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => Vec::new(),
    };
    (node["type"] == "integer")
        .then(|| (path.to_owned(), node))
        .into_iter()
        .chain(below)
        .collect()
}

/// Returns where, in `root`, a whole number's schema lacks a least or a greatest value.
fn unbounded(root: &Value) -> Vec<String> {
    whole_numbers(root, "")
        .into_iter()
        .filter(|(_, number)| number.get("minimum").is_none() || number.get("maximum").is_none())
        .map(|(path, _)| path)
        .collect()
}

/// Returns where, in `root`, a whole number's greatest value is past 2^53 − 1, which a reader that keeps numbers as doubles cannot hold exactly.
fn past_exact(root: &Value) -> Vec<String> {
    whole_numbers(root, "")
        .into_iter()
        .filter(|(_, number)| {
            number["maximum"]
                .as_u64()
                .is_some_and(|most| most > GREATEST_EXACT)
        })
        .map(|(path, _)| path)
        .collect()
}

/// Each whole number in a contract is bounded as its type reads it, never past 2^53 − 1, but for the scalar's, which `describe` and `dev cases` published unbounded and the other envelopes hold as they do.
///
/// Scenario: every whole number's schema in each committed contract is asked for its bounds; then one is planted without its greatest, and one with the greatest of a 64-bit number; then a line's card revision and its seq are each given at their greatest and past it.
///
/// Expected behavior:
/// - in the events', the commands', the receipt's, `serve`'s sayings', a board's as an object, the plan's and the refusal's contracts, each whole number has a least and a greatest, and no greatest is past 2^53 − 1;
/// - in `describe`, `dev cases`, `dev read`, `policy check`, `serve`, the endpoints' two, `doctor --replay` and the listing, only the scalar's number has neither;
/// - each planted number is found;
/// - the events' contract and the type each read a line at the card's revision 4294967295, and each refuses 4294967296;
/// - they each read a line whose seq is 9007199254740991, and each refuses 9007199254740992.
#[test]
fn each_whole_number_in_a_contract_is_bounded_as_its_type_reads_it() {
    let contracts = [
        DESCRIBE,
        DEV_CASES,
        DEV_READ,
        EVENTS,
        COMMANDS,
        POLICY_CHECK,
        RECEIPT,
        SERVE,
        SERVE_SAYINGS,
        CARD_VIEW,
        COMMITTED,
        DOCTOR_REPLAY,
        BOARDS,
        PLAN,
        REFUSAL,
        LISTING,
    ]
    .map(schema);
    let mut planted = schema(COMMANDS);
    planted["$defs"]["accept"]["properties"]["brief_revision"]
        .as_object_mut()
        .unwrap()
        .remove("maximum");
    let mut wide = schema(EVENTS);
    wide["$defs"]["Seq"]["maximum"] = json!(u64::MAX);
    let at = |field: &str, n: u64| {
        let mut line = serde_json::to_value(&Entry::samples()[0]).unwrap();
        line[field] = json!(n);
        line
    };
    let line = |n: u64| at("revision", n);
    let seq = |n: u64| at("seq", n);

    assert_eq!(
        contracts.iter().map(unbounded).collect::<Vec<_>>(),
        [
            vec!["/$defs/Scalar/anyOf/0".to_owned()],
            vec!["/$defs/Scalar/anyOf/0".to_owned()],
            vec!["/$defs/Scalar/anyOf/0".to_owned()],
            Vec::new(),
            Vec::new(),
            vec!["/$defs/Scalar/anyOf/0".to_owned()],
            Vec::new(),
            vec!["/$defs/Scalar/anyOf/0".to_owned()],
            Vec::new(),
            vec!["/$defs/Scalar/anyOf/0".to_owned()],
            vec!["/$defs/Scalar/anyOf/0".to_owned()],
            vec!["/$defs/Scalar/anyOf/0".to_owned()],
            Vec::new(),
            Vec::new(),
            Vec::new(),
            vec!["/$defs/Scalar/anyOf/0".to_owned()],
        ]
    );
    assert_eq!(
        contracts.iter().map(past_exact).collect::<Vec<_>>(),
        vec![Vec::<String>::new(); contracts.len()]
    );
    assert_eq!(
        unbounded(&planted),
        ["/$defs/accept/properties/brief_revision"]
    );
    assert_eq!(past_exact(&wide), ["/$defs/Seq"]);
    assert!(admits(&contracts[3], &line(4_294_967_295)));
    assert!(serde_json::from_value::<Entry>(line(4_294_967_295)).is_ok());
    assert!(!admits(&contracts[3], &line(4_294_967_296)));
    assert!(serde_json::from_value::<Entry>(line(4_294_967_296)).is_err());
    assert!(admits(&contracts[3], &seq(GREATEST_EXACT)));
    assert!(serde_json::from_value::<Entry>(seq(GREATEST_EXACT)).is_ok());
    assert!(!admits(&contracts[3], &seq(GREATEST_EXACT + 1)));
    assert!(serde_json::from_value::<Entry>(seq(GREATEST_EXACT + 1)).is_err());
}
