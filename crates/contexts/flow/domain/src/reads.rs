// SPDX-License-Identifier: Apache-2.0
//! When a card's pulls are read again: which links are due a read, by what the run holds of each one's pull, and when the card is next due for its read, from what the beat read of it.

use wire::Time;
use wire::board::LinkId;
use wire::landing::PullState;

use crate::run::Run;

/// The floor (of a card's reads), in minutes: the longest that a card with a pull not yet merged waits for its next read once a read reached every link of it, so that a pull that changes with no line of the card's is found within it.
pub const READ_EVERY_MINUTES: u32 = 15;

/// Returns whether the pull that `link` ties to the card of `run` is due a read: where the run holds no state of it, or holds it open or closed, since a closed pull may be opened again; a merged pull is final, and never read again.
#[must_use]
pub fn due_a_read(run: &Run, link: &LinkId) -> bool {
    match run.pulls.get(link) {
        None | Some(PullState::Open | PullState::Closed) => true,
        Some(PullState::Merged { commit: _ }) => false,
    }
}

/// What the unit that advances a card finds of the reading that followed its look (at a card), judged against the links that it finds due a read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Looked {
    /// The reading reached every link that the unit finds due a read.
    Reached,
    /// The reading did not reach a link that the unit finds due a read, as one added since the beat looked.
    Short,
    /// The forge itself failed the reading, and named `until` as when it takes questions again, where it named a time.
    Failed {
        /// When the forge said that it takes questions again, where it said.
        named: Option<Time>,
    },
    /// The card was not read: it may be read at `until`, the end of the forge's rest, or at once, where none.
    Unread {
        /// When the card may be read.
        until: Option<Time>,
    },
}

/// Returns when a card that holds a link due a read is next due for it, as `looked` says, at the unit's time `at`: the floor (of a card's reads), [`READ_EVERY_MINUTES`] after `at`, where the read reached every link; at once where it fell short; the later of that floor and the time that the forge named where it failed the reading, so that a pull that the forge cannot answer is not asked first after every rest; and when the card may be read where it was not read.
#[must_use]
pub fn next_read(looked: Looked, at: Time) -> Time {
    let floor = at.plus_seconds(READ_EVERY_MINUTES * 60);
    match looked {
        Looked::Reached => floor,
        Looked::Short => at,
        Looked::Failed { named } => named.map_or(floor, |named| named.max(floor)),
        Looked::Unread { until } => until.unwrap_or(at),
    }
}
