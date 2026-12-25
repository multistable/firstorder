// SPDX-License-Identifier: Apache-2.0
//! A project's plan, judged by the board: at hand-in, every problem at once in one refusal, of the plan alone and beside its project's facts; at its acceptance; at each cut; and what is derived of its pieces and milestones.

#[cfg(test)]
mod accept;
#[cfg(test)]
mod beside;
#[cfg(test)]
mod cut;
#[cfg(test)]
mod hand_in;
#[cfg(test)]
mod milestones;
#[cfg(test)]
mod states;

use std::collections::{BTreeMap, BTreeSet};

use firstorder_board_domain::{CutPiece, PlanGiven, judge_hand_in};
use serde_json::{Value, json};
use wire::board::plan::{Dollars, Id, Plan};
use wire::board::{CheckState, Role};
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

/// Returns what the tests' project gives beside its plan: its board takes the type `change`; Ada is its owner and a person of the organisation, as is the person numbered 4; its card holds seven asks; the ceiling of a budget is 1000 US dollars; it holds no plan yet; nothing is cut, no milestone has a check, no revision dropped an id, and no tag is declared.
pub(crate) fn given() -> PlanGiven {
    PlanGiven {
        newest: None,
        cut: BTreeMap::new(),
        milestones: BTreeMap::new(),
        dropped_ids: BTreeSet::new(),
        dropped_criteria: BTreeSet::new(),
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

/// Returns every piece of the plan `text`, cut, with its card in the role `role`, by its id, closed where that role is done or dropped: the card of the piece at the place `n` of the plan, from 0, is the card numbered 100 + `n`.
pub(crate) fn cut_as(text: &str, role: Role) -> BTreeMap<Id, CutPiece> {
    plan(text)
        .piece
        .into_iter()
        .enumerate()
        .map(|(place, piece)| {
            let cut = CutPiece {
                piece,
                card: id(100 + u128::try_from(place).unwrap()),
                role: Open::Known(role),
                closed: closes(&Open::Known(role)),
            };
            (cut.piece.id.clone(), cut)
        })
        .collect()
}

/// Returns whether a card in `role` is closed, as this program closes one: in done or dropped; and not in any other role, nor in one that it does not know.
pub(crate) const fn closes(role: &Open<Role>) -> bool {
    match role {
        Open::Known(Role::Done | Role::Dropped) => true,
        Open::Known(
            Role::Intake
            | Role::WaitingForYes
            | Role::WaitingToStart
            | Role::Working
            | Role::NeedsPerson
            | Role::AwaitingSignoff
            | Role::Landing,
        )
        | Open::Unknown(_) => false,
    }
}

/// Returns the piece `piece` of the plan `text`, cut, with its card in the role `role`, as [`cut_as`] cuts it, by its id.
pub(crate) fn cut_one(text: &str, piece: &str, role: Role) -> BTreeMap<Id, CutPiece> {
    let mut cut = cut_as(text, role);
    cut.retain(|id, _| id.as_str() == piece);
    cut
}

/// Returns the state of each milestone's check that `states` names, by the milestone's id.
pub(crate) fn checks(states: &[(&str, CheckState)]) -> BTreeMap<Id, Open<CheckState>> {
    states
        .iter()
        .map(|(milestone, state)| (milestone.parse().unwrap(), Open::Known(*state)))
        .collect()
}

/// Returns the plan that `text` writes in TOML.
pub(crate) fn plan(text: &str) -> Plan {
    Plan::from_toml(text).unwrap()
}

/// Returns the one refusal of the plan `text`, handed in beside `given`, as it is written; null where the plan may be handed in.
pub(crate) fn refused(text: &str, given: &PlanGiven) -> Value {
    serde_json::to_value(judge_hand_in(&plan(text), given)).unwrap()
}

/// Returns each problem of the plan `text`, handed in beside `given`, as its refusal's `details` hold it: its code and the JSON pointer that it is said of; none where the plan may be handed in.
pub(crate) fn problems(text: &str, given: &PlanGiven) -> Vec<(String, String)> {
    each(&refused(text, given), |problem| {
        problem["pointer"].as_str().unwrap().to_owned()
    })
}

/// Returns each problem that `refused`, a refusal as it is written, holds in its `details`, as its code beside what `beside` reads of it; none where it is null.
pub(crate) fn each<T>(refused: &Value, beside: impl Fn(&Value) -> T) -> Vec<(String, T)> {
    refused["details"]["problems"]
        .as_array()
        .map_or_else(Vec::new, |problems| {
            problems
                .iter()
                .map(|problem| {
                    (
                        problem["code"].as_str().unwrap().to_owned(),
                        beside(problem),
                    )
                })
                .collect()
        })
}

/// Returns `refusal` as it is written.
pub(crate) fn written(refusal: &Refusal) -> Value {
    serde_json::to_value(refusal).unwrap()
}

/// Returns the pair of `code` and `pointer`, as [`problems`] gives each.
pub(crate) fn said(code: &str, pointer: &str) -> (String, String) {
    (code.to_owned(), pointer.to_owned())
}
