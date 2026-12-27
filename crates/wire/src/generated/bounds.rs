// SPDX-License-Identifier: Apache-2.0
//! The least and the greatest that a contract states of each whole number.

use serde_json::{Map, Value};

/// Bounds each whole number of every definition of `root`, the schema of an envelope, but its scalar's, as [`bounded`] does. A definition added after the call is not bounded.
///
/// The scalar's whole number is any 64-bit one, whose bounds would pass 2^53 − 1, and it is published with none: a bound added now would narrow it, which a published shape never does.
pub(super) fn own_bounded(root: &mut Map<String, Value>) {
    if let Some(Value::Object(definitions)) = root.get_mut("$defs") {
        definitions
            .iter_mut()
            .filter(|(name, _)| name.as_str() != "Scalar")
            .for_each(|(_, definition)| bounded(definition));
    }
}

/// Gives each whole number of `value`, at any depth, the bounds of what its type reads, where the schema leaves one out: an unsigned number's least is 0, a `NonZero` one's is 1 already, and each one's greatest is its width's.
pub(super) fn bounded(value: &mut Value) {
    match value {
        Value::Object(object) => {
            if let Some((least, greatest)) =
                object.get("format").and_then(Value::as_str).and_then(width)
            {
                let least = object.shift_remove("minimum").unwrap_or(least);
                let greatest = object.shift_remove("maximum").unwrap_or(greatest);
                let mut ordered = Map::new();
                for (name, field) in std::mem::take(object) {
                    let format = name == "format";
                    ordered.insert(name, field);
                    if format {
                        ordered.insert("minimum".to_owned(), least.clone());
                        ordered.insert("maximum".to_owned(), greatest.clone());
                    }
                }
                *object = ordered;
            }
            object.values_mut().for_each(bounded);
        }
        Value::Array(values) => values.iter_mut().for_each(bounded),
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
    }
}

/// Returns the least and the greatest whole number of `format`, as the schema names a Rust integer's type; none for a format of another sort.
fn width(format: &str) -> Option<(Value, Value)> {
    let bounds = match format {
        "uint8" => (0.into(), u8::MAX.into()),
        "uint16" => (0.into(), u16::MAX.into()),
        "uint32" => (0.into(), u32::MAX.into()),
        "uint64" => (0.into(), u64::MAX.into()),
        "int8" => (i8::MIN.into(), i8::MAX.into()),
        "int16" => (i16::MIN.into(), i16::MAX.into()),
        "int32" => (i32::MIN.into(), i32::MAX.into()),
        "int64" => (i64::MIN.into(), i64::MAX.into()),
        _ => return None,
    };
    Some(bounds)
}
