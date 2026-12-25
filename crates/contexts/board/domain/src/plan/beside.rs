// SPDX-License-Identifier: Apache-2.0
//! What a plan handed in is judged by beside its project's facts, which the plan does not hold: the newest revision of its plan, the ceiling of a budget, the project's card's asks, the ids and the criteria's numbers that earlier revisions dropped, the pieces cut already, the board's types, the declared tags and the organisation's people.

use wire::board::TagName;
use wire::board::plan::{Milestone, Piece, Plan, Signer};
use wire::{Code, Refusal};

use crate::decide::{Who, may_set_by, new_tags};
use crate::plan::{PlanGiven, at, listed};

/// Returns the `stale` of a plan that was not written against its project's newest revision, at its `on`: one written against another revision, one that names none where the project holds a plan already, or one that names one where the project holds none.
pub(super) fn stale(plan: &Plan, given: &PlanGiven) -> Option<Refusal> {
    let message = match (plan.on, given.newest) {
        (Some(on), Some(newest)) if on != newest => format!(
            "The plan was written against the revision {on}, and its project's newest is the revision {newest}: read that revision, and hand the plan in again written against it, with `on = {newest}`."
        ),
        (None, Some(newest)) => format!(
            "The plan names no revision that it was written against, and its project holds the revision {newest} already: read that revision, and hand the plan in again written against it, with `on = {newest}`."
        ),
        (Some(on), None) => format!(
            "The plan was written against the revision {on}, and its project holds no plan yet: hand in its first plan without `on`."
        ),
        (Some(_), Some(_)) | (None, None) => return None,
    };
    Some(at(Code::Stale, &message, &["on"]))
}

/// Returns the `budget_over_ceiling` of a plan whose budget is above the ceiling of a budget, at its budget.
pub(super) fn budget(plan: &Plan, given: &PlanGiven) -> Option<Refusal> {
    let (budget, ceiling) = plan.budget.zip(given.ceiling)?;
    (budget > ceiling).then(|| {
        at(
            Code::BudgetOverCeiling,
            &format!(
                "The plan's budget is {budget} US dollars, above the ceiling of a budget, {ceiling} US dollars: give it {ceiling} at most."
            ),
            &["budget"],
        )
    })
}

/// Returns a `decision_unknown` for each decision (of a plan) that names an ask that the project's card does not hold, at its ask, and for each ask that it reverses and the card does not hold, at that number, in the plan's order.
pub(super) fn decisions(plan: &Plan, given: &PlanGiven) -> Vec<Refusal> {
    let holds = |number: u32| number <= given.asks;
    let held = match given.asks {
        0 => "holds no ask".to_owned(),
        1 => "holds one ask".to_owned(),
        asks => format!("holds {asks} asks"),
    };
    let mut found = Vec::new();
    for (index, decision) in plan.decision.iter().enumerate() {
        let place = index.to_string();
        if !holds(decision.ask.get()) {
            found.push(at(
                Code::DecisionUnknown,
                &format!(
                    "The decision names the ask {}, and the project's card {held}: name an ask of the card by its number, from 1.",
                    decision.ask
                ),
                &["decision", &place, "ask"],
            ));
        }
        for (step, reversed) in decision.reverses.iter().enumerate() {
            if !holds(reversed.get()) {
                found.push(at(
                    Code::DecisionUnknown,
                    &format!(
                        "The decision on the ask {} reverses the ask {reversed}, and the project's card {held}: name an ask of the card by its number, from 1.",
                        decision.ask
                    ),
                    &["decision", &place, "reverses", &step.to_string()],
                ));
            }
        }
    }
    found
}

/// Returns a `piece_id_reused` for each piece and each milestone, in that order, whose id an earlier revision dropped, at its id.
pub(super) fn reused(plan: &Plan, given: &PlanGiven) -> Vec<Refusal> {
    listed(plan)
        .filter(|(_, id)| given.dropped.contains(*id))
        .map(|(node, id)| {
            let (list, index) = node.in_plan();
            at(
                Code::PieceIdReused,
                &format!(
                    "The id `{id}` was dropped by an earlier revision of the plan, and an id is never taken again: give the {list} an id of its own."
                ),
                &[list, &index.to_string(), "id"],
            )
        })
        .collect()
}

