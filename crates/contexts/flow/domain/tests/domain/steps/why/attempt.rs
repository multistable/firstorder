// SPDX-License-Identifier: Apache-2.0
//! What is told of the attempt of a card's turn beside why the card waits: while the turn runs and the store keeps its attempt, where it is and what was heard of it; and when it is silent.

use firstorder_flow_domain::{AgentState, Attempt, CardState, KeptDoing, Reported, Told};
use wire::access::Kind;
use wire::board::Role;
use wire::flow::{Doing, Ending};

use super::{Card, going, new, offered, over};
use crate::fixtures::{at, kept};

/// Returns what the turn host of an attempt reported last `s` seconds after noon: that its turn reads the code, which it says since a hundred seconds before.
fn reported(s: u32) -> Reported {
    Reported {
        at: at(s),
        doing: Some(KeptDoing {
            says: Doing::try_from("Reading the code.".to_owned()).unwrap(),
            since: at(s - 100),
        }),
    }
}

/// The attempt of a turn that runs is told wherever it is, with what was heard of it, for as long as the store keeps it; and nothing is told of an attempt where no turn runs, or where the store keeps none of the number that the card's log says.
///
/// Scenario: a card's first turn, an investigation's, runs as its first attempt. The store keeps that as offered, claimed, started and leaving, of which nothing was reported; and then as started, with a report that came 3,500 seconds after noon. What is told of it is asked too of four cards of which the store knows that same report: one with no turn, which keeps the attempt; one whose turn ended, and which keeps it as leaving; one whose turn runs as its first attempt, where the second is kept; and one where none is.
///
/// Expected behavior:
/// - each of the first four is told by its number, where it is and its turn's kind, with no report and no time at which it is silent;
/// - the fifth is told with the report as it is kept, and is silent from 3,620 seconds after noon;
/// - nothing is told of the last four.
#[test]
fn an_attempt_is_told_while_its_turn_runs_and_the_store_keeps_it() {
    let first = |is| kept(1, 1, is);
    let looking = |is| Card::new(going(Kind::Investigate), Role::Intake).keeping(first(is));
    let told = |is| Told {
        attempt: first(is).attempt,
        is,
        kind: Some(Kind::Investigate),
        reported: None,
        silent_at: None,
    };
    let heard = |mut card: Card| {
        card.unlogged.reported = Some(reported(3_500));
        card.attempt()
    };

    let places = [
        Attempt::Offered,
        Attempt::Claimed,
        Attempt::Started,
        Attempt::Leaving,
    ];
    let unheard = places.map(|is| looking(is).attempt());
    let started = heard(looking(Attempt::Started));
    let ended = Card::new(over(Kind::Investigate, Ending::Completed), Role::Intake);
    let second = kept(1, 2, Attempt::Started);
    let nothing = [
        Card::new(new(), Role::Intake).keeping(first(Attempt::Started)),
        ended.keeping(first(Attempt::Leaving)),
        Card::new(going(Kind::Investigate), Role::Intake).keeping(second),
        Card::new(going(Kind::Investigate), Role::Intake),
    ]
    .map(heard);

    assert_eq!(unheard, places.map(|is| Some(told(is))));
    assert_eq!(
        started,
        Some(Told {
            reported: Some(reported(3_500)),
            silent_at: Some(at(3_620)),
            ..told(Attempt::Started)
        })
    );
    assert_eq!(nothing, [None, None, None, None]);
}

/// An attempt is silent as long after its last report as the runner (of a pool) that calls for its pool is after its last call, by one number of minutes.
///
/// Scenario: an attempt is told whose last report came 3,000 seconds after noon. Why another card waits, whose turn is offered to a pool whose runner last called at that same second, is asked 119 and 120 seconds after it.
///
/// Expected behavior:
/// - the attempt is silent from 3,120 seconds after noon, two minutes after its report;
/// - the offered card is in line until that second, and its pool is offline at it.
#[test]
fn an_attempt_is_silent_as_long_after_its_last_report_as_a_runner_after_its_last_call() {
    let building = || Card::new(going(Kind::Build), Role::Working);
    let mut running = building().keeping(kept(1, 1, Attempt::Started));
    running.unlogged.reported = Some(reported(3_000));
    let mut waiting = building().keeping(offered());
    waiting.unlogged.pool.as_mut().unwrap().heard = Some(at(3_000));

    let silent_at = running.attempt().unwrap().silent_at;
    let states = [3_119, 3_120].map(|now| waiting.why_at(now).unwrap().state);

    assert_eq!(silent_at, Some(at(3_120)));
    assert_eq!(
        states,
        [AgentState::InLine, AgentState::Offline].map(CardState::Agent)
    );
}
