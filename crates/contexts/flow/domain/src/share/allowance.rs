// SPDX-License-Identifier: Apache-2.0
//! What a lost attempt is counted to have spent beyond its last report.

use std::num::NonZeroU64;

use wire::flow::UsdMicros;

/// Returns the allowance of a lost attempt: what it is counted to have spent beyond its last report, at which it had spent `spent` over `ran_seconds` of running, for the `unheard_seconds` since that report, at that rate, and never more than `left`, what was left of its share at that report.
///
/// An attempt that never reported is handed nothing spent over no time: it has no rate, and its allowance is nothing.
#[must_use]
pub fn allowance(
    spent: UsdMicros,
    ran_seconds: u64,
    unheard_seconds: u64,
    left: UsdMicros,
) -> UsdMicros {
    NonZeroU64::new(ran_seconds).map_or(UsdMicros::default(), |ran| {
        spent.scaled(unheard_seconds, ran).min(left)
    })
}
