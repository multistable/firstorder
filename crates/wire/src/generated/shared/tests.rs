// SPDX-License-Identifier: Apache-2.0
//! Where a contract's refusal is written as a reference, and where it is left as it is. Held here since no type that this crate publishes writes a refusal other than the shared one, so no caller can show what `shared` does with one.

use serde_json::{Map, Value, json};

use super::{refusal, shared};

/// Returns the definitions of a contract that holds the shared refusal, its code and its class, its refusal saying `details` for one code beside them.
fn holding() -> Map<String, Value> {
    let held = refusal();
    let mut definitions = Map::new();
    let mut said: Map<String, Value> = held
        .clone()
        .into_iter()
        .filter(|(key, _)| !["$schema", "title", "$defs"].contains(&key.as_str()))
        .collect();
    said.insert(
        "if".to_owned(),
        json!({"properties": {"code": {"const": "drifted"}}}),
    );
    said.insert("then".to_owned(), json!({"required": ["details"]}));
    definitions.insert("Refusal".to_owned(), Value::Object(said));
    for name in ["Code", "Class"] {
        if let Some(definition) = held.get("$defs").and_then(|inner| inner.get(name)) {
            definitions.insert(name.to_owned(), definition.clone());
        }
    }
    definitions
}

/// A contract's refusal that is the shared one is written as a reference, with what it says beside it; one that differs in any of its three definitions is left as it is, all three.
///
/// Scenario: two contracts hold a refusal, its code and its class, the refusal saying `details` for one code; in the second, the code's sentence differs from the shared one.
///
/// Expected behavior:
/// - the first's three definitions are each a reference to the contract of a refusal, the refusal's keeping its `if` and its `then`;
/// - the second's three definitions are as they were.
#[test]
fn a_refusal_is_referred_to_only_where_it_is_the_shared_one() {
    let mut alike = Map::new();
    alike.insert("$defs".to_owned(), Value::Object(holding()));
    let mut differing = alike.clone();
    differing["$defs"]["Code"]["description"] = Value::from("Another sentence.");
    let before = differing.clone();

    shared(&mut alike);
    shared(&mut differing);

    assert_eq!(
        alike["$defs"],
        json!({
            "Refusal": {
                "$ref": "refusal.json",
                "if": {"properties": {"code": {"const": "drifted"}}},
                "then": {"required": ["details"]},
            },
            "Code": {"$ref": "refusal.json#/$defs/Code"},
            "Class": {"$ref": "refusal.json#/$defs/Class"},
        })
    );
    assert_eq!(differing, before);
}
