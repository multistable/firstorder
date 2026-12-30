// SPDX-License-Identifier: Apache-2.0
//! The contracts of the configured objects, one for each collection, in each of which the object's definition is named for the collection, as `Board` beside `BoardSpec`.

use serde_json::{Map, Value};

use super::{Generated, answered};
use crate::object::{BoardSpec, Object, SettingsSpec};

/// Returns the files of the configured objects, one for each collection, each in the one form that a read of the object is answered in: the object in the envelope.
pub(super) fn objects() -> [Generated; 2] {
    [
        Generated::of(
            "contracts/boards.json",
            named(answered::<Object<BoardSpec>>()),
        ),
        Generated::of(
            "contracts/settings.json",
            named(answered::<Object<SettingsSpec>>()),
        ),
    ]
}

/// The reference to an object's definition, as the type writes it, whatever the object's spec.
const OBJECT: &str = "#/$defs/Object";

/// Returns `root` with its definition of an object named for its collection: as the object's spec is named, without the ending `Spec`. So no two contracts hold two objects under one name, and a language that reads one keeps its own `Object`. A `root` that defines no object, or one whose spec is named otherwise, is returned as it is, and the test of the contracts' marks finds it.
fn named(mut root: Map<String, Value>) -> Map<String, Value> {
    let name = root
        .get("$defs")
        .and_then(|definitions| definitions.pointer("/Object/properties/spec/$ref"))
        .and_then(Value::as_str)
        .and_then(|reference| reference.strip_prefix("#/$defs/")?.strip_suffix("Spec"))
        .map(str::to_owned);
    let Some(name) = name else {
        return root;
    };
    if let Some(Value::Object(definitions)) = root.get_mut("$defs") {
        *definitions = std::mem::take(definitions)
            .into_iter()
            .map(|(key, definition)| {
                let key = if key == "Object" { name.clone() } else { key };
                (key, definition)
            })
            .collect();
    }
    let reference = Value::from(format!("#/$defs/{name}"));
    root.values_mut().for_each(|value| refer(value, &reference));
    root
}

/// Writes `reference` for each reference to [`OBJECT`] that stands in `value`, at any depth.
fn refer(value: &mut Value, reference: &Value) {
    match value {
        Value::Object(fields) => {
            for (key, field) in fields {
                if key == "$ref" && field == OBJECT {
                    field.clone_from(reference);
                }
                refer(field, reference);
            }
        }
        Value::Array(items) => items.iter_mut().for_each(|item| refer(item, reference)),
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
    }
}
