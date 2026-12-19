// SPDX-License-Identifier: Apache-2.0
//! How a set that may grow is published: a set of texts, and a sum of shapes.
//!
//! In the code such a set is an enum, so that every `match` on it is whole. Outside, a reader must take a value that a newer program wrote. So the schema says no more than that the value is a text, and gives the known values, each with its sentence, under `x-known-values`, which constrains nothing.
//!
//! A sum whose cases carry shapes, tagged by one field with the shape under another, is published the same way, since a union that gains a case has widened what a reader must take. Its tag is any text, with the known values, and its shape any object; each known case's shape is the definition named for the case. Adding a case then adds a known value and a definition, and changes nothing that a reader already has.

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

/// Turns the union at the top of `root`, a sum tagged by the field `tag` with each case's shape under `content`, into one object whose `tag` is any text and whose `content` is any object, and tells the cases.
pub(crate) fn open_tagged(root: &mut Map<String, Value>, tag: &str, content: &str) {
    let known = by_case(root, tag, content);
    let property = |text: String| {
        let mut schema = Map::new();
        schema.insert("type".to_owned(), text.into());
        schema
    };
    let mut tagged = property("string".to_owned());
    tagged.insert(
        "description".to_owned(),
        format!("Which case this is, from a set that may grow. The definition named for it is what `{content}` holds.").into(),
    );
    tagged.insert("x-known-values".to_owned(), known.into());
    let mut shape = property("object".to_owned());
    shape.insert(
        "description".to_owned(),
        format!("The case's own fields, as the definition named for its `{tag}` says.").into(),
    );
    if let Some(Value::Object(properties)) = root.get_mut("properties") {
        properties.insert(tag.to_owned(), tagged.into());
        properties.insert(content.to_owned(), shape.into());
    }
    if let Some(Value::Array(required)) = root.get_mut("required") {
        required.extend([Value::from(tag), Value::from(content)]);
    }
}

/// Takes the union at the top of `root` away, gives the shape of each of its cases a definition named for the case, and returns the cases, each with its sentence.
///
/// A case's shape that is a definition already is moved to its new name. Nothing else refers to it, since it is the shape of that case alone.
pub(crate) fn by_case(
    root: &mut Map<String, Value>,
    tag: &str,
    content: &str,
) -> Map<String, Value> {
    let mut known = Map::new();
    let Some(serde_json::Value::Array(cases)) = root.shift_remove("oneOf") else {
        return known;
    };
    for case in cases {
        let Some(name) = case
            .pointer(&format!("/properties/{tag}/const"))
            .and_then(Value::as_str)
        else {
            continue;
        };
        let shape = case
            .pointer(&format!("/properties/{content}"))
            .cloned()
            .unwrap_or_default();
        known.insert(
            name.to_owned(),
            case.get("description").cloned().unwrap_or_default(),
        );
        let Some(definitions) = root.get_mut("$defs").and_then(Value::as_object_mut) else {
            continue;
        };
        let defined = shape
            .get("$ref")
            .and_then(Value::as_str)
            .and_then(|reference| reference.strip_prefix("#/$defs/"))
            .map(str::to_owned);
        let definition = defined
            .and_then(|old| definitions.shift_remove(&old))
            .unwrap_or(shape);
        definitions.insert(name.to_owned(), definition);
    }
    known
}
