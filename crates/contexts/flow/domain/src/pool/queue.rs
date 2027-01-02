// SPDX-License-Identifier: Apache-2.0
//! The order in which the offers (of an attempt) that wait for a pool go: what a claim is to lock first, by each card's priority and by how long its turn has waited.

use wire::Time;
use wire::board::Priority;
use wire::flow::AttemptRef;

/// The priority of a card whose offer goes first, whatever the others have waited.
const GOES_FIRST: u8 = 1;

/// The number that a card on which no one has said a priority counts from: one past the least urgent that a person says.
const UNSAID_COUNTS_FROM: i64 = 5;

/// How many hours of waiting count as much as one priority more urgent.
const HOURS_A_PRIORITY: i64 = 4;

/// What an offer (of an attempt) is ordered by, as it waits in its queue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Queued {
    /// Its card's priority.
    pub priority: Priority,
    /// When its turn asked.
    pub asked: Time,
}

/// Where an offer (of an attempt) stands among those that wait, before those that asked at other times are told apart: the least goes first.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Rank {
    /// Before every other, however long the others have waited.
    First,
    /// By this number: the card's priority, less one for each time that its turn has waited as long as one priority is worth.
    Number(i64),
}

impl Queued {
    /// Returns where the offer stands at `now`.
    fn rank(self, now: Time) -> Rank {
        let gained = now.seconds_since(self.asked) / (HOURS_A_PRIORITY * 3_600);
        match self.priority.get() {
            GOES_FIRST => Rank::First,
            0 => Rank::Number(UNSAID_COUNTS_FROM - gained),
            said => Rank::Number(i64::from(said) - gained),
        }
    }
}

/// Returns the attempts of `queue`, offers (of an attempt) that wait for one pool, in the order in which a claim at `now` is to take them, as the page says it: those of the cards that go first, then the others by their number, and equals by when their turn asked and then by their card's id.
#[must_use]
pub fn claim_order(mut queue: Vec<(AttemptRef, Queued)>, now: Time) -> Vec<AttemptRef> {
    queue.sort_by_key(|(attempt, queued)| (queued.rank(now), queued.asked, *attempt));
    queue.into_iter().map(|(attempt, _)| attempt).collect()
}
