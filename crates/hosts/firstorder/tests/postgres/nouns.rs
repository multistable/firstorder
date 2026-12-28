// SPDX-License-Identifier: Apache-2.0
//! The program's nouns that a person meets in what it answers: each is one more thing to learn before it is of use.

use std::collections::BTreeSet;

use serde_json::Value;

/// The things of the program that a person may have to learn, each by the word or the phrase that its answers use for it. The list is closed: a noun that the program gains is added here, and then counts. A word that is plain English too, as `table`, counts in either sense, since nothing here tells the two apart.
const NOUNS: [&str; 47] = [
    "ask",
    "assignment",
    "attempt",
    "board",
    "budget",
    "card",
    "channel",
    "check",
    "column",
    "comment",
    "credential",
    "data product",
    "datasheet",
    "decision",
    "desk",
    "environment",
    "event",
    "extension",
    "grant",
    "installation",
    "kind",
    "lake",
    "lease",
    "link",
    "member",
    "metric",
    "milestone",
    "organisation",
    "owner",
    "permission",
    "piece",
    "plan",
    "policy",
    "pool",
    "project",
    "provider",
    "publish",
    "repository",
    "role",
    "routine",
    "runner",
    "session",
    "table",
    "tag",
    "token",
    "turn",
    "webhook",
];

/// Returns each of [`NOUNS`] that `answers` say to a person, in the singular or the plural: in any text that they hold but a command line, and in no name of a field.
pub(crate) fn met(answers: &[Value]) -> BTreeSet<&'static str> {
    let mut said = String::new();
    for answer in answers {
        read(answer, &mut said);
    }
    NOUNS
        .into_iter()
        .filter(|noun| {
            let plural = noun
                .strip_suffix('y')
                .map_or_else(|| format!("{noun}s"), |stem| format!("{stem}ies"));
            said.contains(&format!(" {noun} ")) || said.contains(&format!(" {plural} "))
        })
        .collect()
}

/// Adds to `said` each text in `value`, but those under the name `command`, which holds a command line: a line each, its words in lower case with a space on both sides of every one, so that a phrase is found whole and in one text alone.
fn read(value: &Value, said: &mut String) {
    match value {
        Value::String(text) => {
            let words = text.split(|mark: char| !mark.is_alphabetic());
            for word in words.filter(|word| !word.is_empty()) {
                said.push(' ');
                said.push_str(&word.to_lowercase());
            }
            said.push_str(" \n");
        }
        Value::Array(values) => values.iter().for_each(|value| read(value, said)),
        Value::Object(fields) => {
            for (name, value) in fields {
                if name != "command" {
                    read(value, said);
                }
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) => {}
    }
}
