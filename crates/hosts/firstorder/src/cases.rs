// SPDX-License-Identifier: Apache-2.0
//! The rules that `dev cases` answers recorded cases by: for each, how a case's values are read into the rule's types, and how its answer is written in the case's own form.
//!
//! One row for each rule, with its function. A case writes bytes as their text where they are UTF-8, and otherwise as `{"$base64": …}`; a value kept apart, `{"$value": …}`, is not read, since a line carries its values in place.

mod board;
mod landing;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use cli::{Ruled, Rules};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use wire::Outcome;

/// The program's own rules.
pub(crate) struct Recorded;

impl Rules for Recorded {
    fn answer(&self, rule: &str, case: &Value) -> Ruled {
        RULES
            .iter()
            .find(|row| row.name == rule)
            .map_or(Ruled::NoSuchRule, |row| (row.answer)(case))
    }
}

/// A rule, by the name that a case gives it.
struct Rule {
    /// The rule's name.
    name: &'static str,
    /// Reads a case's values, asks the rule, and writes its answer.
    answer: fn(&Value) -> Ruled,
}

/// Every rule that a case may name.
const RULES: &[Rule] = &[
    Rule {
        name: "board.agent_move",
        answer: board::agent_move,
    },
    Rule {
        name: "board.agent_moves",
        answer: board::agent_moves,
    },
    Rule {
        name: "board.citable",
        answer: board::citable,
    },
    Rule {
        name: "board.citation",
        answer: board::citation,
    },
    Rule {
        name: "board.engineer_for",
        answer: board::engineer_for,
    },
    Rule {
        name: "board.reassignee",
        answer: board::reassignee,
    },
    Rule {
        name: "diffs.patch_ids",
        answer: patch_ids,
    },
    Rule {
        name: "landing.cards",
        answer: landing::cards,
    },
    Rule {
        name: "landing.flaws",
        answer: landing::flaws,
    },
    Rule {
        name: "landing.statuses",
        answer: landing::statuses,
    },
    Rule {
        name: "landing.verdict",
        answer: landing::verdict,
    },
];

/// A diff's patch ids, written as a case writes them: both ids under the type's name, or null where the diff has none.
fn patch_ids(case: &Value) -> Ruled {
    ruled(bytes(case, "diff").map(|diff| {
        diffs::patch_ids(&diff).map_or(Value::Null, |ids| {
            json!({
                "$type": "PatchIds",
                "stable": ids.stable.to_string(),
                "verbatim": ids.verbatim.to_string(),
            })
        })
    }))
}

/// Reads the argument `name` of `case` as bytes: its text, or what its `$base64` holds.
fn bytes(case: &Value, name: &str) -> Result<Vec<u8>, String> {
    let Some(args) = case.get("args").and_then(Value::as_object) else {
        return Err("gives `args` as no object.".to_owned());
    };
    let Some(value) = args.get(name) else {
        return Err(format!("gives no argument `{name}`."));
    };
    if let Some(text) = value.as_str() {
        return Ok(text.as_bytes().to_vec());
    }
    let Some(only) = value.as_object().filter(|object| object.len() == 1) else {
        return Err(format!("gives `{name}` as neither text nor bytes."));
    };
    if only.contains_key("$value") {
        return Err(format!(
            "holds `{name}` by reference, where a line carries every value in place."
        ));
    }
    let Some(encoded) = only.get("$base64").and_then(Value::as_str) else {
        return Err(format!("gives `{name}` as neither text nor bytes."));
    };
    STANDARD
        .decode(encoded)
        .map_err(|_| format!("gives `{name}` as base64 that does not decode."))
}

/// Reads a case's arguments into `T`, and answers with what `rule` makes of them.
fn answer<T: DeserializeOwned>(case: &Value, rule: impl FnOnce(T) -> Value) -> Ruled {
    ruled(args(case).map(rule))
}

/// Returns what a case answers of `answer`: what its rule made of its values, as its outcome; or why the rule cannot read them, as unreadable. It is the one place where a rule's answer becomes a case's.
fn ruled(answer: Result<Value, String>) -> Ruled {
    match answer {
        Ok(answer) => Ruled::Outcome(Outcome::Ok(answer)),
        Err(why) => Ruled::Unreadable(why),
    }
}

/// Reads a case's arguments into `T`, or says why the rule cannot read them.
fn args<T: DeserializeOwned>(case: &Value) -> Result<T, String> {
    let Some(args) = case.get("args") else {
        return Err("gives no `args`.".to_owned());
    };
    serde_json::from_value::<T>(args.clone())
        .map_err(|error| format!("gives `args` that the rule cannot read: {error}."))
}
