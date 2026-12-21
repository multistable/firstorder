// SPDX-License-Identifier: Apache-2.0
//! The turn's table: how each of a turn's events moves the turn that a run keeps, that a lost attempt never ends it, and that events of other kinds move nothing of it.

use std::collections::BTreeSet;

use firstorder_flow_domain::{Ended, Phase, Run, Running, Turn, fold};
use wire::Open;
use wire::Sample;
use wire::access::Kind;
use wire::flow::{Ending, Loss, Occasion, TurnStarted};
use wire::log::Event;

use crate::fixtures::{attempt, ended, entry, folded, lost, session, started, stopping, turn};

/// Returns the tests' first turn, running in session 1 at attempt `a`, with `crashes` of its attempts crashed, in `phase`.
fn running(a: u32, crashes: u32, phase: Phase) -> Turn {
    Turn::Running(Running {
        turn: turn(1),
        attempt: attempt(a),
        session: session(1),
        occasion: Open::Known(Occasion::First),
        crashes,
        phase,
    })
}

/// Returns the tests' first turn, which ran in session 1 as the card's first of its kind, ended as `how` says.
fn settled(how: Ending) -> Turn {
    Turn::Settled(Some(Ended {
        turn: turn(1),
        session: session(1),
        occasion: Open::Known(Occasion::First),
        how: Open::Known(how),
    }))
}

/// Returns the tests' second turn, going at its first attempt in session 1, as the start of the tables makes it.
fn second() -> Turn {
    Turn::Running(Running {
        turn: turn(2),
        attempt: attempt(1),
        session: session(1),
        occasion: Open::Known(Occasion::First),
        crashes: 0,
        phase: Phase::Going,
    })
}

