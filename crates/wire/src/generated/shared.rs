// SPDX-License-Identifier: Apache-2.0
//! The contract of a refusal, and how each other contract that holds a refusal comes to refer to it.

use serde_json::{Map, Value};

use super::{KEPT, bounded, said, schema};
use crate::Refusal;

/// The contract of a refusal, which every other contract that holds one refers to.
pub(super) const REFUSAL: &str = "contracts/refusal.json";

/// The definitions that a contract holds of a refusal, each with what it refers to in [`REFUSAL`]: its own root, and its definitions.
const SHARED: [(&str, &str); 3] = [
    ("Refusal", "refusal.json"),
    ("Code", "refusal.json#/$defs/Code"),
    ("Class", "refusal.json#/$defs/Class"),
];

/// The keywords that a contract may add to its refusal beside the reference: the shape of `details` for one code.
const BESIDE: [&str; 2] = ["if", "then"];

/// Returns the schema of a refusal, with its code and its class, which [`REFUSAL`] holds.
pub(super) fn refusal() -> Map<String, Value> {
    let mut root = schema::<Refusal>();
    root.values_mut().for_each(bounded);
    said(root, KEPT)
}

/// Writes in `root`'s definitions each of [`SHARED`] as a reference to [`REFUSAL`], keeping beside the refusal's only what [`BESIDE`] names; where one of them is not what `REFUSAL` holds, it leaves all three as they are, so that the contract says no less than it did.
pub(super) fn shared(root: &mut Map<String, Value>) {
    let held = refusal();
    let definitions = match root.get_mut("$defs") {
        Some(Value::Object(definitions)) => definitions,
        Some(
            Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) | Value::Array(_),
        )
        | None => return,
    };
    let own = |name: &str| -> Option<Value> {
        match name {
            "Refusal" => Some(Value::Object(
                held.clone()
                    .into_iter()
                    .filter(|(key, _)| !["$schema", "title", "$defs"].contains(&key.as_str()))
                    .collect(),
            )),
            _ => held.get("$defs").and_then(|inner| inner.get(name)).cloned(),
        }
    };
    let alike = SHARED.iter().all(|&(name, _)| {
        let mut written = definitions.get(name).cloned();
        if let Some(Value::Object(written)) = &mut written {
            written.retain(|key, _| !BESIDE.contains(&key.as_str()));
        }
        written.is_some() && written == own(name)
    });
    if !alike {
        return;
    }
    for (name, target) in SHARED {
        if let Some(Value::Object(definition)) = definitions.get_mut(name) {
            let mut referred = Map::new();
            referred.insert("$ref".to_owned(), target.into());
            referred.extend(
                definition
                    .iter()
                    .filter(|(key, _)| BESIDE.contains(&key.as_str()))
                    .map(|(key, said)| (key.clone(), said.clone())),
            );
            *definition = referred;
        }
    }
}

#[cfg(test)]
mod tests;
