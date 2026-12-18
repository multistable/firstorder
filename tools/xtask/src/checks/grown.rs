// SPDX-License-Identifier: Apache-2.0
//! The published shapes, which only grow: a program that was written to read an answer reads the answer of a newer one.
//!
//! Each schema is compared with the one that it was where the change starts. Each field stays, with its type, and stays required where it was. A new field may be required: these are shapes that this program writes, and a reader of an older one passes over it. A shape that it reads would need the other direction. Each known value of an open set stays. What an answer can be besides may be narrowed, and never widened. The idea is from <https://github.com/multistable/munus> at e06e7d3f60f17ab052b3eab815d2788ebc3fb2bb, by The munus Authors.

use std::path::Path;

use serde_json::Value;

use crate::checks::change::Change;
use crate::finding::{Failure, Finding};

/// The folder of the published schemas.
const SCHEMAS: &str = "schemas/";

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
        let mut broken = Vec::new();
        match read(std::fs::read_to_string(root.join(&path)).ok()) {
            Some(is) => compare(&was, &is, "the shape", &mut broken),
            None => broken.push("the schema is gone, or is no JSON".to_owned()),
        }
        findings.extend(broken.into_iter().map(|what| Finding {
            path: path.clone(),
            line: 1,
            rule: "OUT-003".to_owned(),
            message: format!("A program that reads the older shape cannot read this one: {what}."),
            fix: "Keep what was published, and add beside it.".to_owned(),
        }));
    }
    Ok(findings)
}

/// Adds to `broken` each way in which a value of `is` may be none that a reader of `was` knows, at the place `at`.
fn compare(was: &Value, is: &Value, at: &str, broken: &mut Vec<String>) {
    let (was, is) = match (was, is) {
        (serde_json::Value::Object(was), serde_json::Value::Object(is)) => (was, is),
        (was, is) => {
            if was != is {
                broken.push(format!("{at} was `{was}`, and is `{is}`"));
            }
            return;
        }
    };
    for (key, old) in was {
        if NOTES.contains(&key.as_str()) {
            continue;
        }
        let Some(new) = is.get(key) else {
            broken.push(format!("{at} no longer says `{key}`"));
            continue;
        };
        match (key.as_str(), old, new) {
            ("properties" | "$defs", Value::Object(old), Value::Object(new)) => {
                for (name, old) in old {
                    let at = format!("{at}, `{name}`");
                    match new.get(name) {
                        Some(new) => compare(old, new, &at, broken),
                        None => broken.push(format!("{at} is gone")),
                    }
                }
            }
            ("x-known-values", Value::Object(old), Value::Object(new)) => {
                for name in old.keys().filter(|name| !new.contains_key(*name)) {
                    broken.push(format!("{at} no longer knows the value `{name}`"));
                }
            }
            ("required", Value::Array(old), Value::Array(new)) => {
                for name in old.iter().filter(|name| !new.contains(name)) {
                    broken.push(format!("{at} may now lack {name}"));
                }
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
                broken.push(format!("{at} said `{key}` of `{old}`, and says `{new}`"));
            }
            _ => {}
        }
    }
}
