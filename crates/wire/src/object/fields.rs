// SPDX-License-Identifier: Apache-2.0
//! What each field of an object states before any contract is written.
//!
//! A field of a spec says what it is for, in its doc comment, and where its default comes from, as `x-default-from`: a client that leaves the field out knows from the contract who gives the value in force, which the object then states under its `defaults`; but a field whose absence means that there is no such thing, as a tag with no `hold` stops nothing, puts no value in force, and is not stated there. A field that a client must give has no default, and owes no source of one: the contract requires it, and states no `default` for it. One that has a default and is always written is required too, since a contract is of what is written, and owes its source all the same. And no field of an object takes a name that Terraform reserves in a resource, so that a Terraform provider names each field as the contract does. The example `schemas` asks this of every contract first, and writes none while a field owes something.

use serde_json::{Map, Value};

use crate::Generated;
use crate::object::Source;

/// The names that Terraform reserves in a resource, which no field of an object takes: the arguments that it gives every resource, and the two blocks of an apply, `connection` and `provisioner`.
const RESERVED: &[&str] = &[
    "connection",
    "count",
    "depends_on",
    "for_each",
    "lifecycle",
    "provider",
    "provisioner",
];

/// Returns a line for each thing that a field of an object owes in the contracts `files`, none where they are as they must be, each in the form of a finding of the repository's checks: the rule, the contract, what is wrong and the fix.
///
/// An object is a contract, or one of its definitions, with a field `spec`, whose reference names the definition of what a client writes. So a new collection is judged with no list to add it to.
#[must_use]
pub fn unstated(files: &[Generated]) -> Vec<String> {
    let mut found = Vec::new();
    for file in files {
        // A text that is no JSON reads as a contract with no object, and is not one that `generated` gives, which writes each from a value.
        let root: Value = serde_json::from_str(&file.text).unwrap_or_default();
        let definitions = root.get("$defs").and_then(Value::as_object);
        let titled = root.get("title").and_then(Value::as_str);
        let within = definitions
            .into_iter()
            .flatten()
            .map(|(name, shape)| (name.as_str(), shape));
        for (kind, shape) in std::iter::once((titled.unwrap_or(file.path), &root)).chain(within) {
            let owed = owed(kind, shape, definitions);
            found.extend(
                owed.into_iter().map(|(rule, said, fix)| {
                    format!("[{rule}] {}:1: {said} — fix: {fix}", file.path)
                }),
            );
        }
    }
    found
}

/// What a field owes: the rule that it breaks, what is wrong, and the fix.
type Owed = (&'static str, String, &'static str);

/// Returns what the fields of `shape` owe where it is an object, of the kind `kind`, whose spec is one of `definitions`; and nothing where it has no `spec`.
fn owed(kind: &str, shape: &Value, definitions: Option<&Map<String, Value>>) -> Vec<Owed> {
    let Some(spec) = shape.pointer("/properties/spec") else {
        return Vec::new();
    };
    let written = spec
        .get("$ref")
        .and_then(Value::as_str)
        .and_then(|reference| reference.strip_prefix("#/$defs/"))
        .and_then(|name| definitions?.get(name));
    let Some(written) = written else {
        return vec![(
            "OUT-004",
            format!(
                "`{kind}`'s `spec` names no definition of its contract, so its fields cannot be judged."
            ),
            "Give the spec a type of its own, whose definition the contract holds.",
        )];
    };
    let mut found: Vec<Owed> = fields(shape)
        .chain(fields(written))
        .filter(|(name, _)| RESERVED.contains(name))
        .map(|(name, _)| {
            (
                "OUT-005",
                format!(
                    "`{kind}`'s field `{name}` takes a name that Terraform reserves in a resource."
                ),
                "Give the field another name.",
            )
        })
        .collect();
    let required = written.get("required").and_then(Value::as_array);
    let required = |name: &str| required.is_some_and(|names| names.iter().any(|one| one == name));
    for (name, field) in fields(written) {
        let described = field.get("description").and_then(Value::as_str);
        if described.is_none_or(|said| said.trim().is_empty()) {
            found.push((
                "OUT-004",
                format!("`{kind}`'s spec field `{name}` does not say what it is for."),
                "Give the field a doc comment of one sentence or more.",
            ));
        }
        // A field that reads with a default states it as its `default`, whether or not it is always written, and so required.
        let must_be_given = required(name) && field.get("default").is_none();
        match field.get("x-default-from") {
            None if must_be_given => {}
            None => found.push((
                "OUT-004",
                format!("`{kind}`'s spec field `{name}` does not say where its default comes from."),
                "Give the field `x-default-from`, one of the sources that `Source` lists.",
            )),
            Some(from) if serde_json::from_value::<Source>(from.clone()).is_err() => found.push((
                "OUT-004",
                format!("`{kind}`'s spec field `{name}` takes its default from {from}, which is no source that the program knows."),
                "Name in `x-default-from` one of the sources that `Source` lists.",
            )),
            Some(_) => {}
        }
    }
    found
}

/// Returns the fields of `shape`, each by its name with its schema, in their order.
fn fields(shape: &Value) -> impl Iterator<Item = (&str, &Value)> {
    shape
        .get("properties")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
        .map(|(name, field)| (name.as_str(), field))
}
