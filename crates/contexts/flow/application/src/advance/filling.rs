// SPDX-License-Identifier: Apache-2.0
//! A card's situation, filled from the board's reading of the card, and from the line by which its organisation is paused.

use std::collections::BTreeMap;

use board_application::{
    Acceptance, Card, Decision, Declared, Gate as BoardGate, Judging, gate, in_effect,
    platform_moves_open,
};
use flow_domain::{Decided, Gate, Situation};
use wire::board::{Seq, TagAdded, TagId};
use wire::policy::Stops;

/// Returns the situation of `card` as the board reads it under the policy in force, `judging`: its role, its holder, whether it is closed and whether its sign-off is open, the tags that hold its turns, its decision, its word on the gate, the consult that stands on it, those whose answer is held, and the platform's moves that the board offers on it; with `paused`, the line (of the log) by which its organisation is paused, where it is. None where the policy states no board of the card's.
pub(super) fn situation(card: &Card, judging: &Judging, paused: Option<Seq>) -> Option<Situation> {
    let boards = gate(card, judging)?;
    let gate = match boards {
        BoardGate::Gated => Gate::Gated,
        BoardGate::Ungated => Gate::Ungated,
        BoardGate::Untyped => Gate::Untyped,
    };
    let decided = match card.decision {
        Decision::Awaited => Decided::Awaited,
        Decision::Accepted { brief_revision: _ } => Decided::Yes,
        Decision::Declined => Decided::No,
    };
    Some(Situation {
        role: card.role.clone(),
        holder: card.holder.clone(),
        closed: card.closed.is_some(),
        signoff_open: card.signoff_open(),
        turns_held_by: turns_held_by(&card.tags, &judging.tags),
        organisation_paused: paused,
        decided,
        gate,
        consult: card.standing_consult(),
        held_answers: card.held_answers(),
        offered: platform_moves_open(card, boards),
    })
}

/// Returns the ids of the tags among `tags`, a card's, that hold its turns: each that is in effect by `declared`, the policy's declared tags, and whose hold, as the policy writes it, stops turns. They come in the order of their ids.
pub(super) fn turns_held_by(
    tags: &BTreeMap<TagId, TagAdded>,
    declared: &BTreeMap<TagId, Declared>,
) -> Vec<TagId> {
    in_effect(tags.values(), declared)
        .filter(|(_, declared)| stops_turns(declared))
        .map(|(tag, _)| tag.clone())
        .collect()
}

/// Returns the ids of the tags among `declared`, the policy's, whose hold stops the turns of a card that they are in effect on, in the order of their ids.
pub(super) fn turns_stopped_by(declared: &BTreeMap<TagId, Declared>) -> Vec<TagId> {
    declared
        .iter()
        .filter(|(_, declared)| stops_turns(declared))
        .map(|(tag, _)| tag.clone())
        .collect()
}

/// Returns the ids of the tags among `declared`, the policy's, that say that nobody accepts a card that they are in effect on, in the order of their ids.
pub(super) fn barring_the_yes(declared: &BTreeMap<TagId, Declared>) -> Vec<TagId> {
    declared
        .iter()
        .filter(|(_, declared)| bars_the_yes(declared))
        .map(|(tag, _)| tag.clone())
        .collect()
}

/// Returns whether a tag that is declared as `declared` says that nobody accepts its card.
pub(super) fn bars_the_yes(declared: &Declared) -> bool {
    declared.acceptance == Some(Acceptance::Nobody)
}

/// Returns whether the hold of a tag that is declared as `declared` stops turns.
fn stops_turns(declared: &Declared) -> bool {
    declared.hold.is_some_and(|hold| hold.what == Stops::Turns)
}