/// Returns a `criterion_number_reused` for each criterion, in the plan's order, whose number an earlier revision dropped, at its number.
pub(super) fn renumbered(plan: &Plan, given: &PlanGiven) -> Vec<Refusal> {
    plan.criterion
        .iter()
        .enumerate()
        .filter(|(_, criterion)| given.dropped_criteria.contains(&criterion.number))
        .map(|(index, criterion)| {
            at(
                Code::CriterionNumberReused,
                &format!(
                    "The criterion number {} was dropped by an earlier revision of the plan, and a criterion's number is never given again: give the criterion a number of its own.",
                    criterion.number
                ),
                &["criterion", &index.to_string(), "number"],
            )
        })
        .collect()
}

/// Returns the `piece_already_cut` of a piece, at `index` of the plan, that is cut already and that the plan changes from how it was cut.
pub(super) fn changed(piece: &Piece, index: usize, given: &PlanGiven) -> Option<Refusal> {
    let cut = given.cut.get(&piece.id)?;
    (cut.piece != *piece).then(|| {
        at(
            Code::PieceAlreadyCut,
            &format!(
                "The piece `{}` is cut already, and its card's brief speaks for it now: carry it as it was cut, or drop it.",
                piece.id
            ),
            &["piece", &index.to_string()],
        )
    })
}

/// Returns the problems of what the card of a piece, at `index` of the plan, would be created with: a type that its board does not take, `type_unknown`, at its type; then each of its tags that its card could not be created with, judged as an engineer's, since an engineer accepts the plan, at that tag. A piece that is cut already has none: its card was made, and its brief speaks for it, so it may be carried as it was though the board's types or the declared tags changed since; a change to it is `piece_already_cut`.
pub(super) fn card_of(piece: &Piece, index: usize, given: &PlanGiven) -> Vec<Refusal> {
    if given.cut.contains_key(&piece.id) {
        return Vec::new();
    }
    let place = index.to_string();
    let mut found = Vec::new();
    if !given.board.types.contains_key(&piece.r#type) {
        let taken: Vec<String> = given
            .board
            .types
            .keys()
            .map(|card_type| format!("`{card_type}`"))
            .collect();
        let fix = if taken.is_empty() {
            "its board takes no type yet, so give the board one first".to_owned()
        } else {
            format!("give it one of {}", taken.join(", "))
        };
        found.push(at(
            Code::TypeUnknown,
            &format!(
                "The piece `{}` is of the type `{}`, which its board does not take: {fix}.",
                piece.id, piece.r#type
            ),
            &["piece", &place, "type"],
        ));
    }
    let judged = new_tags(&piece.tags, &given.tags, |name: &TagName, declared| {
        may_set_by(name, declared, Who::Engineer, |_| false)
    });
    for (step, refused) in judged.iter().enumerate() {
        if let Some(refused) = refused {
            found.push(at(
                refused.code(),
                refused.sentence(),
                &["piece", &place, "tags", &step.to_string()],
            ));
        }
    }
    found
}

/// Returns the `signer_unknown` of a milestone, at `index` of the plan, whose signer is no person of the organisation, or is the project's owner where the project has none, at its signer.
pub(super) fn signer(milestone: &Milestone, index: usize, given: &PlanGiven) -> Option<Refusal> {
    let message = match &milestone.signs {
        Signer::Owner if given.owner.is_some() => return None,
        Signer::Owner => format!(
            "The milestone `{}` is signed by the project's owner, and the project has none: name in `signs` a person of the organisation, by their id, or give the project an owner first.",
            milestone.id
        ),
        Signer::Person(actor) if given.people.contains(actor) => return None,
        Signer::Person(actor) => format!(
            "The milestone `{}` is signed by `{actor}`, who is no person of the organisation: name one by their id, or `owner`.",
            milestone.id
        ),
    };
    Some(at(
        Code::SignerUnknown,
        &message,
        &["milestone", &index.to_string(), "signs"],
    ))
}
