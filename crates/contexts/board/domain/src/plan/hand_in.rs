// SPDX-License-Identifier: Apache-2.0
//! The judging of a plan at hand-in: every problem at once, each a refusal of its own code at the value that it is said of, so that a dry run answers them all.

use std::collections::BTreeSet;
use std::num::NonZeroU32;

use wire::board::plan::{Id, Plan};
use wire::{Code, Refusal};

use crate::plan::{PieceOrMilestone, PlanGiven, at, beside, circles, listed, passed};

/// Returns every problem of `plan`, handed in beside what `given` says of its project; none where it may be handed in.
///
/// The problems come in this order: a plan not written against its project's newest revision, no aim, nothing said of what keeps the work from users, no criterion, a budget above the ceiling of a budget; each decision's ask, and each ask that it reverses, that the project's card does not hold; each criterion's number and each id of a piece or a milestone that the plan names a second time; each id of a piece or a milestone that an earlier revision dropped; each criterion's number that an earlier revision dropped; each piece's, in its order: a change to it where it is cut already, no proof, a criterion that it proves and the plan does not hold, an id that it needs and that names nothing, and, where it is not cut already, a type that its board does not take and each tag that its card could not be created with; each milestone's, in its order: an id that it follows and that is no piece, a criterion that it asks for and the plan does not hold, a signer who is no person of the organisation; then each circle, in the order of its first member.
#[must_use]
pub fn judge_hand_in(plan: &Plan, given: &PlanGiven) -> Vec<Refusal> {
    let mut found: Vec<Refusal> = beside::stale(plan, given).into_iter().collect();
    if plan.aim.trim().is_empty() {
        found.push(at(
            Code::PlanWithoutAim,
            "The plan says no aim: write in `aim` what will be true when its project is done.",
            &["aim"],
        ));
    }
    if plan.behind.trim().is_empty() {
        found.push(at(
            Code::PlanWithoutBehind,
            "The plan says nothing of what keeps unfinished work from users: write it in `behind`, as a flag, a place that nobody is sent to, or that it has no users yet.",
            &["behind"],
        ));
    }
    if plan.criterion.is_empty() {
        found.push(at(
            Code::PlanWithoutProof,
            "The plan names no criterion: give it one at least, under `criterion`, with what will be proven and how it will be known.",
            &["criterion"],
        ));
    }
    found.extend(beside::budget(plan, given));
    found.extend(beside::decisions(plan, given));
    found.extend(twice(plan));
    found.extend(beside::reused(plan, given));
    found.extend(beside::renumbered(plan, given));
    found.extend(pieces(plan, given));
    found.extend(milestones(plan, given));
    found.extend(circles(plan).iter().map(|circle| circled(plan, circle)));
    found
}

/// Returns a `plan_shape` for each criterion's number, and each id of a piece or a milestone, that the plan names after naming it once, at the later one.
fn twice(plan: &Plan) -> Vec<Refusal> {
    let mut found = Vec::new();
    let mut numbers: BTreeSet<NonZeroU32> = BTreeSet::new();
    for (index, criterion) in plan.criterion.iter().enumerate() {
        if !numbers.insert(criterion.number) {
            found.push(at(
                Code::PlanShape,
                &format!(
                    "The criterion {} is named twice: give each criterion a number of its own.",
                    criterion.number
                ),
                &["criterion", &index.to_string(), "number"],
            ));
        }
    }
    let mut ids: BTreeSet<&Id> = BTreeSet::new();
    for (node, id) in listed(plan) {
        let (list, index) = node.in_plan();
        if !ids.insert(id) {
            found.push(at(
                Code::PlanShape,
                &format!("The id `{id}` is named twice: give each piece and each milestone an id of its own."),
                &[list, &index.to_string(), "id"],
            ));
        }
    }
    found
}

