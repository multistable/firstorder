// SPDX-License-Identifier: Apache-2.0
//! The samples: for each case, one with every field that it may leave out left out, and none written with null.

use std::collections::BTreeSet;

use firstorder_wire::Sample;
use firstorder_wire::board::{Command, Entry};
use serde_json::Value;

use crate::contracts::{COMMANDS, EVENTS, schema};

/// Returns whether `value` holds null, at any depth.
fn holds_null(value: &Value) -> bool {
    match value {
        Value::Null => true,
        Value::Object(fields) => fields.values().any(holds_null),
        Value::Array(items) => items.iter().any(holds_null),
        Value::Bool(_) | Value::Number(_) | Value::String(_) => false,
    }
}

/// Returns the names of the fields of the object `value`.
fn fields(value: &Value) -> BTreeSet<&str> {
    value
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect()
}

/// Returns the fields that the definition `name` of `root` requires.
fn required<'a>(root: &'a Value, name: &str) -> BTreeSet<&'a str> {
    root["$defs"][name]["required"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect()
}

/// Returns each field, as `case.field`, that the definition named for a case of `written` in `root` lets it leave out and that no sample of the case leaves out; each value of `written` names its case in its field `case` and holds it in its field `shape`.
fn never_left_out(root: &Value, written: &[Value], case: &str, shape: &str) -> Vec<String> {
    let cases: BTreeSet<&str> = written
        .iter()
        .filter_map(|value| value[case].as_str())
        .collect();
    let mut found = Vec::new();
    for name in cases {
        let optional = root["$defs"][name]["properties"]
            .as_object()
            .into_iter()
            .flatten()
            .map(|(field, _)| field.as_str())
            .filter(|field| !required(root, name).contains(field));
        for field in optional {
            let left_out = written
                .iter()
                .filter(|value| value[case] == name)
                .any(|value| !fields(&value[shape]).contains(field));
            if !left_out {
                found.push(format!("{name}.{field}"));
            }
        }
    }
    found
}

/// Each kind and each command has a sample with every field that it may leave out left out, and no sample writes null.
///
/// Scenario: every sample entry and command is written; the fields of each kind's and each command's samples are compared with those that its definition requires; and every value written is searched for null.
///
/// Expected behavior:
/// - each kind and each command has a sample that writes exactly the fields that its definition requires;
/// - no sample writes null, at any depth, so that a field that writes null when it is empty fails.
#[test]
fn each_case_has_a_sample_with_its_optional_fields_left_out_and_none_writes_null() {
    let entries: Vec<Value> = Entry::samples()
        .iter()
        .map(|entry| serde_json::to_value(entry).unwrap())
        .collect();
    let commands: Vec<Value> = Command::samples()
        .iter()
        .map(|command| serde_json::to_value(command).unwrap())
        .collect();

    assert_eq!(
        never_left_out(&schema(EVENTS), &entries, "kind", "payload"),
        Vec::<String>::new()
    );
    assert_eq!(
        never_left_out(&schema(COMMANDS), &commands, "command", "args"),
        Vec::<String>::new()
    );
    for value in entries.iter().chain(&commands) {
        assert!(!holds_null(value), "{value}");
    }
}
