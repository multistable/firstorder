// SPDX-License-Identifier: Apache-2.0
//! A pool's claim of an attempt: whether a call of its pool has listed it yet, and when it lapses once nothing is heard of it.

use wire::Time;

/// How many minutes after a claim was last heard of it lapses: longer than a turn gives the program before it stops by itself, so that the attempt has stopped by then.
pub const LAPSES_AFTER_MINUTES: u32 = 15;

/// Whether a call of its pool has listed a claimed attempt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Listing {
    /// No call of its pool has listed it since it was claimed.
    Unlisted,
    /// A call of its pool has listed it.
    Listed,
}

/// Returns when a claim last heard of at `heard`, by a call of its pool that listed it or from its attempt, lapses, unless it is heard of again before then.
#[must_use]
pub fn lapses_at(heard: Time) -> Time {
    heard.plus_seconds(LAPSES_AFTER_MINUTES * 60)
}
