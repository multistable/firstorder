// SPDX-License-Identifier: Apache-2.0
//! How a beat is divided among the organisations that have work: each one's portion, and the rotation, the order in which they take them.

use std::num::NonZeroU16;

use wire::access::OrganisationId;

use crate::beat::{CARDS_A_BEAT, LINES_A_BEAT};

/// What one organisation may take of a beat, its portion: the most that the engine follows, advances and hands out there. What it does not use, no other takes in that beat.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Portion {
    /// The most lines (of the log) that the engine follows.
    pub(crate) lines: NonZeroU16,
    /// The most cards that it advances.
    pub(crate) cards: NonZeroU16,
    /// The most effects that it hands out to calls, whatever their kind: its part of those that there was room for as the beat was divided, or none.
    pub(crate) calls: u16,
}

/// The order in which the organisations take their portions of a beat, and the calls that there is room for, which the loop keeps from one beat to the next: the organisations that had a portion before, and those whose portion held a call, each in the order that they last had one, the longest ago first. Empty as the engine starts, so that the first beat goes by the organisations' ids.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Rotation {
    /// The organisations that had a portion.
    portions: Vec<OrganisationId>,
    /// The organisations whose portion held a call.
    calls: Vec<OrganisationId>,
}

impl Rotation {
    /// Divides a beat among `working`, the organisations that have work, by ascending id, where there is room for `room` more calls, and returns each that has a portion in it with its portion, in the order in which the beat takes them.
    ///
    /// At most [`CARDS_A_BEAT`] have one, those that waited longest for theirs, so that where more have work, the rest come first in the next beat. Each has an equal part of the beat's lines and cards, and of those calls, rounded down. Where more have a portion than there is room for calls, those of them that waited longest for one have one each, and the others none.
    pub(crate) fn divide(
        &self,
        working: &[OrganisationId],
        room: u16,
    ) -> Vec<(OrganisationId, Portion)> {
        let taking = longest_waiting(&self.portions, working, CARDS_A_BEAT.get());
        let calling = longest_waiting(&self.calls, &taking, room);
        let among = taking.len();
        let calls = NonZeroU16::new(room).map_or(0, |room| part(room, among).get());
        taking
            .into_iter()
            .map(|organisation| {
                let portion = Portion {
                    lines: part(LINES_A_BEAT, among),
                    cards: part(CARDS_A_BEAT, among),
                    calls: if calling.contains(&organisation) {
                        calls
                    } else {
                        0
                    },
                };
                (organisation, portion)
            })
            .collect()
    }

    /// Keeps that `organisation` takes `portion` now, so that every other comes before it.
    pub(crate) fn takes(&mut self, organisation: &OrganisationId, portion: Portion) {
        to_the_end(&mut self.portions, organisation);
        if portion.calls > 0 {
            to_the_end(&mut self.calls, organisation);
        }
    }
}

/// Returns at most `most` of `among`, those that waited longest: those that `had` does not name, in the order of `among`, and then the others in the order of `had`.
fn longest_waiting(
    had: &[OrganisationId],
    among: &[OrganisationId],
    most: u16,
) -> Vec<OrganisationId> {
    let mut waiting = among.to_vec();
    waiting.sort_by_cached_key(|organisation| had.iter().position(|each| each == organisation));
    waiting.truncate(most.into());
    waiting
}

/// Moves `organisation` to the end of `had`, or puts it there.
fn to_the_end(had: &mut Vec<OrganisationId>, organisation: &OrganisationId) {
    had.retain(|each| each != organisation);
    had.push(organisation.clone());
}

/// Returns one of `among` equal parts of `whole`, rounded down, and at least 1.
fn part(whole: NonZeroU16, among: usize) -> NonZeroU16 {
    u16::try_from(among)
        .ok()
        .and_then(|among| whole.get().checked_div(among))
        .and_then(NonZeroU16::new)
        .unwrap_or(NonZeroU16::MIN)
}
