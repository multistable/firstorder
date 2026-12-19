// SPDX-License-Identifier: Apache-2.0
//! The published shapes, which only grow: a program that was written to read an answer reads the answer of a newer one.
//!
//! Each schema is compared with the one that it was where the change starts. Each field stays, with its type, and stays required where it was, so that a program that reads the older shape reads the newer one. A type that was published requires no field that it did not, so that a program that writes the older shape writes what the newer one accepts; a type that is new requires what it likes. Each known value of an open set stays. What an answer can be besides may be narrowed, and never widened. The idea is from <https://github.com/multistable/munus> at e06e7d3f60f17ab052b3eab815d2788ebc3fb2bb, by The munus Authors.

use std::path::Path;

use serde_json::Value;

use crate::checks::change::Change;
use crate::finding::{Failure, Finding};

/// The folder of the published schemas.
const SCHEMAS: &str = "contracts/";

/// What a change of a shape breaks: the programs that read the older shape, and those that write it.
#[derive(Default)]
struct Broken {
    /// How a value of the newer shape may be none that a reader of the older one knows.
    reads: Vec<String>,
    /// How a value that a writer of the older shape writes may be one that the newer one refuses.
    writes: Vec<String>,
}

/// What to do instead.
const FIX: &str = "Keep what was published, and add beside it: a new field as optional, or a new type under another name where the field must be required.";

/// The keywords that say something of a shape and hold nothing of it.
const NOTES: [&str; 5] = ["$comment", "$schema", "description", "examples", "title"];

/// Returns a finding for each way in which a schema no longer says what it did.
pub(crate) fn check(root: &Path) -> Result<Vec<Finding>, Failure> {
    let change = Change::of(root)?;
    let mut findings = Vec::new();
    for path in change.held(SCHEMAS)? {
        let read = |text: Option<String>| serde_json::from_str::<Value>(&text?).ok();
        let Some(was) = read(change.before(&path)?) else {
            continue;
        };
        let mut broken = Broken::default();
        match read(std::fs::read_to_string(root.join(&path)).ok()) {
            Some(is) => compare(&was, &is, "the shape", &mut broken),
            None => broken
                .reads
                .push("the schema is gone, or is no JSON".to_owned()),
        }
        let reads = broken.reads.into_iter().map(|what| {
            format!("A program that reads the older shape cannot read this one: {what}.")
        });
        let writes = broken.writes.into_iter().map(|what| {
            format!("A program that writes the older shape writes what this one refuses: {what}.")
        });
        findings.extend(reads.chain(writes).map(|message| Finding {
            path: path.clone(),
            line: 1,
            rule: "OUT-003".to_owned(),
            message,
            fix: FIX.to_owned(),
        }));
    }
    Ok(findings)
}

/// Adds to `broken` each way in which a value of `is` may be none that a reader of `was` knows, or a value that a writer of `was` writes is one that `is` refuses, at the place `at`.
fn compare(was: &Value, is: &Value, at: &str, broken: &mut Broken) {
    let (was, is) = match (was, is) {
        (serde_json::Value::Object(was), serde_json::Value::Object(is)) => (was, is),
        (was, is) => {
            if was != is {
                broken
                    .reads
                    .push(format!("{at} was `{was}`, and is `{is}`"));
            }
            return;
        }
    };
    for (key, old) in was {
        if NOTES.contains(&key.as_str()) {
            continue;
        }
        let Some(new) = is.get(key) else {
            broken.reads.push(format!("{at} no longer says `{key}`"));
            continue;
        };
        match (key.as_str(), old, new) {
            ("properties" | "$defs", Value::Object(old), Value::Object(new)) => {
                for (name, old) in old {
                    let at = format!("{at}, `{name}`");
                    match new.get(name) {
                        Some(new) => compare(old, new, &at, broken),
                        None => broken.reads.push(format!("{at} is gone")),
                    }
                }
            }
            ("x-known-values", Value::Object(old), Value::Object(new)) => {
                for name in old.keys().filter(|name| !new.contains_key(*name)) {
                    broken
                        .reads
                        .push(format!("{at} no longer knows the value `{name}`"));
                }
            }
            ("required", Value::Array(old), Value::Array(new)) => {
                for name in old.iter().filter(|name| !new.contains(name)) {
                    broken.reads.push(format!("{at} may now lack {name}"));
                }
                required(at, new.iter().filter(|name| !old.contains(name)), broken);
            }
            ("anyOf" | "oneOf" | "allOf", Value::Array(old), Value::Array(new))
                if old.len() == new.len() =>
            {
                for (old, new) in old.iter().zip(new) {
                    compare(old, new, at, broken);
                }
            }
            ("items" | "additionalProperties", ..) => {
                compare(old, new, &format!("{at}, each of it"), broken);
            }
            _ if old != new => {
                broken
                    .reads
                    .push(format!("{at} said `{key}` of `{old}`, and says `{new}`"));
            }
            _ => {}
        }
    }
    // A type that required nothing says no `required`, so the loop above meets none.
    if let (None, Some(Value::Array(new))) = (was.get("required"), is.get("required")) {
        required(at, new.iter(), broken);
    }
}

/// Adds to `broken` that the type at `at` now requires each of `names`, which a writer of the older shape may leave out.
fn required<'a>(at: &str, names: impl Iterator<Item = &'a Value>, broken: &mut Broken) {
    for name in names {
        let name = name
            .as_str()
            .map_or_else(|| name.to_string(), str::to_owned);
        broken.writes.push(format!("{at} now requires `{name}`"));
    }
}
