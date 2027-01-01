// SPDX-License-Identifier: Apache-2.0
//! When a card's pulls are read again: which links are due a read, by what the run holds of each one's pull, and when the effect that reads them is due again, from what its try read.

use wire::Time;
use wire::board::LinkId;
use wire::landing::PullState;

use super::KeptEffect;
use crate::run::Run;

/// The floor (of a card's reads), in minutes: the longest that a card with a pull not yet merged waits for its next read once a read reached every link of it, so that a pull that changes with no line of the card's is found within it.
pub const READ_EVERY_MINUTES: u32 = 15;

/// How long deliveries (of the forge) gather, in seconds, before the reading that they bring forward: a delivery that is taken makes a card's reading due this long after it, and one that is taken meanwhile changes nothing, so that however many a pull's move sends, and however many whoever writes on the pull sends besides, a card costs one reading in that time at the most.
pub const DELIVERIES_GATHER_SECONDS: u32 = 60;

/// Returns whether the pull that `link` ties to the card of `run` is due a read: where the run holds no state of it, or holds it open or closed, since a closed pull may be opened again; a merged pull is final, and never read again.
#[must_use]
pub fn due_a_read(run: &Run, link: &LinkId) -> bool {
    match run.pulls.get(link) {
        None | Some(PullState::Open | PullState::Closed) => true,
        Some(PullState::Merged { commit: _ }) => false,
    }
}

/// What the unit that settles a try of a card's reading finds of the reading, judged against the links that it finds due a read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Looked {
    /// The reading reached every link that the unit finds due a read.
    Reached,
    /// The reading did not reach a link that the unit finds due a read, as one added since the look.
    Short,
    /// The forge itself failed the reading, and rests until `rests`.
    Failed {
        /// When the rest (of the forge) ends.
        rests: Time,
    },
}

/// Settles the try of `effect`, the reading of a card that still holds a link due a read, as `looked` says at the unit's time `at`, and returns the effect with when it is due again: at the floor (of a card's reads), [`READ_EVERY_MINUTES`] after `at`, where the reading reached every link; at once where it fell short; and, where the forge itself failed it, after as long as it has been failing, never before the forge's rest ends, so that a pull that the forge cannot answer is not asked first after every rest.
#[must_use]
pub fn next_read(effect: KeptEffect, looked: Looked, at: Time) -> KeptEffect {
    match looked {
        Looked::Reached => effect.done(at.plus_seconds(READ_EVERY_MINUTES * 60)),
        Looked::Short => effect.done(at),
        Looked::Failed { rests } => effect.failed(at, rests),
    }
}
