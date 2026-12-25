// SPDX-License-Identifier: Apache-2.0
//! A project's plan, judged by the board: at hand-in, every problem at once, of the plan alone and beside its project's facts.

#[cfg(test)]
mod beside;
#[cfg(test)]
mod hand_in;
#[cfg(test)]
mod states;

use std::collections::{BTreeMap, BTreeSet};

use firstorder_board_domain::{CutPiece, PlanGiven, judge_hand_in};
use serde_json::{Value, json};
use wire::board::Role;
use wire::board::plan::{Dollars, Id, Plan};
use wire::policy::Board;
use wire::{Open, Refusal};

use crate::fixtures::{ada, id};

/// The least that a plan must say, in TOML, to which a test adds what earns its refusal: an aim, what keeps the work from users, and one criterion.
pub(crate) const LEAST: &str = r#"
v = 2
aim = "The log can be exported."
behind = "nothing: it has no users yet"
[[criterion]]
number = 1
says = "An exported log reads back."
oracle = "cases"
"#;

/// Returns what the tests' project gives beside its plan: its board takes the type `change`; Ada is its owner and a person of the organisation, as is the person numbered 4; its card holds seven asks; the ceiling of a budget is 1000 US dollars; it holds no plan yet; nothing is cut, nothing has passed, no revision dropped an id, and no tag is declared.
pub(crate) fn given() -> PlanGiven {
    PlanGiven {
        newest: None,
        cut: BTreeMap::new(),
        passed: BTreeSet::new(),
        dropped: BTreeSet::new(),
        owner: Some(ada()),
        people: [ada(), id(4)].into(),
        asks: 7,
        board: taking(&["change"]),
        ceiling: Dollars::new(1000),
        tags: BTreeMap::new(),
    }
}

/// Returns a board of one column that takes the types `types`, each waiting for a yes.
pub(crate) fn taking(types: &[&str]) -> Board {
    let types: BTreeMap<&str, Value> = types
        .iter()
        .map(|name| (*name, json!({"gated": true})))
        .collect();
    serde_json::from_value(json!({
        "id": "fo",
        "prefix": "FO",
        "columns": [{"name": "Inbox", "role": "intake"}],
        "types": types,
        "reopen_within_days": 14
    }))
    .unwrap()
}

/// Returns every piece of the plan `text`, cut, with its card in the role `role`, by its id.
pub(crate) fn cut_as(text: &str, role: Role) -> BTreeMap<Id, CutPiece> {
    plan(text)
        .piece
        .into_iter()
        .map(|piece| {
            let cut = CutPiece {
                piece,
                role: Open::Known(role),
            };
            (cut.piece.id.clone(), cut)
        })
        .collect()
}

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
