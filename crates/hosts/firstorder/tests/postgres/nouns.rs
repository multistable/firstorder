// SPDX-License-Identifier: Apache-2.0
//! The program's nouns that a person meets in what it answers: each is one more thing to learn before it is of use.

use std::collections::BTreeSet;

use serde_json::Value;

/// The things of the program that a person may have to learn, each by the word that its answers use for it. The list is closed: a noun that the program gains is added here, and then counts.
const NOUNS: [&str; 33] = [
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
    "connector",
    "decision",
    "desk",
    "environment",
    "extension",
    "grant",
    "kind",
    "lease",
    "link",
    "member",
    "milestone",
    "organisation",
    "piece",
    "plan",
    "policy",
    "pool",
    "project",
    "repository",
    "role",
    "runner",
    "session",
    "tag",
    "turn",
];

/// Returns each of [`NOUNS`] that `answers` say to a person, in the singular or the plural: in any text that they hold but a command line, and in no name of a field.
pub(crate) fn met(answers: &[Value]) -> BTreeSet<&'static str> {
    let mut words = BTreeSet::new();
    for answer in answers {
        read(answer, &mut words);
    }
    NOUNS
        .into_iter()
        .filter(|noun| {
            let plural = noun
                .strip_suffix('y')
                .map_or_else(|| format!("{noun}s"), |stem| format!("{stem}ies"));
            words.contains(*noun) || words.contains(&plural)
        })
        .collect()
}

/// Adds to `words` each word of the texts in `value`, in lower case, but those under the name `command`, which holds a command line.
fn read(value: &Value, words: &mut BTreeSet<String>) {
    match value {
        Value::String(text) => {
            let apart = text.split(|mark: char| !mark.is_alphabetic());
            words.extend(apart.map(str::to_lowercase));
        }
        Value::Array(values) => values.iter().for_each(|value| read(value, words)),
        Value::Object(fields) => {
            for (name, value) in fields {
                if name != "command" {
                    read(value, words);
                }
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) => {}
    }
}
