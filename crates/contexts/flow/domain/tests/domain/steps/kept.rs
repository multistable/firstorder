// SPDX-License-Identifier: Apache-2.0
//! What the attempts that the store keeps make of a card's step: whether a turn may begin, whether the turn that runs is owed its next offer, and whether a claim lapsed or how long it holds a wait up.

use firstorder_flow_domain::{Attempt, Begin, JudgedStep, KeptAttempt, Run, Step, judge_step};
use wire::Time;
use wire::access::Kind;
use wire::board::{Role, Why};
use wire::flow::{Loss, Occasion};

use crate::fixtures::{Log, at, attempt, claimed, kept, lost, session, started, stopping, turn};

/// Returns the step that begins a card's second turn, an investigation's, in its first session.
fn begins() -> Step {
    Step::Begin(Begin {
        turn: turn(2),
        session: session(1),
        kind: Kind::Investigate,
        occasion: Occasion::News,
    })
}

/// Returns the first attempt of the first turn as the store keeps it, where it is as `is` says, last heard of at noon.
fn heard_at_noon(is: Attempt) -> KeptAttempt {
    KeptAttempt {
        heard: Some(at(0)),
        ..kept(1, 1, is)
    }
}

/// Returns a wait until `until`.
const fn wait(until: Option<Time>) -> Step {
    Step::Wait { until }
}

/// No turn begins while an attempt of the card stands, wherever it is, so that two never work on one card.
///
/// Scenario: a card owes its second turn, and the store keeps no attempt of it; then the first turn's attempt, offered, claimed, heard to run, or leaving.
///
/// Expected behavior:
/// - with no attempt kept the step is taken as it is: the turn may begin;
/// - with the attempt kept, in each of the four, the attempt stands, and no turn begins.
#[test]
fn no_turn_begins_while_an_attempt_of_the_card_stands() {
    let run = Run::default();

    assert_eq!(
        judge_step(begins(), &run, &[], at(60)),
        JudgedStep::Taken(begins())
    );
    for is in [
        Attempt::Offered,
        Attempt::Claimed,
        Attempt::Started,
        Attempt::Leaving,
    ] {
        assert_eq!(
            judge_step(begins(), &run, &[kept(1, 1, is)], at(60)),
            JudgedStep::AttemptStands,
            "{is:?}"
        );
    }
}

/// A turn that goes on is owed the offer of its next attempt once the store keeps none, and is owed none while it keeps one, while the turn is stopping, or once it ended.
///
/// Scenario: a build's turn starts, a pool claims its first attempt at noon, and the attempt crashes, so that the turn goes on with its second. The card waits until the turn's limit, four hours after noon, and is looked at a minute after noon: with no attempt kept; with the second offered; with the first leaving; with none kept once the turn is stopping; and with none kept while the first is claimed still, as the log has it. A card on which no turn runs waits, with none kept, until its news has gathered.
///
/// Expected behavior:
/// - with no attempt kept, the turn's next is not offered yet, and the card waits until the limit all the same;
/// - in every other case the wait is taken as it is.
#[test]
fn a_turn_that_goes_on_is_owed_its_next_offer_once_the_store_keeps_no_attempt() {
    let first = Log::default()
        .program(started(1, 1, Kind::Build))
        .program(claimed(1, 1));
    let second = first.clone().program(lost(1, 1, Loss::Crashed));
    let stops = second.clone().program(stopping(1, 2));
    let limit = Some(at(14_400));
    let gathers = Some(at(70));

    assert_eq!(
        judge_step(wait(limit), &second.run(), &[], at(60)),
        JudgedStep::NextUnoffered { until: limit }
    );
    let table = [
        (
            "offered",
            &second,
            vec![kept(1, 2, Attempt::Offered)],
            limit,
        ),
        (
            "leaving",
            &second,
            vec![kept(1, 1, Attempt::Leaving)],
            limit,
        ),
        ("stopping", &stops, vec![], limit),
        ("claimed in the log", &first, vec![], limit),
        ("no turn", &Log::default(), vec![], gathers),
    ];
    for (name, log, kept, until) in table {
        assert_eq!(
            judge_step(wait(until), &log.run(), &kept, at(60)),
            JudgedStep::Taken(wait(until)),
            "{name}"
        );
    }
}

/// A wait ends no later than a claim would lapse, fifteen minutes after it was last heard of, and a claim that has lapsed is said, with the time of the wait as it was.
///
/// Scenario: a pool holds the attempt of a card's turn, whose claim was last heard of at noon. The card waits until the turn's limit, four hours after noon, until ten minutes after noon, or for no time, and is looked at a second before the claim lapses, and as it lapses; so is one whose attempt was heard to run. The attempt of one card is leaving, and that of another is claimed with no time at which it was heard of.
///
/// Expected behavior:
/// - before the lapse, the wait until the limit and the wait for no time each end as the claim lapses, 900 seconds after noon, and the wait until ten minutes after noon stays;
/// - as it lapses, the attempt is said to have lapsed, with the time of the wait as it was, whether or not the attempt was heard to run;
/// - the leaving attempt, and the one that was never heard of, hold up no wait and never lapse.
#[test]
fn a_wait_ends_where_a_claim_lapses_and_a_lapsed_claim_is_said() {
    let run = Log::default()
        .program(started(1, 1, Kind::Build))
        .program(claimed(1, 1))
        .run();
    let claim = heard_at_noon(Attempt::Claimed);
    let (limit, sooner, lapse) = (Some(at(14_400)), Some(at(600)), Some(at(900)));

    for (until, ends) in [(limit, lapse), (None, lapse), (sooner, sooner)] {
        assert_eq!(
            judge_step(wait(until), &run, &[claim], at(899)),
            JudgedStep::Taken(wait(ends)),
            "{until:?}"
        );
    }
    for (is, until) in [(Attempt::Claimed, limit), (Attempt::Started, None)] {
        assert_eq!(
            judge_step(wait(until), &run, &[heard_at_noon(is)], at(900)),
            JudgedStep::Lapsed {
                attempt: claim.attempt,
                until
            },
            "{is:?}"
        );
    }
    for kept in [
        heard_at_noon(Attempt::Leaving),
        kept(1, 1, Attempt::Claimed),
    ] {
        assert_eq!(
            judge_step(wait(limit), &run, &[kept], at(900)),
            JudgedStep::Taken(wait(limit)),
            "{kept:?}"
        );
    }
}

/// A step that neither begins a turn nor waits is taken as it is, whatever the store keeps of the card's attempts.
///
/// Scenario: a claim of the card's turn was last heard of at noon, and lapsed since: each of the other five steps is looked at then.
///
/// Expected behavior:
/// - the end, the stop, the hand-on, the move and the retiring are each taken as they are.
#[test]
fn a_step_that_neither_begins_a_turn_nor_waits_is_taken_whatever_the_store_keeps() {
    let run = Log::default()
        .program(started(1, 1, Kind::Build))
        .program(claimed(1, 1))
        .run();
    let (turn, attempt) = (turn(1), attempt(1));

    for step in [
        Step::End { turn, attempt },
        Step::Stop {
            turn,
            attempt,
            cause: None,
        },
        Step::HandOn { turn },
        Step::Move {
            to: Role::Working,
            why: Why::Begun,
        },
        Step::Retire,
    ] {
        assert_eq!(
            judge_step(step, &run, &[heard_at_noon(Attempt::Claimed)], at(900)),
            JudgedStep::Taken(step)
        );
    }
}
