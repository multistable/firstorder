// SPDX-License-Identifier: Apache-2.0
//! The turn's table: how each of a turn's events moves the turn that a run keeps, that a lost attempt never ends it, and that events of other kinds move nothing of it; and where the running turn's attempt is, and what its lost attempts spent.

use std::collections::BTreeSet;

use firstorder_flow_domain::{Attempt, Ended, Phase, Run, Running, Turn, fold};
use wire::Open;
use wire::Sample;
use wire::access::Kind;
use wire::flow::{Ending, Loss, Occasion, TurnStarted, UsdMicros};
use wire::log::Event;

use crate::fixtures::{
    attempt, ended, entry, folded, lost, lost_spending, session, started, stopping, turn,
};

/// Returns the tests' first turn, running in session 1 at attempt `a`, which `is` as it says, with `counted` of its lost attempts counted, in `phase`, none of whose attempts a pool claimed, and whose lost attempts spent nothing that they named.
fn running(a: u32, is: Attempt, counted: u32, phase: Phase) -> Turn {
    Turn::Running(Running {
        turn: turn(1),
        attempt: attempt(a),
        is,
        session: session(1),
        occasion: Open::Known(Occasion::First),
        counted,
        spent: UsdMicros::default(),
        first_claim: None,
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
        is: Attempt::Offered,
        session: session(1),
        occasion: Open::Known(Occasion::First),
        counted: 0,
        spent: UsdMicros::default(),
        first_claim: None,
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
/// - the loss of the running attempt gives the turn its next attempt, offered, counted where it crashed and not where it was preempted, and keeps the turn's phase;
/// - a stop asked of the running attempt puts a going turn into stopping, its attempt leaving;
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
            running(2, Attempt::Offered, 1, Phase::Going),
            running(3, Attempt::Offered, 2, Phase::Going),
            running(3, Attempt::Offered, 1, Phase::Going),
            running(2, Attempt::Offered, 1, Phase::Going),
            running(2, Attempt::Leaving, 1, Phase::Stopping),
            settled(Ending::Lost),
            running(2, Attempt::Offered, 1, Phase::Going),
        ],
        [
            running(1, Attempt::Leaving, 0, Phase::Stopping),
            running(2, Attempt::Offered, 1, Phase::Stopping),
            running(2, Attempt::Offered, 0, Phase::Stopping),
            running(1, Attempt::Leaving, 0, Phase::Stopping),
            running(1, Attempt::Leaving, 0, Phase::Stopping),
            settled(Ending::Lost),
            running(1, Attempt::Leaving, 0, Phase::Stopping),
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
        Turn::Running(running) => assert_eq!((running.attempt, running.counted), (attempt(8), 7)),
        Turn::Settled(ended) => panic!("the turn ended: {ended:?}"),
    }
}

/// Returns the turn that runs after `events`.
fn now(events: &[Event]) -> Running {
    match folded(events).turn {
        Turn::Running(running) => running,
        Turn::Settled(ended) => panic!("no turn runs: {ended:?}"),
    }
}

/// A turn's attempt is offered at the turn's start and after each loss of the one before it, and leaving once the program asked it to stop.
///
/// Scenario: a turn starts; its first attempt crashes, its second is preempted, the program asks its third to stop, and the third is then lost, never started.
///
/// Expected behavior:
/// - after the start, attempt 1 is offered;
/// - after the crash, attempt 2 is offered, and after the preemption attempt 3;
/// - after the stop, attempt 3 is leaving;
/// - after its loss, attempt 4 is offered.
#[test]
fn a_turns_attempt_is_offered_at_its_start_and_after_each_loss_and_leaving_once_asked_to_stop() {
    let log = [
        started(1, 1, Kind::Build),
        lost(1, 1, Loss::Crashed),
        lost(1, 2, Loss::Preempted),
        stopping(1, 3),
        lost(1, 3, Loss::NeverStarted),
    ];

    let seen: Vec<_> = (1..=log.len())
        .map(|n| {
            let running = now(log.get(..n).unwrap());
            (running.attempt, running.is)
        })
        .collect();

    assert_eq!(
        seen,
        [
            (attempt(1), Attempt::Offered),
            (attempt(2), Attempt::Offered),
            (attempt(3), Attempt::Offered),
            (attempt(3), Attempt::Leaving),
            (attempt(4), Attempt::Offered),
        ]
    );
}

/// A running turn keeps what its lost attempts spent, the sum of the spends that their losses name, and its end takes the place of that sum in what the card's turns cost.
///
/// Scenario: a turn starts; its first attempt lapses, having spent $0.75; its second crashes, naming no spend; its third vanishes, having spent $1.25; then the turn ends, stopped, at a cost of $2 over all of its attempts.
///
/// Expected behavior:
/// - while it runs, the turn keeps $2.00 spent by its lost attempts, and two of its losses counted;
/// - while it runs, what the card's ended turns cost stays at nothing;
/// - once it ends, the card's turns cost $2, its end's spend alone.
#[test]
fn a_running_turn_keeps_what_its_lost_attempts_spent() {
    let mut log = vec![
        started(1, 1, Kind::Build),
        lost_spending(1, 1, Loss::Lapsed, 750_000),
        lost(1, 2, Loss::Crashed),
        lost_spending(1, 3, Loss::Vanished, 1_250_000),
    ];

    let running = now(&log);
    assert_eq!(
        (running.spent, running.counted),
        (UsdMicros::new(2_000_000).unwrap(), 2)
    );
    assert_eq!(folded(&log).spent, UsdMicros::default());

    log.push(ended(1, 4, Ending::Stopped));
    assert_eq!(folded(&log).spent, UsdMicros::new(2_000_000).unwrap());
}