/// Returns the problems of each piece of `plan`, in its order: a change to it where it is cut already, `piece_already_cut`; that it neither proves a criterion nor says when it is done, in words that are more than spaces, `piece_without_proof`; each criterion that it proves and the plan does not hold, `criterion_unknown`; each id that it needs and that is no piece and no milestone of the plan, nor a piece of `given` that is cut or a milestone that has passed, `piece_needs_unknown`; and, where it is not cut already, a type that its board does not take, `type_unknown`, and each tag that its card could not be created with, by the refusal that a create would give it.
fn pieces(plan: &Plan, given: &PlanGiven) -> Vec<Refusal> {
    let mut found = Vec::new();
    for (index, piece) in plan.piece.iter().enumerate() {
        let position = index.to_string();
        found.extend(beside::changed(piece, index, given));
        if piece.proves.is_empty()
            && piece
                .done_when
                .as_deref()
                .is_none_or(|said| said.trim().is_empty())
        {
            found.push(at(
                Code::PieceWithoutProof,
                &format!("The piece `{}` neither proves a criterion nor says when it is done: give it `proves` or `done_when`.", piece.id),
                &["piece", &position],
            ));
        }
        for (step, number) in piece.proves.iter().enumerate() {
            if !holds_criterion(plan, *number) {
                found.push(at(
                    Code::CriterionUnknown,
                    &format!("The piece `{}` proves the criterion {number}, which the plan does not hold: name one of its criteria.", piece.id),
                    &["piece", &position, "proves", &step.to_string()],
                ));
            }
        }
        for (step, needed) in piece.needs.iter().enumerate() {
            let known = holds_piece(plan, needed)
                || plan
                    .milestone
                    .iter()
                    .any(|milestone| milestone.id == *needed)
                || given.cut.contains_key(needed)
                || passed(needed, &given.milestones);
            if !known {
                found.push(at(
                    Code::PieceNeedsUnknown,
                    &format!("The piece `{}` needs `{needed}`, which is no piece and no milestone of the plan, nor a piece already cut or a milestone already passed: name one of those.", piece.id),
                    &["piece", &position, "needs", &step.to_string()],
                ));
            }
        }
        found.extend(beside::card_of(piece, index, given));
    }
    found
}

/// Returns the problems of each milestone of `plan`, in its order: each id that it follows and that is no piece of the plan nor a piece of `given` that is cut, `milestone_follows_unknown`; each criterion that it asks for and the plan does not hold, `criterion_unknown`; and a signer who is no person of the organisation, or the owner of a project with none, `signer_unknown`.
fn milestones(plan: &Plan, given: &PlanGiven) -> Vec<Refusal> {
    let mut found = Vec::new();
    for (index, milestone) in plan.milestone.iter().enumerate() {
        let position = index.to_string();
        for (step, followed) in milestone.after.iter().enumerate() {
            if !holds_piece(plan, followed) && !given.cut.contains_key(followed) {
                found.push(at(
                    Code::MilestoneFollowsUnknown,
                    &format!("The milestone `{}` follows `{followed}`, which is no piece of the plan, nor a piece already cut: name a piece.", milestone.id),
                    &["milestone", &position, "after", &step.to_string()],
                ));
            }
        }
        for (step, number) in milestone.criteria.iter().enumerate() {
            if !holds_criterion(plan, *number) {
                found.push(at(
                    Code::CriterionUnknown,
                    &format!("The milestone `{}` asks for the criterion {number}, which the plan does not hold: name one of its criteria.", milestone.id),
                    &["milestone", &position, "criteria", &step.to_string()],
                ));
            }
        }
        found.extend(beside::signer(milestone, index, given));
    }
    found
}

/// Returns whether `plan` holds a criterion numbered `number`.
fn holds_criterion(plan: &Plan, number: NonZeroU32) -> bool {
    plan.criterion
        .iter()
        .any(|criterion| criterion.number == number)
}

/// Returns whether `plan` holds a piece of the id `id`.
fn holds_piece(plan: &Plan, id: &Id) -> bool {
    plan.piece.iter().any(|piece| piece.id == *id)
}

/// Returns the `piece_cycle` of `circle`, a circle of `plan`, at its first member's needs.
fn circled(plan: &Plan, circle: &[PieceOrMilestone]) -> Refusal {
    let named: Vec<String> = circle
        .iter()
        .map(|member| match member {
            PieceOrMilestone::Piece(index) => plan
                .piece
                .get(*index)
                .map_or_else(String::new, |piece| format!("the piece `{}`", piece.id)),
            PieceOrMilestone::Milestone(index) => plan
                .milestone
                .get(*index)
                .map_or_else(String::new, |milestone| {
                    format!("the milestone `{}`", milestone.id)
                }),
        })
        .collect();
    let message = match named.split_last() {
        Some((only, [])) => format!(
            "{} needs itself, so it is never cut: drop it from what it needs.",
            capital(only)
        ),
        Some((last, before)) => format!(
            "{} and {last} need one another in a circle, so none of them is ever cut: drop one of their needs.",
            capital(&before.join(", "))
        ),
        None => String::new(),
    };
    let (list, index, field) = match circle.first() {
        Some(PieceOrMilestone::Milestone(index)) => ("milestone", *index, "after"),
        Some(PieceOrMilestone::Piece(index)) => ("piece", *index, "needs"),
        None => ("piece", 0, "needs"),
    };
    at(
        Code::PieceCycle,
        &message,
        &[list, &index.to_string(), field],
    )
}

/// Returns `text` with its first letter a capital.
fn capital(text: &str) -> String {
    let mut letters = text.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(letters).collect()
    })
}
