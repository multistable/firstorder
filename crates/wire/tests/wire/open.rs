// SPDX-License-Identifier: Apache-2.0
//! Each set that may grow, as every contract publishes it: open, saying what is done with a value that it does not know, and each set that is published closed named as closed; and a line that `serve` says, whose contract keeps a case that it does not know.

use firstorder_wire::board::Role;
use firstorder_wire::{Sample, Saying};
use serde_json::{Value, json};

use crate::contracts::{
    CARD_VIEW, COMMANDS, COMMITTED, DESCRIBE, DEV_CASES, DEV_READ, EVENTS, PERMISSIONS,
    POLICY_CHECK, RECEIPT, SERVE, SERVE_SAYINGS, admits, definition, schema,
};

/// Each contract, with the definitions that it publishes closed: sums that the program matches in full, and to which no newer program adds a case. A case's answer is a value or a refusal, and nothing else; a pull asked is found or not found, a pull as found is open, merged or closed, and an account is a person's or a bot's.
const CONTRACTS: [(&str, &str, &[&str]); 12] = [
    ("describe", DESCRIBE, &[]),
    ("dev cases", DEV_CASES, &["CaseAnswer"]),
    (
        "dev read",
        DEV_READ,
        &["ForgeAnswer", "PullFound", "Account"],
    ),
    ("events", EVENTS, &[]),
    ("commands", COMMANDS, &[]),
    ("policy check", POLICY_CHECK, &[]),
    ("receipt", RECEIPT, &["Receipt"]),
    ("serve", SERVE, &[]),
    ("serve's sayings", SERVE_SAYINGS, &[]),
    ("card view", CARD_VIEW, &[]),
    ("committed", COMMITTED, &[]),
    ("permissions", PERMISSIONS, &[]),
];

/// Returns the names of the definitions of `root` that are published closed, those that list their values and the unions, and first the root's own title where the root is one. A root with no definitions, as a set published alone is, has none of them.
fn closed(root: &Value) -> Vec<&str> {
    let shut = |defined: &Value| defined.get("enum").is_some() || defined.get("oneOf").is_some();
    let own = shut(root).then(|| root["title"].as_str().unwrap());
    own.into_iter()
        .chain(
            root.get("$defs")
                .and_then(Value::as_object)
                .into_iter()
                .flatten()
                .filter(|(_, defined)| shut(defined))
                .map(|(name, _)| name.as_str()),
        )
        .collect()
}

/// Returns each schema at or below `node` that tells its known values.
fn told(node: &Value) -> Vec<&Value> {
    let below: Vec<&Value> = match node {
        Value::Object(fields) => fields.values().flat_map(told).collect(),
        Value::Array(items) => items.iter().flat_map(told).collect(),
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => Vec::new(),
    };
    node.get("x-known-values")
        .map(|_| node)
        .into_iter()
        .chain(below)
        .collect()
}

/// Each set that may grow is open in every contract, and every closed set is one that is named closed.
///
/// Scenario: each committed contract's closed definitions are listed, and each schema in it that tells known values is given a value that no program knows.
///
/// Expected behavior:
/// - each contract publishes closed only the sets named closed for it;
/// - each schema that tells known values is any text, lists no values, admits `newer`, and says what is done with a value that it does not know, before its known values;
/// - it gives its known values as `examples`, in their order, and its description gives each with its sentence;
/// - `describe` tells 5 such sets, `dev cases` 2, `dev read` 3, a refusal's code and class and a failure (of the forge), the events 19, the commands 10, the link's kind among them, `policy check` 5: a refusal's code and class, a policy file, what two tags disagree over, and where a problem of a policy is, the receipt, `serve` and a committed command's answer 2 each, a refusal's code and class, the card view's answer 17, `serve`'s sayings 1, what a line says, and the permissions 1, a permission.
#[test]
fn each_set_that_may_grow_is_open_in_every_contract() {
    let mut counts = Vec::new();

    for (name, text, named_closed) in CONTRACTS {
        let root = schema(text);
        let open = told(&root);

        assert_eq!(closed(&root), named_closed, "{name}");
        for set in &open {
            assert_eq!(set["type"], "string", "{name}: {set}");
            for listing in ["enum", "oneOf", "anyOf", "const"] {
                assert!(set.get(listing).is_none(), "{name}: {set}");
            }
            assert!(admits(set, &json!("newer")), "{name}: {set}");
            let said = set["description"].as_str().unwrap_or_default();
            let known = set["x-known-values"].as_object().unwrap();
            let own = said
                .split_once("Known values: ")
                .map_or(said, |(own, _)| own);
            assert!(own.contains("does not know"), "{name}: {set}");
            assert_eq!(
                set["examples"],
                Value::from(known.keys().cloned().collect::<Vec<_>>()),
                "{name}: {set}"
            );
            for (value, sentence) in known {
                let told = format!("`{value}`: {}", sentence.as_str().unwrap());
                assert!(said.contains(&told), "{name}: {told}");
            }
        }
        counts.push((name, open.len()));
    }
    assert_eq!(
        counts,
        [
            ("describe", 5),
            ("dev cases", 2),
            ("dev read", 3),
            ("events", 19),
            ("commands", 10),
            ("policy check", 5),
            ("receipt", 2),
            ("serve", 2),
            ("serve's sayings", 1),
            ("card view", 17),
            ("committed", 2),
            ("permissions", 1)
        ]
    );
}

