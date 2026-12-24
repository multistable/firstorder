// SPDX-License-Identifier: Apache-2.0
//! Law 22: when a claim lapses, and when a turn reaches its limit, counted from its first claim and never from when it was offered; and the first row of law 6's table, by which a turn ends at its limit.

use firstorder_flow_domain::{Running, Step, Turn, lapses_at, next_step};
use proptest::prelude::*;
use wire::access::Kind;
use wire::board::{Role, Via};
use wire::flow::Loss;
use wire::log::Event;

use crate::fixtures::{
    Log, at, attempt, claimed, folded, lost, situation, started, stopping, turn,
};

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

/// A turn ends at its limit, going or stopping, whatever became of its attempts and whatever else would stop it; a turn that no pool claimed never does.
///
/// Scenario: a build's turn starts at noon on a card in working, and a pool claims its first attempt 10 seconds after noon. Its step is asked a second before its limit and at it; at its limit again after its first attempt lapsed, 20 seconds after noon, and its second was offered; after the program asked it to stop, 20 seconds after noon; and on a closed card. Another build's turn starts at noon, and no pool claims it; its step is asked 40 hours after noon.
///
/// Expected behavior:
/// - a second before its limit, four hours and 10 seconds after noon, the card waits until it;
/// - at its limit the turn is ended, at its first attempt; after the lapse, at its second, though no pool claimed that one; once stopping, and on the closed card, at its first;
/// - the turn that no pool claimed waits for no time.
#[test]
fn a_turn_ends_at_its_limit_and_one_that_no_pool_claimed_never_does() {
    let offered = Log::default().program(started(1, 1, Kind::Build));
    let going = offered.clone().by(Via::Engine, 10, claimed(1, 1));
    let lapsed = going.clone().by(Via::Engine, 20, lost(1, 1, Loss::Lapsed));
    let asked = going.clone().by(Via::Engine, 20, stopping(1, 1));
    let working = situation(Role::Working);
    let limit = at(14_410);
    let end = |a| Step::End {
        turn: turn(1),
        attempt: attempt(a),
    };

    assert_eq!(
        next_step(&going.run(), &working, at(14_409)),
        Step::Wait { until: Some(limit) }
    );
    assert_eq!(next_step(&going.run(), &working, limit), end(1));
    assert_eq!(next_step(&lapsed.run(), &working, limit), end(2));
    assert_eq!(next_step(&asked.run(), &working, limit), end(1));
    assert_eq!(
        next_step(&going.run(), &situation(Role::Done), limit),
        end(1)
    );
    assert_eq!(
        next_step(&offered.run(), &working, at(144_000)),
        Step::Wait { until: None }
    );
}

/// Returns a turn's start, and after it `lines`, each a stop of its running attempt, as none, or a loss of it as it says, which offers the next.
fn drawn(lines: Vec<Option<Loss>>) -> Vec<Event> {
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
    log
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
        prop_assert_eq!(running(&drawn(lines)).limit(), None);
    }

    /// An offer that no pool has claimed is never ended by time, however long it waits and however its turn's attempts went.
    ///
    /// Scenario: a build's turn starts on a card in working, and up to 12 of its lines follow, each the loss of its running attempt in any way, or a stop of it; no pool claims any attempt; its step is asked at any time up to a year after noon.
    ///
    /// Expected behavior:
    /// - the card waits for a line (of the log), for no time, and the turn is never ended.
    #[test]
    fn an_offer_that_no_pool_claimed_is_never_ended_by_time(
        lines in prop::collection::vec(prop::sample::select(LINES.to_vec()), 0..12),
        seconds in 0..31_536_000_u32,
    ) {
        let run = folded(&drawn(lines));

        prop_assert_eq!(
            next_step(&run, &situation(Role::Working), at(seconds)),
            Step::Wait { until: None }
        );
    }
}
