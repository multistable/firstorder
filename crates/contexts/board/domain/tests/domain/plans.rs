// SPDX-License-Identifier: Apache-2.0
//! A project's plan, judged by the board: at hand-in, every problem at once.

#[cfg(test)]
mod hand_in;

use firstorder_board_domain::{PlanGiven, judge_hand_in};
use serde_json::Value;
use wire::Refusal;
use wire::board::plan::Plan;

/// The least that a plan must say, in TOML, to which a test adds what earns its refusal: an aim, what keeps the work from users, and one criterion.
pub(crate) const LEAST: &str = r#"
v = 2
aim = "The log can be exported."
behind = "nothing: it has no users yet"
[[criterion]]
id = 1
says = "An exported log reads back."
oracle = "cases"
"#;

/// Returns the plan that `text` writes in TOML.
pub(crate) fn plan(text: &str) -> Plan {
    Plan::from_toml(text).unwrap()
}

/// Returns each problem of the plan `text`, handed in beside `given`, as its code and the JSON pointer that it is said of.
pub(crate) fn problems(text: &str, given: &PlanGiven) -> Vec<(String, String)> {
    judge_hand_in(&plan(text), given)
        .iter()
        .map(written)
        .map(|written| {
            (
                written["code"].as_str().unwrap().to_owned(),
                written["details"]["pointer"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

/// Returns `refusal` as it is written.
pub(crate) fn written(refusal: &Refusal) -> Value {
    serde_json::to_value(refusal).unwrap()
}

/// Returns the pair of `code` and `pointer`, as [`problems`] gives each.
pub(crate) fn said(code: &str, pointer: &str) -> (String, String) {
    (code.to_owned(), pointer.to_owned())
}
