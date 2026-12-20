// SPDX-License-Identifier: Apache-2.0
//! What a run keeps of what its card's turns have cost.

use wire::access::Kind;
use wire::flow::{Ending, UsdMicros};

use crate::fixtures::{ended, folded, newer_end, started};

/// The run keeps the sum of the spends of the ends that settled its card's turns, and an end that settles nothing adds nothing.
///
/// Scenario: a card's first turn ends stopped, at a cost of $2, and a second end of it, of $2, comes after; its second turn's end of an attempt that never ran, of $2, comes, then its own end, lost, of $2; then a third turn ends with a result, at no cost.
///
/// Expected behavior:
/// - before any end, the run has spent nothing;
/// - after the first end, it has spent $2, and after the second end of the first turn, still $2;
/// - after the second turn's ends, $4; after the third turn's, still $4.
#[test]
fn the_run_keeps_the_sum_of_the_spends_of_the_ends_that_settled_its_turns() {
    let log = [
        started(1, 1, Kind::Build),
        ended(1, 1, Ending::Stopped),
        ended(1, 1, Ending::Stopped),
        started(2, 1, Kind::Build),
        ended(2, 2, Ending::Lost),
        ended(2, 1, Ending::Lost),
        started(3, 1, Kind::Build),
        newer_end(3, 1, 7),
    ];
    let spent = |n: usize| folded(&log[..n]).spent;
    let dollars = |n: u64| UsdMicros::new(n * 1_000_000).unwrap();

    assert_eq!(spent(1), UsdMicros::default());
    assert_eq!(spent(2), dollars(2));
    assert_eq!(spent(3), dollars(2));
    assert_eq!(spent(6), dollars(4));
    assert_eq!(spent(8), dollars(4));
}
