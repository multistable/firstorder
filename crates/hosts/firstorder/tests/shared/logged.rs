// SPDX-License-Identifier: Apache-2.0
//! A log line as the program's own tests read it, and the engine's log line of a failure as they expect it: written once here and reached by the unit tests of its logger and by the built program's.

use serde_json::{Value, json};
use wire::board::CardId;

/// The target of the engine's log lines: the module of the program that writes them, whose path opens with the program's package's name.
pub(crate) const ENGINE: &str = concat!(env!("CARGO_PKG_NAME"), "::logging::engine");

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

/// Returns the engine's log line of a failure, as [`logged`] reads it: at `warn`, of the event (of a log line) `event` that failed, of `card` where it names one, with `code`.
pub(crate) fn engine(event: &str, card: Option<CardId>, code: &str) -> Value {
    let mut line = json!({"level": "WARN", "event": event, "outcome": "failed"});
    if let Some(card) = card {
        line["card"] = json!(card.to_string());
    }
    line["code"] = json!(code);
    line["target"] = json!(ENGINE);
    line
}
