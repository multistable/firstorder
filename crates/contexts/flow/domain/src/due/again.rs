// SPDX-License-Identifier: Apache-2.0
//! When what fails is tried again: after as long as it has been failing, so that the distance between two tries grows with no count of them.

use wire::Time;

/// The least time, in seconds, after which what failed is tried again.
pub const AGAIN_AT_LEAST_SECONDS: u32 = 10;

/// The most time, in seconds, after which what failed is tried again, however long it has been failing: 15 minutes, since it is never given up.
pub const AGAIN_AT_MOST_SECONDS: u32 = 900;

/// Returns when what has failed since `failing_since`, and failed again at the unit's time `at`, is due again: as long after `at` as it has been failing, in whole seconds, no sooner than [`AGAIN_AT_LEAST_SECONDS`] and no later than [`AGAIN_AT_MOST_SECONDS`]. Where `failing_since` comes after `at`, as from a clock that stepped back, it is the least.
#[must_use]
pub fn again_at(failing_since: Time, at: Time) -> Time {
    let failing = at.seconds_since(failing_since).clamp(
        i64::from(AGAIN_AT_LEAST_SECONDS),
        i64::from(AGAIN_AT_MOST_SECONDS),
    );
    at.plus_seconds(u32::try_from(failing).unwrap_or(AGAIN_AT_MOST_SECONDS))
}
