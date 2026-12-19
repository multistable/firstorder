// SPDX-License-Identifier: Apache-2.0
//! Each set that may grow, as every contract publishes it: open, and each set that is published closed named as closed.

use serde_json::{Value, json};

use crate::contracts::{COMMANDS, DESCRIBE, DEV_CASES, EVENTS, admits, schema};

/// Each contract, with the definitions that it publishes closed: sums that the program matches in full, and to which no newer program adds a case.
const CONTRACTS: [(&str, &str, &[&str]); 4] = [
    ("describe", DESCRIBE, &["Class"]),
    ("dev cases", DEV_CASES, &["CaseAnswer", "Class"]),
    ("events", EVENTS, &["Holder", "Role"]),
    ("commands", COMMANDS, &["Role"]),
];

/// Returns the names of the definitions of `root` that are published closed: those that list their values, and the unions.
fn closed(root: &Value) -> Vec<&str> {
    root["$defs"]
        .as_object()
        .unwrap()
        .iter()
        .filter(|(_, defined)| defined.get("enum").is_some() || defined.get("oneOf").is_some())
        .map(|(name, _)| name.as_str())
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
/// - each schema that tells known values is any text, lists no values, and admits `newer`;
/// - `describe` tells 4 such sets, `dev cases` 1, the events 12 and the commands 8.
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
        }
        counts.push((name, open.len()));
    }
    assert_eq!(
        counts,
        [
            ("describe", 4),
            ("dev cases", 1),
            ("events", 12),
            ("commands", 8)
        ]
    );
}

/// A set published closed that is not named closed is found, whether it lists its values or is a union of them.
///
/// Scenario: in the events' contract, the stages of a check are planted closed, as a list of values and then as a union of constants.
///
/// Expected behavior:
/// - each time, the stages are among the closed definitions, beside the holder and the role.
#[test]
fn a_set_planted_closed_is_found() {
    let plantings = [
        json!({"type": "string", "enum": ["brief", "build"]}),
        json!({"oneOf": [{"type": "string", "const": "brief"}, {"type": "string", "const": "build"}]}),
    ];

    for planted in plantings {
        let mut root = schema(EVENTS);
        root["$defs"]["Stage"] = planted;
        let mut found = closed(&root);
        found.sort_unstable();

        assert_eq!(found, ["Holder", "Role", "Stage"]);
    }
}
