// SPDX-License-Identifier: Apache-2.0
//! The null that a contract never admits where a field may be absent.

use serde_json::{Value, json};

/// Gives each field of `value` that a shape may leave out the schema of its value alone, without null.
///
/// This crate leaves out a field that has no value, and never writes it as null, so an optional field's null is no value that a reader meets. A field that the schema requires keeps whatever its type says.
pub(super) fn absent(value: &mut Value) {
    match value {
        Value::Object(object) => {
            let required = object
                .get("required")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            if let Some(Value::Object(properties)) = object.get_mut("properties") {
                for (name, property) in properties.iter_mut() {
                    if !required.iter().any(|field| field == name.as_str()) {
                        without_null(property);
                    }
                }
            }
            for inner in object.values_mut() {
                absent(inner);
            }
        }
        Value::Array(values) => {
            for inner in values {
                absent(inner);
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
    }
}

/// Takes null out of what the schema `property` admits: from a choice between a schema and null, and from a list of types.
fn without_null(property: &mut Value) {
    let Some(schema) = property.as_object_mut() else {
        return;
    };
    let null = json!({ "type": "null" });
    if let Some(Value::Array(cases)) = schema.get("anyOf")
        && cases.len() == 2
        && cases.contains(&null)
        && let Some(Value::Object(kept)) = cases.iter().find(|case| **case != null).cloned()
    {
        schema.remove("anyOf");
        let mut merged = kept;
        merged.append(schema);
        *schema = merged;
    }
    if let Some(Value::Array(types)) = schema.get_mut("type") {
        types.retain(|kind| kind != "null");
        if let [only] = types.as_slice() {
            let only = only.clone();
            schema.insert("type".to_owned(), only);
        }
    }
}
