// SPDX-License-Identifier: Apache-2.0
//! The committed contracts as the tests read them: a file's schema, one definition of it, and whether a schema admits a value.

use serde_json::{Map, Value, json};

/// The schema of `describe`, as the repository holds it.
pub(crate) const DESCRIBE: &str = include_str!("../../../../contracts/describe.json");

/// The schema of the log's entries, as the repository holds it.
pub(crate) const EVENTS: &str = include_str!("../../../../contracts/events.json");

/// The definitions of the commands' arguments, as the repository holds them.
pub(crate) const COMMANDS: &str = include_str!("../../../../contracts/commands.json");

/// Returns the schema that the committed `text` holds.
pub(crate) fn schema(text: &str) -> Value {
    serde_json::from_str(text).unwrap()
}

/// Returns the schema of the definition `name` of `root`, with every definition that it may refer to.
pub(crate) fn definition(root: &Value, name: &str) -> Value {
    json!({
        "$schema": root["$schema"],
        "$defs": root["$defs"],
        "$ref": format!("#/$defs/{name}"),
    })
}

/// Returns whether `schema` admits `value`, each format checked as well.
pub(crate) fn admits(schema: &Value, value: &Value) -> bool {
    jsonschema::options()
        .should_validate_formats(true)
        .build(schema)
        .unwrap()
        .is_valid(value)
}

/// Returns the object `value` with only the fields that the object schema `of` requires.
pub(crate) fn bare(value: &Value, of: &Value) -> Value {
    let required: Vec<&str> = of["required"].as_array().map_or_else(Vec::new, |names| {
        names.iter().filter_map(Value::as_str).collect()
    });
    let kept: Map<String, Value> = value
        .as_object()
        .unwrap()
        .iter()
        .filter(|(name, _)| required.contains(&name.as_str()))
        .map(|(name, field)| (name.clone(), field.clone()))
        .collect();
    Value::Object(kept)
}
