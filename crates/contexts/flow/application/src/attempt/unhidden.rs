// SPDX-License-Identifier: Apache-2.0
//! What a turn host is answered, as it is written: every text of it without its hidden text, whichever field holds it, so that a field that is added later is told so too.

use hidden_text::without;
use serde::ser::Error;
use serde::{Serialize, Serializer};
use serde_json::Value;

#[cfg(test)]
mod tests;

/// What stands for a text of which nothing is left: Unicode's own mark of what was not carried over. A turn is so told that a text stood there, and no name that the contract says is never empty is told as none.
const NOTHING_LEFT: &str = "\u{fffd}";

/// An answer to a turn host, which is written as its own JSON with every text of it, at any depth and the names of its fields among them, without its hidden text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unhidden<T>(pub T);

impl<T: Serialize> Serialize for Unhidden<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let answer = serde_json::to_value(&self.0).map_err(S::Error::custom)?;
        unhidden(answer).serialize(serializer)
    }
}

/// Returns `value` with every text of it as [`told`] gives it.
fn unhidden(value: Value) -> Value {
    match value {
        Value::String(text) => Value::String(told(&text)),
        Value::Array(values) => values.into_iter().map(unhidden).collect(),
        Value::Object(fields) => fields
            .into_iter()
            .map(|(name, value)| (told(&name), unhidden(value)))
            .collect(),
        Value::Null | Value::Bool(_) | Value::Number(_) => value,
    }
}

/// Returns `text` without its hidden text, or [`NOTHING_LEFT`] where it held no other.
fn told(text: &str) -> String {
    let left = without(text);
    if left.is_empty() && !text.is_empty() {
        return NOTHING_LEFT.to_owned();
    }
    left
}
