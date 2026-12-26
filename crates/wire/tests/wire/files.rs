// SPDX-License-Identifier: Apache-2.0
//! The committed files against the types that they are written from.

use firstorder_wire::board::GREATEST_EXACT;
use firstorder_wire::log::Entry;
use firstorder_wire::{Generated, Listing, Sample, generated};
use serde_json::{Value, json};

use crate::contracts::{
    BOARDS, CARD_VIEW, COMMANDS, COMMITTED, DESCRIBE, DEV_CASES, DEV_READ, DOCTOR_REPLAY, EVENTS,
    LISTING, ORGANISATION_ID, PERMISSIONS, PLAN, POLICY_CHECK, POOL_RUNNER, RECEIPT, REFUSAL,
    SERVE, SERVE_SAYINGS, WORK_ORDER, admits, schema,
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
/// - the crate generates the twenty contracts, at their paths;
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
        ("contracts/work-order.json", WORK_ORDER),
        ("contracts/pool-runner.json", POOL_RUNNER),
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

/// Returns the faults of the clause in which the published description of levels says where a listing shows level `level`: each word that says no place in a listing's order, and each place that is not true of the level.
fn misplaced(level: u8, clause: &str) -> Vec<String> {
    let mut faults = Vec::new();
    let mut after = None;
    for word in clause.split([' ', ',']).filter(|word| !word.is_empty()) {
        let true_of = match word {
            "after" | "before" => {
                after = Some(word == "after");
                true
            }
            "first" => level == 0,
            "last" => level == 3,
            "below" => after == Some(true),
            "above" => after == Some(false),
            "listed" | "and" | "every" | "level" | "levels" | "it" => true,
            other => match (other.parse::<u8>(), after) {
                (Ok(named), Some(true)) => named < level,
                (Ok(named), Some(false)) => named > level,
                _ => false,
            },
        };
        if !true_of {
            faults.push(format!("level {level}: {word}"));
        }
    }
    if !clause.starts_with("listed ") {
        faults.push(format!("level {level}: not listed"));
    }
    faults
}

/// Each level's published sentence says where a listing shows the level among the others, and nothing else: not what its commands need, which the command line's census holds of each command under CLI-003, nor what they reach, which is each command's own declaration and never its level's.
///
/// Scenario: the description of `Level` in the committed listing contract is cut into each level's clause, and each word of a clause is read as a place in a listing's order; then a clause is planted that says what a level's commands need.
///
/// Expected behavior:
/// - the description holds a clause for each level, from 0 to 3, in order;
/// - each word of a clause says that the level is listed: first, last, after or before a level that it names by number, or after every level below it or before every level above it;
/// - each place is true of its level: only level 0 is listed first and only level 3 last, and each level that it is listed after is below it and each that it is listed before above it;
/// - the planted clause is refused for its words.
#[test]
fn each_levels_sentence_says_only_where_a_listing_shows_it() {
    let root = schema(LISTING);
    let said = root["$defs"]["Level"]["description"].as_str().unwrap();
    let (_, levels) = said.split_once(": ").unwrap();
    let (levels, _) = levels.split_once(". ").unwrap();
    let clauses: Vec<(&str, &str)> = levels
        .split("; ")
        .map(|clause| clause.split_once(", ").unwrap_or((clause, "")))
        .collect();

    assert_eq!(
        clauses.iter().map(|(level, _)| *level).collect::<Vec<_>>(),
        ["0", "1", "2", "3"],
        "{said}"
    );
    for (level, clause) in (0..).zip(&clauses) {
        assert_eq!(misplaced(level, clause.1), Vec::<String>::new(), "{said}");
    }
    assert_eq!(
        misplaced(0, "listed first, who needs a server"),
        [
            "level 0: who",
            "level 0: needs",
            "level 0: a",
            "level 0: server"
        ]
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
/// - in the events', the commands', the receipt's, `serve`'s sayings', a board's as an object, the plan's, a work order's, a pool's calls' and the refusal's contracts, each whole number has a least and a greatest, and no greatest is past 2^53 − 1;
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
        WORK_ORDER,
        POOL_RUNNER,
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
