// SPDX-License-Identifier: Apache-2.0
//! A log line as the program's own tests read it, whether its target is the program's own, and the engine's log line of a failure as they expect it: written once here and reached by the unit tests of its logger and by the built program's.

use serde_json::{Value, json};
use wire::board::CardId;

/// The opening of the program's own targets, as the host's logger reads them: the program's package's name, with which the name of each crate of the workspace, and so its module path, opens. Read once here, for each test that names it.
macro_rules! opening {
    () => {
        env!("CARGO_PKG_NAME")
    };
}

/// The target of the engine's log lines: the module of the program that writes them, whose path opens with the program's own.
pub(crate) const ENGINE: &str = concat!(opening!(), "::logging::engine");

/// Returns whether the target of `line`, a log line read as JSON, is the program's own: its module path opens with the program's package's name.
pub(crate) fn ours(line: &Value) -> bool {
    line["target"]
        .as_str()
        .is_some_and(|target| target.starts_with(opening!()))
}

/// Returns the log line `line` as JSON, without its time: it fails the test where the line is no JSON object, or holds no time.
pub(crate) fn logged(line: &str) -> Value {
    let mut logged: Value =
        serde_json::from_str(line).unwrap_or_else(|_| panic!("a log line is JSON: {line}"));
    let time = logged
        .as_object_mut()
        .and_then(|fields| fields.remove("timestamp"));
    assert!(time.is_some(), "a log line holds its time: {line}");
    logged
}

/// Returns the engine's log line of a failure, as [`logged`] reads it: at `warn`, of the event (of a log line) `event` that failed, of the organisation `org` and of `card` where it names one, with `code`.
pub(crate) fn engine(event: &str, org: Option<&str>, card: Option<CardId>, code: &str) -> Value {
    let mut line = json!({"level": "WARN", "event": event, "outcome": "failed"});
    if let Some(org) = org {
        line["org"] = json!(org);
    }
    if let Some(card) = card {
        line["card"] = json!(card.to_string());
    }
    line["code"] = json!(code);
    line["target"] = json!(ENGINE);
    line
}
