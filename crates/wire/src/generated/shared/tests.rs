// SPDX-License-Identifier: Apache-2.0
//! Where a contract's refusal, or another shape that another contract states, is written as a reference, and where it is left as it is. Held here since no type that this crate publishes writes a refusal other than the shared one, or an item of the feed other than the feed's own, so no caller can show what is done with one.

use serde_json::{Map, Value, json};

use super::{referred, refusal, shared};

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

/// A shape that another contract states is written as a reference to it, and what only that shape led to is dropped; where the two differ, the contract is left as it is.
///
/// Scenario: a contract whose root is a `Page` of an `Item`, which holds a `Number`, beside a `Note` that the page leads to by a list, refers to another contract for its `Item`; first where the other states the same item, and then where the other's holds one more sentence.
///
/// Expected behavior:
/// - the first is left with its `Page`, its `Note` and an `Item` that is the reference alone, and no `Number`;
/// - the second is as it was.
#[test]
fn a_shape_is_referred_to_only_where_the_other_contract_states_the_same() {
    let item = json!({"properties": {"seq": {"$ref": "#/$defs/Number"}}});
    let page = json!({"properties": {
        "items": {"type": "array", "items": {"$ref": "#/$defs/Item"}},
        "notes": {"anyOf": [{"$ref": "#/$defs/Note"}]},
    }});
    let contract = |item: &Value| -> Map<String, Value> {
        Map::from_iter([
            ("$ref".to_owned(), json!("#/$defs/Page")),
            (
                "$defs".to_owned(),
                json!({"Page": page, "Item": item, "Number": {"type": "integer"}, "Note": {"type": "string"}}),
            ),
        ])
    };
    let mut root = contract(&item);
    let mut other = item.clone();
    other["description"] = json!("Another sentence.");
    let mut differing = contract(&item);

    referred(&mut root, &contract(&item), "other.json", &["Item"]);
    referred(&mut differing, &contract(&other), "other.json", &["Item"]);

    assert_eq!(root["$ref"], "#/$defs/Page");
    assert_eq!(
        root["$defs"],
        json!({"Page": page, "Item": {"$ref": "other.json#/$defs/Item"}, "Note": {"type": "string"}})
    );
    assert_eq!(differing, contract(&item));
}