/// A set published closed that is not named closed is found, whether it lists its values or is a union of them, and whether it is a definition or the root.
///
/// Scenario: in the events' contract, the stages of a check are planted closed, as a list of values and then as a union of constants; then the root of the events' contract is planted as a union.
///
/// Expected behavior:
/// - each time, the stages are the one closed definition;
/// - the planted root is found by its title, `Entry`.
#[test]
fn a_set_planted_closed_is_found() {
    let plantings = [
        json!({"type": "string", "enum": ["brief", "build"]}),
        json!({"oneOf": [{"type": "string", "const": "brief"}, {"type": "string", "const": "build"}]}),
    ];

    let mut union = schema(EVENTS);
    union["oneOf"] = json!([{"type": "object"}]);

    for planted in plantings {
        let mut root = schema(EVENTS);
        root["$defs"]["Stage"] = planted;
        assert_eq!(closed(&root), ["Stage"]);
    }
    assert_eq!(closed(&union), ["Entry"]);
}

/// The roles that a caller chooses among are every role once, in the order of the board's columns, as the board's page names them: intake, waiting for a yes, waiting to start, working, needs a person, awaiting sign-off, landing, done and dropped.
///
/// Scenario: each role of `Role::ALL` is placed by a match over every role, and written.
///
/// Expected behavior:
/// - each stands at its column's place, and each is written in the published language's word for it.
#[test]
fn every_role_is_offered_once_in_the_order_of_the_columns() {
    let placed: Vec<usize> = Role::ALL
        .iter()
        .map(|role| match role {
            Role::Intake => 0,
            Role::WaitingForYes => 1,
            Role::WaitingToStart => 2,
            Role::Working => 3,
            Role::NeedsPerson => 4,
            Role::AwaitingSignoff => 5,
            Role::Landing => 6,
            Role::Done => 7,
            Role::Dropped => 8,
        })
        .collect();
    let written = serde_json::to_value(Role::ALL).unwrap();

    assert_eq!(placed, (0..9).collect::<Vec<_>>());
    assert_eq!(
        written,
        json!([
            "intake",
            "waiting_for_yes",
            "waiting_to_start",
            "working",
            "needs_person",
            "awaiting_signoff",
            "landing",
            "done",
            "dropped"
        ])
    );
}

/// A line that `serve` says is sorted by what it says, and its contract keeps a case that it does not know.
///
/// Scenario: the sample line is written; the contract is then given it, a line of a case that no program says yet, and a line that says nothing under `said`.
///
/// Expected behavior:
/// - the sample is written `{"said":"listening","address":"127.0.0.1:54321"}`, which the contract admits, and its fields are those of the definition named for its case;
/// - the contract admits the line of a case that it does not know, and refuses the line that says nothing under `said`.
#[test]
fn a_line_that_serve_says_is_sorted_by_what_it_says() {
    let root = schema(SERVE_SAYINGS);

    let written = serde_json::to_value(&Saying::samples()[0]).unwrap();

    assert_eq!(
        written,
        json!({"said": "listening", "address": "127.0.0.1:54321"})
    );
    assert!(admits(&root, &written));
    assert!(admits(
        &definition(&root, "Saying.listening"),
        &json!({"address": "127.0.0.1:54321"})
    ));
    assert!(!admits(&definition(&root, "Saying.listening"), &json!({})));
    assert!(admits(&root, &json!({"said": "standing_by"})));
    assert!(!admits(&root, &json!({"address": "127.0.0.1:54321"})));
}
