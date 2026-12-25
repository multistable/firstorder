// SPDX-License-Identifier: Apache-2.0
//! The state (of a piece), and whether a criterion is met: each derived from a project's plan and from what is known of its cut pieces' cards, and never kept, so that no one marks a piece's work done by writing it down.

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;

use wire::Open;
use wire::board::plan::{Id, Plan};
use wire::board::{CheckState, Role};

use crate::plan::{CutPiece, passed};

/// The state (of a piece): where a piece of a project stands, derived from the project's plan and from its card, and never kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PieceState {
    /// The plan holds it, it is not cut, and it has no brief, or one of spaces alone: it is not cut until it has one.
    Coarse,
    /// The plan holds it with a brief, it is not cut, and a piece that it needs has not landed or a milestone that it needs has not passed.
    Waiting,
    /// The plan holds it with a brief, it is not cut, every piece that it needs has landed, and every milestone that it needs has passed: it may be cut.
    Ready,
    /// It is cut, and its card is open, in no role (of a column) that closes it, or in one that this program does not know.
    Cut,
    /// Its card closed in done: its work merged, was done to data, or was answered. A landed piece is never in the state dropped, though its id is dropped (of an id) once a later revision no longer lists it.
    Landed,
    /// Its card closed without landing, in the role dropped or in a way that this program does not know, which is not known to be a landing; and the plan still holds it. Narrower than a card's close, since a piece whose card closes in done is landed.
    Closed,
    /// The plan does not hold it, and it was never cut, or its card closed without landing, in the role dropped or in a way that this program does not know.
    Dropped,
}

/// Returns the state of the piece `id`, which a revision of a project's plan held, beside `plan`, the newest revision that was accepted; `cut`, the project's pieces cut already; and `milestones`, the state of its milestones' checks.
///
/// A cut piece, whose card is made, whatever has become of the card since, takes its state from its card: landed where the card is in done; the state closed where it is in the role dropped, or closed in another role, as a way of closing that this program does not know leaves it, and the plan holds the piece; the state dropped where it is so and the plan does not; and else, its card open, the state cut. A piece that is not cut is in the state dropped where the plan does not hold it, coarse where it has no brief, waiting where a piece that it needs has not landed or a milestone that it needs has not passed, and else ready.
#[must_use]
pub fn piece_state(
    id: &Id,
    plan: &Plan,
    cut: &BTreeMap<Id, CutPiece>,
    milestones: &BTreeMap<Id, Open<CheckState>>,
) -> PieceState {
    let held = plan.piece.iter().find(|piece| piece.id == *id);
    if let Some(card) = cut.get(id) {
        let ended = if held.is_some() {
            PieceState::Closed
        } else {
            PieceState::Dropped
        };
        return match &card.role {
            Open::Known(Role::Done) => PieceState::Landed,
            Open::Known(Role::Dropped) => ended,
            Open::Known(
                Role::Intake
                | Role::WaitingForYes
                | Role::WaitingToStart
                | Role::Working
                | Role::NeedsPerson
                | Role::AwaitingSignoff
                | Role::Landing,
            )
            | Open::Unknown(_) => {
                if card.closed {
                    ended
                } else {
                    PieceState::Cut
                }
            }
        };
    }
    let Some(piece) = held else {
        return PieceState::Dropped;
    };
    if piece
        .brief
        .as_deref()
        .is_none_or(|brief| brief.trim().is_empty())
    {
        return PieceState::Coarse;
    }
    let needs_met = piece
        .needs
        .iter()
        .all(|needed| landed(needed, cut) || passed(needed, milestones));
    if needs_met {
        PieceState::Ready
    } else {
        PieceState::Waiting
    }
}

/// Returns whether the criterion numbered `number` is met, beside `plan`, the newest revision that was accepted; `cut`, the project's pieces cut already; and `milestones`, the state of its milestones' checks: a piece proves it or a milestone asks for it, every piece that proves it has landed, and every milestone that asks for it has passed.
///
/// The pieces that prove it are those of the plan that name it in `proves`, and the landed pieces that named it as they were cut, since a revision no longer lists what has landed; a piece that the plan no longer holds and that has not landed proves nothing. The milestones that ask for it are those of the plan that name it in `criteria`. A criterion that no piece proves and no milestone asks for is not met, since nothing shows it.
#[must_use]
pub fn met(
    number: NonZeroU32,
    plan: &Plan,
    cut: &BTreeMap<Id, CutPiece>,
    milestones: &BTreeMap<Id, Open<CheckState>>,
) -> bool {
    let held = plan
        .piece
        .iter()
        .filter(|piece| piece.proves.contains(&number))
        .map(|piece| &piece.id);
    let landed_before = cut
        .iter()
        .filter(|(id, card)| card.piece.proves.contains(&number) && landed(id, cut))
        .map(|(id, _)| id);
    let proving: BTreeSet<&Id> = held.chain(landed_before).collect();
    let asking: Vec<&Id> = plan
        .milestone
        .iter()
        .filter(|milestone| milestone.criteria.contains(&number))
        .map(|milestone| &milestone.id)
        .collect();
    (!proving.is_empty() || !asking.is_empty())
        && proving.iter().all(|id| landed(id, cut))
        && asking.iter().all(|id| passed(id, milestones))
}

/// Returns whether the piece `id` has landed: it is cut, and its card is in done.
pub(super) fn landed(id: &Id, cut: &BTreeMap<Id, CutPiece>) -> bool {
    cut.get(id)
        .is_some_and(|card| card.role == Open::Known(Role::Done))
}