/// Returns the seven events of the table that meet a run whose running attempt, or whose last, is `own` of turn 1, and whose other attempt is `other`: a start of turn 2; the crash of `own`; its preemption; the loss of `other`; a stop asked of `own`; the end of `own` as lost; and the end of turn 2.
fn events(own: u32, other: u32) -> [(&'static str, Event); 7] {
    [
        ("a start", started(2, 1, Kind::Build)),
        ("a crash", lost(1, own, Loss::Crashed)),
        ("a preemption", lost(1, own, Loss::Preempted)),
        ("a loss of another attempt", lost(1, other, Loss::Crashed)),
        ("a stop", stopping(1, own)),
        ("an end", ended(1, own, Ending::Lost)),
        ("an end of another turn", ended(2, own, Ending::Stopped)),
    ]
}

/// Returns the four events that name another turn or attempt than those of [`events`], each of which changes nothing: a stop asked of `other`; a stop asked of turn 2; the crash of turn 2's attempt; and the end of `other`.
fn elsewhere(own: u32, other: u32) -> [(&'static str, Event); 4] {
    [
        ("a stop of another attempt", stopping(1, other)),
        ("a stop of another turn", stopping(2, own)),
        ("a loss of another turn", lost(2, own, Loss::Crashed)),
        ("an end of another attempt", ended(1, other, Ending::Lost)),
    ]
}

/// Each state of a turn meets each of a turn's events as the turn's table says.
///
/// Scenario: four runs are folded: one on which no turn ever ran; one whose first turn ended stopped; one whose first turn goes at its second attempt, its first crashed; and one whose first turn is stopping at its first attempt. Each is given in turn a start of a second turn, the crash and the preemption of its running attempt, the loss of another attempt, a stop asked of its running attempt, the end of its running attempt as lost, the end of a second turn, a stop asked of another attempt and of a second turn, the crash of a second turn's attempt, and the end of another attempt.
///
/// Expected behavior:
/// - a start begins the second turn, going at its first attempt in session 1, where no turn runs, and changes nothing where one does;
/// - the loss of the running attempt gives the turn its next attempt, counted where it crashed and not where it was preempted, and keeps the turn's phase;
/// - a stop asked of the running attempt puts a going turn into stopping;
/// - the end of the running attempt settles the turn as it says, lost;
/// - a loss, a stop or an end where no turn runs, or that names another attempt or another turn, changes nothing.
#[test]
fn each_state_of_a_turn_meets_each_event_as_its_table_says() {
    let first = started(1, 1, Kind::Build);
    let states = [
        ("no turn ever ran", vec![], 1, 2),
        (
            "the first turn ended stopped",
            vec![first.clone(), ended(1, 1, Ending::Stopped)],
            1,
            2,
        ),
        (
            "the first turn goes at attempt 2",
            vec![first.clone(), lost(1, 1, Loss::Crashed)],
            2,
            1,
        ),
        (
            "the first turn is stopping",
            vec![first.clone(), stopping(1, 1)],
            1,
            2,
        ),
    ];
    let none = Turn::Settled(None);
    let expected: [[Turn; 7]; 4] = [
        [
            second(),
            none.clone(),
            none.clone(),
            none.clone(),
            none.clone(),
            none.clone(),
            none,
        ],
        [
            second(),
            settled(Ending::Stopped),
            settled(Ending::Stopped),
            settled(Ending::Stopped),
            settled(Ending::Stopped),
            settled(Ending::Stopped),
            settled(Ending::Stopped),
        ],
        [
            running(2, 1, Phase::Going),
            running(3, 2, Phase::Going),
            running(3, 1, Phase::Going),
            running(2, 1, Phase::Going),
            running(2, 1, Phase::Stopping),
            settled(Ending::Lost),
            running(2, 1, Phase::Going),
        ],
        [
            running(1, 0, Phase::Stopping),
            running(2, 1, Phase::Stopping),
            running(2, 0, Phase::Stopping),
            running(1, 0, Phase::Stopping),
            running(1, 0, Phase::Stopping),
            settled(Ending::Lost),
            running(1, 0, Phase::Stopping),
        ],
    ];

    for ((state, before, own, other), row) in states.into_iter().zip(expected) {
        for ((said, event), turn) in events(own, other).into_iter().zip(row) {
            let mut log = before.clone();
            log.push(event);

            assert_eq!(folded(&log).turn, turn, "{state}, then {said}");
        }
        for (said, event) in elsewhere(own, other) {
            let mut log = before.clone();
            log.push(event);

            assert_eq!(
                folded(&log).turn,
                folded(&before).turn,
                "{state}, then {said}"
            );
        }
    }
}

/// An event of any kind but a turn's four changes nothing of the run's turn, its sessions or what its turns have cost.
///
/// Scenario: a run whose first turn goes at its second attempt is folded; then each sample event of every kind that is not one of a turn's four is folded into it, written by the program.
///
/// Expected behavior:
/// - the samples hold 30 such kinds: the board's 26, `card.handed_on`, and the three of a pull;
/// - after each, the run's turn, its sessions and what its turns have cost are those before it.
#[test]
fn an_event_of_another_kind_changes_nothing_of_the_runs_turn() {
    let turns = [
        "turn.started",
        "attempt.lost",
        "turn.stopping",
        "turn.ended",
    ];
    let before = folded(&[started(1, 1, Kind::Build), lost(1, 1, Loss::Crashed)]);
    let mut kinds = BTreeSet::new();

    for event in Event::samples() {
        if turns.contains(&event.kind()) {
            continue;
        }
        let kind = event.kind();
        let after: Run = fold(before.clone(), &entry(3, event));

        assert_eq!(after.turn, before.turn, "{kind}");
        assert_eq!(after.sessions, before.sessions, "{kind}");
        assert_eq!(after.spent, before.spent, "{kind}");
        kinds.insert(kind);
    }
    assert_eq!(kinds.len(), 30);
}

/// A turn in flight keeps the occasion that its start names, as it came, through each event that moves it.
///
/// Scenario: a turn starts for an occasion that a newer program writes, `newer`; its first attempt crashes, and the program asks it to stop.
///
/// Expected behavior:
/// - after the crash, and after the stop, the turn in flight holds the occasion `newer`.
#[test]
fn a_turn_in_flight_keeps_the_occasion_that_its_start_names() {
    let start = Event::TurnStarted(TurnStarted {
        turn: turn(1),
        session: session(1),
        kind: Open::Known(Kind::Build),
        occasion: Open::Unknown(serde_json::json!("newer")),
    });
    let mut log = vec![start];

    for event in [lost(1, 1, Loss::Crashed), stopping(1, 2)] {
        log.push(event);
        match folded(&log).turn {
            Turn::Running(running) => {
                assert_eq!(running.occasion, Open::Unknown(serde_json::json!("newer")));
            }
            Turn::Settled(ended) => panic!("the turn ended: {ended:?}"),
        }
    }
}

/// A lost attempt never ends its turn, however many are lost: only an end does.
///
/// Scenario: a turn starts, and seven of its attempts crash, one after another.
///
/// Expected behavior:
/// - the turn still runs, at its eighth attempt, with seven counted.
#[test]
fn a_lost_attempt_never_ends_its_turn() {
    let mut log = vec![started(1, 1, Kind::Build)];
    for a in 1..=7 {
        log.push(lost(1, a, Loss::Crashed));
    }

    match folded(&log).turn {
        Turn::Running(running) => assert_eq!((running.attempt, running.crashes), (attempt(8), 7)),
        Turn::Settled(ended) => panic!("the turn ended: {ended:?}"),
    }
}
