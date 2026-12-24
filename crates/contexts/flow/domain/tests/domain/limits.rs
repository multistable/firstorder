// SPDX-License-Identifier: Apache-2.0
//! Law 22: when a claim lapses, and when a turn reaches its limit, counted from its first claim and never from when it was offered.

use firstorder_flow_domain::{Running, Turn, lapses_at};
use proptest::prelude::*;
use wire::access::Kind;
use wire::flow::Loss;
use wire::log::Event;

use crate::fixtures::{at, folded, lost, started, stopping};

/// Returns the turn that runs after `events`.
fn running(events: &[Event]) -> Running {
    match folded(events).turn {
        Turn::Running(running) => running,
        Turn::Settled(ended) => panic!("no turn runs: {ended:?}"),
    }
}

/// A claim lapses fifteen minutes after it was last heard of, and not before.
///
/// Scenario: a claim was last heard of at noon.
///
/// Expected behavior:
/// - it lapses at a quarter past noon, 900 seconds later, and a second before that is before it lapses.
#[test]
fn a_claim_lapses_fifteen_minutes_after_it_was_last_heard_of() {
    assert_eq!(lapses_at(at(0)), at(900));
    assert!(at(899) < lapses_at(at(0)));
}

/// A turn reaches its limit four hours after its first claim.
///
/// Scenario: a turn starts, its first attempt crashes, and a pool first claimed one of its attempts at noon.
///
/// Expected behavior:
/// - its limit is at four in the afternoon, 14 400 seconds after noon.
#[test]
fn a_turn_reaches_its_limit_four_hours_after_its_first_claim() {
    let claimed = Running {
        first_claim: Some(at(0)),
        ..running(&[started(1, 1, Kind::Build), lost(1, 1, Loss::Crashed)])
    };

    assert_eq!(claimed.limit(), Some(at(14_400)));
}

/// Each line that may follow a turn's start, as the property draws it: a stop, as none, or a loss in one of the six ways.
const LINES: [Option<Loss>; 7] = [
    None,
    Some(Loss::NeverStarted),
    Some(Loss::Crashed),
    Some(Loss::Vanished),
    Some(Loss::Preempted),
    Some(Loss::Unreachable),
    Some(Loss::Lapsed),
];

proptest! {
    /// A turn none of whose attempts a pool claimed reaches no limit, however its attempts went.
    ///
    /// Scenario: a turn starts, and up to 12 of its lines follow, each the loss of its running attempt in any way, or a stop of it; no pool claims any attempt.
    ///
    /// Expected behavior:
    /// - while it runs, the turn has no limit.
    #[test]
    fn a_turn_that_no_pool_claimed_reaches_no_limit(
        lines in prop::collection::vec(prop::sample::select(LINES.to_vec()), 0..12)
    ) {
        let mut log = vec![started(1, 1, Kind::Build)];
        let mut a = 1;
        for line in lines {
            match line {
                None => log.push(stopping(1, a)),
                Some(how) => {
                    log.push(lost(1, a, how));
                    a += 1;
                }
            }
        }

        prop_assert_eq!(running(&log).limit(), None);
    }
}
