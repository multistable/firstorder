// SPDX-License-Identifier: Apache-2.0
//! How a set that may grow is published.
//!
//! In the code such a set is an enum, so that every `match` on it is whole. Outside, a reader must take a value that a newer program wrote. So the schema says no more than that the value is a text, and gives the known values, each with its sentence, under `x-known-values`, which constrains nothing.

use schemars::Schema;
use serde_json::{Map, Value};

/// Turns the schema of an enum whose cases are texts into one that takes any text, and tells the cases.
pub(crate) fn open(schema: &mut Schema) {
    let Some(serde_json::Value::Array(cases)) = schema.remove("oneOf") else {
        return;
    };
    let known: Map<String, Value> = cases
        .iter()
        .filter_map(|case| {
            let value = case.get("const")?.as_str()?;
            Some((value.to_owned(), case.get("description")?.clone()))
        })
        .collect();
    schema.insert("type".to_owned(), "string".into());
    schema.insert("x-known-values".to_owned(), known.into());
}
