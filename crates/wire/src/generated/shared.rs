// SPDX-License-Identifier: Apache-2.0
//! The contract of a refusal, and how each other contract that holds a refusal comes to refer to it; and how a contract refers to another for a shape that the other states.

use std::collections::BTreeSet;

use serde_json::{Map, Value, json};

use super::{KEPT, bounded, said, schema};
use crate::Refusal;

/// The contract of a refusal, which every other contract that holds one refers to.
pub(super) const REFUSAL: &str = "contracts/refusal.json";

/// The definitions that a contract holds of a refusal, each with what it refers to in [`REFUSAL`]: its own root, and its definitions.
const SHARED: &[(&str, &str)] = &[
    ("Refusal", "refusal.json"),
    ("Code", "refusal.json#/$defs/Code"),
    ("Class", "refusal.json#/$defs/Class"),
];

/// The keywords that a contract may add to its refusal beside the reference: the shape of `details` for one code.
const BESIDE: &[&str] = &["if", "then"];

/// Returns the schema of a refusal, with its code and its class, which [`REFUSAL`] holds.
pub(super) fn refusal() -> Map<String, Value> {
    let mut root = schema::<Refusal>();
    root.values_mut().for_each(bounded);
    said(root, KEPT)
}

/// Writes in `root`'s definitions each of [`SHARED`] as a reference to [`REFUSAL`], keeping beside the refusal's only what [`BESIDE`] names; where one of them is not what `REFUSAL` holds, it leaves each as it is, so that the contract says no less than it did.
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
    for &(name, target) in SHARED {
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

/// Writes in `root`'s definitions each of `names` as a reference to the definition of that name of `held`, the contract that stands at `file` beside it, and drops the definitions that nothing of `root` leads to any more; where one of them is not what `held` holds, it leaves `root` as it is, so that the contract says no less than it did.
pub(super) fn referred(
    root: &mut Map<String, Value>,
    held: &Map<String, Value>,
    file: &str,
    names: &[&str],
) {
    let definition = |contract: &Map<String, Value>, name: &str| {
        let definitions = contract.get("$defs")?;
        definitions.get(name).cloned()
    };
    let alike = names.iter().all(|name| {
        let own = definition(root, name);
        own.is_some() && own == definition(held, name)
    });
    if !alike {
        return;
    }
    if let Some(Value::Object(definitions)) = root.get_mut("$defs") {
        for name in names {
            definitions.insert(
                (*name).to_owned(),
                json!({ "$ref": format!("{file}#/$defs/{name}") }),
            );
        }
    }
    let reached = reached(root);
    if let Some(Value::Object(definitions)) = root.get_mut("$defs") {
        definitions.retain(|name, _| reached.contains(name));
    }
}

/// Returns the names of `root`'s definitions that its own keywords lead to, by a reference or by one definition after another.
fn reached(root: &Map<String, Value>) -> BTreeSet<String> {
    fn named(value: &Value, names: &mut Vec<String>) {
        match value {
            Value::Object(fields) => {
                let target = fields.get("$ref").and_then(Value::as_str);
                names.extend(
                    target
                        .and_then(|target| target.strip_prefix("#/$defs/"))
                        .map(str::to_owned),
                );
                fields.values().for_each(|field| named(field, names));
            }
            Value::Array(items) => items.iter().for_each(|item| named(item, names)),
            Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
        }
    }
    let definitions = root.get("$defs");
    let mut own = root.clone();
    own.remove("$defs");
    let mut waiting = Vec::new();
    named(&Value::Object(own), &mut waiting);
    let mut reached = BTreeSet::new();
    while let Some(name) = waiting.pop() {
        if let Some(definition) = definitions.and_then(|definitions| definitions.get(&name))
            && reached.insert(name)
        {
            named(definition, &mut waiting);
        }
    }
    reached
}

#[cfg(test)]
mod tests;
