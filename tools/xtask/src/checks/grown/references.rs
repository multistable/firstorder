// SPDX-License-Identifier: Apache-2.0
//! A reference of a published schema, read as what it names: in the file that holds it, or in another contract of the folder.

use std::collections::BTreeMap;

use serde_json::{Map, Value};

/// Why a reference is not followed.
pub(super) enum Unfollowed {
    /// It names no schema, or names one through too many references in a row.
    Nothing(String),
    /// A keyword beside it, which the comparison reads deeper, holds a reference of its own file, which the check would read in the file that the reference names; it says which.
    Beside(String),
}

/// The keywords whose schemas the comparison reads deeper, following the references inside them.
pub(super) const DEEPER: [&str; 7] = [
    "$defs",
    "additionalProperties",
    "allOf",
    "anyOf",
    "items",
    "oneOf",
    "properties",
];

/// How many references in a row are followed before the chain is taken for a loop.
pub(super) const HOPS: usize = 32;

/// The contracts of the folder as one side of the change holds them, by their paths below it.
pub(super) type Folder = BTreeMap<String, Value>;

/// A schema, and the contract that holds it, which a reference that names no file reads in.
#[derive(Clone, Copy)]
pub(super) struct Place<'a> {
    /// The schema.
    pub(super) value: &'a Value,
    /// The contract's path below the folder.
    pub(super) file: &'a str,
}

/// Returns the reference that the schema at `place` makes, where it makes one.
pub(super) fn reference(place: Place<'_>) -> Option<&str> {
    place.value.get("$ref")?.as_str()
}

/// Returns the schema at `place` as a reader sees it, and the contract that holds what it names: each reference followed, in the file or to another contract of `folder`, and the keywords beside a reference over those of what it names. Or it says why it is not followed: the reference names nothing, or a keyword beside it that is read deeper holds a reference of its own file, which it would read in another.
pub(super) fn followed(place: Place<'_>, folder: &Folder) -> Result<(Value, String), Unfollowed> {
    let mut value = place.value.clone();
    let mut file = place.file.to_owned();
    for _ in 0..HOPS {
        let Some(named) = value.get("$ref").and_then(Value::as_str).map(str::to_owned) else {
            return Ok((value, file));
        };
        let (other, pointer) = named.split_once('#').unwrap_or((named.as_str(), ""));
        let other = other.trim_start_matches("./");
        if !other.is_empty() && other != file {
            let deeper = DEEPER
                .iter()
                .find(|key| value.get(**key).is_some_and(local));
            if let Some(key) = deeper {
                return Err(Unfollowed::Beside(format!(
                    "holds beside its reference `{named}` a `{key}` whose own references name no file, and would be read in `{other}`, not in `{file}`"
                )));
            }
            other.clone_into(&mut file);
        }
        let target = folder
            .get(&file)
            .and_then(|contract| contract.pointer(pointer));
        let target = match target {
            Some(Value::Object(target)) => target,
            Some(
                Value::Null
                | Value::Bool(_)
                | Value::Number(_)
                | Value::String(_)
                | Value::Array(_),
            )
            | None => {
                return Err(Unfollowed::Nothing(format!(
                    "`{named}`, which names no schema"
                )));
            }
        };
        let mut seen: Map<String, Value> = target.clone();
        if let Value::Object(near) = &value {
            let beside = near.iter().filter(|(key, _)| key.as_str() != "$ref");
            seen.extend(beside.map(|(key, said)| (key.clone(), said.clone())));
        }
        value = Value::Object(seen);
    }
    let first = reference(place).unwrap_or_default();
    Err(Unfollowed::Nothing(format!(
        "`{first}`, through more than {HOPS} references in a row"
    )))
}

/// Returns each place of `schema`, which the contract `file` holds, that [`followed`] cannot follow in `folder`, at any depth that the comparison reads; `at` names the place as [`compare`](super::compare::compare) does.
pub(super) fn unread(schema: &Value, file: &str, at: &str, folder: &Folder) -> Vec<String> {
    let fields = match schema {
        Value::Object(fields) => fields,
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) | Value::Array(_) => {
            return Vec::new();
        }
    };
    let here = match followed(
        Place {
            value: schema,
            file,
        },
        folder,
    ) {
        Err(Unfollowed::Beside(why)) => Some(format!("{at} {why}")),
        Ok(_) | Err(Unfollowed::Nothing(_)) => None,
    };
    let below = fields
        .iter()
        .flat_map(|(key, inner)| match (key.as_str(), inner) {
            ("properties" | "$defs", Value::Object(named)) => named
                .iter()
                .flat_map(|(name, inner)| unread(inner, file, &format!("{at}, `{name}`"), folder))
                .collect(),
            ("anyOf" | "oneOf" | "allOf", Value::Array(items)) => items
                .iter()
                .flat_map(|inner| unread(inner, file, at, folder))
                .collect(),
            ("items" | "additionalProperties", _) => {
                unread(inner, file, &format!("{at}, each of it"), folder)
            }
            _ => Vec::new(),
        });
    here.into_iter().chain(below).collect()
}

/// Returns whether `value` holds, at any depth, a reference that names no file: one that is read in the file that holds it.
fn local(value: &Value) -> bool {
    match value {
        Value::Object(fields) => {
            let own = fields
                .get("$ref")
                .and_then(Value::as_str)
                .is_some_and(|named| named.starts_with('#'));
            own || fields.values().any(local)
        }
        Value::Array(items) => items.iter().any(local),
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => false,
    }
}
