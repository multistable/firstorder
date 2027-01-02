// SPDX-License-Identifier: Apache-2.0
//! The turn's table: how each of a turn's events moves the turn that a run keeps, that a lost attempt never ends it, and that events of other kinds move nothing of it; and where the running turn's attempt is, when a pool first claimed one of its attempts, and what its lost attempts spent. Which line (of the log) each thing that happens to a turn writes is in `lines`, and which one the word of what ran an attempt writes in `ended`.

mod ended;
mod lines;

use std::collections::BTreeSet;

use firstorder_flow_domain::{ClaimLine, Ended, LoggedAttempt, Phase, Run, Running, Turn, fold};
use wire::Open;
use wire::Sample;
use wire::access::Kind;
use wire::board::Via;
use wire::flow::{Ending, Loss, Occasion, TurnStarted, UsdMicros};
use wire::log::Event;

use crate::fixtures::{
    at, attempt, claimed, ended, entry, folded, heard, lost, lost_spending, seq, session, started,
    stopping, turn, written,
};

/// An attempt that the program asked to go, the line of its claim not written.
const UNCLAIMED: LoggedAttempt = LoggedAttempt::Leaving(ClaimLine::Unwritten);

/// Returns turn `n` of the tests as its start makes it, which is the line (of the log) numbered `start`: going in session 1 at its first attempt, which no pool claimed, and asked at noon, when each line of the tests is written.
fn begun(n: u32, start: u64) -> Running {
    Running {
        turn: turn(n),
        start: seq(start),
        attempt: attempt(1),
        is: LoggedAttempt::Offered,
        session: session(1),
        occasion: Open::Known(Occasion::First),
        asked: at(0),
        counted: 0,
        spent: UsdMicros::default(),
        first_claim: None,
        phase: Phase::Going,
    }
}

/// Returns the tests' first turn, begun by the first line (of the log), running in session 1 at attempt `a`, which `is` as it says, with `counted` of its lost attempts counted, in `phase`, none of whose attempts a pool claimed, and whose lost attempts spent nothing that they named.
fn running(a: u32, is: LoggedAttempt, counted: u32, phase: Phase) -> Turn {
    Turn::Running(Running {
        attempt: attempt(a),
        is,
        counted,
        phase,
        ..begun(1, 1)
    })
}

/// Returns the tests' first turn, which ran in session 1 as the card's first of its kind and which no pool claimed, ended as `how` says: where that is a stop, it keeps that it asked at noon.
fn settled(how: Ending) -> Turn {
    Turn::Settled(Some(Ended {
        turn: turn(1),
        session: session(1),
        occasion: Open::Known(Occasion::First),
        how: Open::Known(how),
        unclaimed_since: (how == Ending::Stopped).then(|| at(0)),
    }))
}

/// Returns `turn` with its first claim at noon, the time of the tests' lines (of the log), where it runs.
fn first_claimed(turn: Turn) -> Turn {
    match turn {
        Turn::Running(running) => Turn::Running(Running {
            first_claim: Some(at(0)),
            ..running
        }),
        Turn::Settled(ended) => Turn::Settled(ended),
    }
}

/// Returns the nine events of the table that meet a run whose running attempt, or whose last, is `own` of turn 1, and whose other attempt is `other`: a start of turn 2; a pool's claim of `own`; that `own` was heard to run; the crash of `own`; its preemption; the loss of `other`; a stop asked of `own`; the end of `own` as lost; and the end of turn 2.
fn events(own: u32, other: u32) -> [(&'static str, Event); 9] {
    [
        ("a start", started(2, 1, Kind::Build)),
        ("a claim", claimed(1, own)),
        ("a start of the attempt", heard(1, own)),
        ("a crash", lost(1, own, Loss::Crashed)),
        ("a preemption", lost(1, own, Loss::Preempted)),
        ("a loss of another attempt", lost(1, other, Loss::Crashed)),
        ("a stop", stopping(1, own)),
        ("an end", ended(1, own, Ending::Lost)),
        ("an end of another turn", ended(2, own, Ending::Stopped)),
    ]
}

/// Returns the seven events that name another turn or attempt than those of [`events`], each of which changes nothing: a claim of `other` and of turn 2's attempt; that `other` was heard to run; a stop asked of `other`; a stop asked of turn 2; the crash of turn 2's attempt; and the end of `other`.
fn elsewhere(own: u32, other: u32) -> [(&'static str, Event); 7] {
    [
        ("a claim of another attempt", claimed(1, other)),
        ("a claim of another turn", claimed(2, own)),
        ("a start of another attempt", heard(1, other)),
        ("a stop of another attempt", stopping(1, other)),
        ("a stop of another turn", stopping(2, own)),
        ("a loss of another turn", lost(2, own, Loss::Crashed)),
        ("an end of another attempt", ended(1, other, Ending::Lost)),
    ]
}

/// Returns the turn's table, as the tests' four runs meet [`events`]: a row for each run, and a turn for each event.
fn table() -> [[Turn; 9]; 4] {
    let none = Turn::Settled(None);
    [
        [
            Turn::Running(begun(2, 1)),
            none.clone(),
            none.clone(),
            none.clone(),
            none.clone(),
            none.clone(),
            none.clone(),
            none.clone(),
            none,
        ],
        [
            Turn::Running(begun(2, 3)),
            settled(Ending::Stopped),
            settled(Ending::Stopped),
            settled(Ending::Stopped),
            settled(Ending::Stopped),
            settled(Ending::Stopped),
            settled(Ending::Stopped),
            settled(Ending::Stopped),
            settled(Ending::Stopped),
        ],
        [
            running(2, LoggedAttempt::Offered, 1, Phase::Going),
            first_claimed(running(2, LoggedAttempt::Claimed, 1, Phase::Going)),
            running(
                2,
                LoggedAttempt::Started(ClaimLine::Unwritten),
                1,
                Phase::Going,
            ),
            running(3, LoggedAttempt::Offered, 2, Phase::Going),
            running(3, LoggedAttempt::Offered, 1, Phase::Going),
            running(2, LoggedAttempt::Offered, 1, Phase::Going),
            running(2, UNCLAIMED, 1, Phase::Stopping),
            settled(Ending::Lost),
            running(2, LoggedAttempt::Offered, 1, Phase::Going),
        ],
        [
            running(1, UNCLAIMED, 0, Phase::Stopping),
            first_claimed(running(
                1,
                LoggedAttempt::Leaving(ClaimLine::Written),
                0,
                Phase::Stopping,
            )),
            running(1, UNCLAIMED, 0, Phase::Stopping),
            running(2, LoggedAttempt::Offered, 1, Phase::Stopping),
            running(2, LoggedAttempt::Offered, 0, Phase::Stopping),
            running(1, UNCLAIMED, 0, Phase::Stopping),
            running(1, UNCLAIMED, 0, Phase::Stopping),
            settled(Ending::Lost),
            running(1, UNCLAIMED, 0, Phase::Stopping),
        ],
    ]
}

/// Each state of a turn meets each of a turn's events as the turn's table says.
///
/// Scenario: four runs are folded: one on which no turn ever ran; one whose first turn ended stopped; one whose first turn goes at its second attempt, its first crashed; and one whose first turn is stopping at its first attempt. Each is given in turn a start of a second turn, a pool's claim of its running attempt, that attempt heard to run, the crash and the preemption of its running attempt, the loss of another attempt, a stop asked of its running attempt, the end of its running attempt as lost, the end of a second turn, a stop asked of another attempt and of a second turn, the crash of a second turn's attempt, and the end of another attempt.
///
/// Expected behavior:
/// - a start begins the second turn, going at its first attempt in session 1, where no turn runs, and changes nothing where one does;
/// - a claim of the running attempt moves it as the table of an attempt says, claimed where it was offered and leaving where it was, its claim written now, and keeps the line's time as the turn's first claim; its being heard to run makes it started where it was offered, and leaves a leaving one leaving, its claim not written; neither changes the turn's phase;
/// - the loss of the running attempt gives the turn its next attempt, offered, counted where it crashed and not where it was preempted, and keeps the turn's phase;
/// - a stop asked of the running attempt puts a going turn into stopping, its attempt leaving, its claim not written;
/// - the end of the running attempt settles the turn as it says, lost;
/// - a claim, a start of an attempt, a loss, a stop or an end where no turn runs, or that names another attempt or another turn, changes nothing.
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
    let expected = table();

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

/// An event of any kind but a turn's six changes nothing of the run's turn, its sessions or what its turns have cost.
///
/// Scenario: a run whose first turn goes at its second attempt is folded; then each sample event of every kind that is not one of a turn's six is folded into it, written by the program.
///
/// Expected behavior:
/// - the samples hold every kind that the program writes but a turn's six;
/// - after each, the run's turn, its sessions and what its turns have cost are those before it.
#[test]
fn an_event_of_another_kind_changes_nothing_of_the_runs_turn() {
    let turns = [
        "turn.started",
        "attempt.claimed",
        "attempt.started",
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
    assert_eq!(kinds.len(), Event::KINDS.len() - turns.len());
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
        may_read: None,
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
            (attempt(1), LoggedAttempt::Offered),
            (attempt(2), LoggedAttempt::Offered),
            (attempt(3), LoggedAttempt::Offered),
            (attempt(3), UNCLAIMED),
            (attempt(4), LoggedAttempt::Offered),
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

/// A claim and a start of the turn's running attempt move it as the table of an attempt says, whatever came before.
///
/// Scenario: a turn starts; a pool claims its first attempt, and claims it again; it is heard to run, then claimed once more and heard again; the program asks it to stop, and it is then heard to run and claimed.
///
/// Expected behavior:
/// - the attempt is offered, then claimed, and stays claimed after the second claim;
/// - it is started once heard, and stays started after a claim and another start;
/// - it is leaving once asked to stop, and stays leaving after a start and a claim;
/// - its claim is written from the first on, wherever it is.
#[test]
fn a_claim_and_a_start_move_the_turns_attempt_as_the_table_of_an_attempt_says() {
    let log = [
        started(1, 1, Kind::Build),
        claimed(1, 1),
        claimed(1, 1),
        heard(1, 1),
        claimed(1, 1),
        heard(1, 1),
        stopping(1, 1),
        heard(1, 1),
        claimed(1, 1),
    ];

    let seen: Vec<_> = (1..=log.len())
        .map(|n| now(log.get(..n).unwrap()).is)
        .collect();

    assert_eq!(
        seen,
        [
            LoggedAttempt::Offered,
            LoggedAttempt::Claimed,
            LoggedAttempt::Claimed,
            LoggedAttempt::Started(ClaimLine::Written),
            LoggedAttempt::Started(ClaimLine::Written),
            LoggedAttempt::Started(ClaimLine::Written),
            LoggedAttempt::Leaving(ClaimLine::Written),
            LoggedAttempt::Leaving(ClaimLine::Written),
            LoggedAttempt::Leaving(ClaimLine::Written),
        ]
    );
}

/// The run keeps whether the claim of its attempt that runs is written, whatever else is written of the attempt before it, and never takes an earlier attempt's claim for it.
///
/// Scenario: a turn starts, and its first attempt is heard to run, and only then claimed, and it crashes; its second is asked to go, is heard to run, and only then claimed.
///
/// Expected behavior:
/// - the first is started with its claim not written, and with it written once it is claimed;
/// - the second is offered, then leaving with its claim not written, through its being heard to run, and with it written once it is claimed.
#[test]
fn the_run_keeps_whether_the_claim_of_its_attempt_is_written() {
    let log = [
        started(1, 1, Kind::Build),
        heard(1, 1),
        claimed(1, 1),
        lost(1, 1, Loss::Crashed),
        stopping(1, 2),
        heard(1, 2),
        claimed(1, 2),
    ];

    let seen: Vec<_> = (1..=log.len())
        .map(|n| now(log.get(..n).unwrap()).is)
        .collect();

    assert_eq!(
        seen,
        [
            LoggedAttempt::Offered,
            LoggedAttempt::Started(ClaimLine::Unwritten),
            LoggedAttempt::Started(ClaimLine::Written),
            LoggedAttempt::Offered,
            UNCLAIMED,
            UNCLAIMED,
            LoggedAttempt::Leaving(ClaimLine::Written),
        ]
    );
}

/// A turn's first claim is the time of the first claim of its attempt that runs, which a later claim does not move, and a new turn has none until a pool claims it.
///
/// Scenario: a turn starts at noon; a pool claims its second attempt, which does not run, 5 seconds after; its first attempt 10 seconds after, and again 20 seconds after; the first crashes, and the pool claims the second 40 seconds after; then the turn ends, and a second turn starts.
///
/// Expected behavior:
/// - before any claim of its running attempt, the turn has no first claim;
/// - from the first claim of its first attempt on, its first claim is 10 seconds after noon, through the later claims and the crash;
/// - the second turn has none.
#[test]
fn a_turns_first_claim_is_when_a_pool_first_claimed_one_of_its_attempts() {
    let lines = [
        (0, started(1, 1, Kind::Build)),
        (5, claimed(1, 2)),
        (10, claimed(1, 1)),
        (20, claimed(1, 1)),
        (30, lost(1, 1, Loss::Crashed)),
        (40, claimed(1, 2)),
        (50, ended(1, 2, Ending::Completed)),
        (60, started(2, 1, Kind::Build)),
    ];
    let mut run = Run::default();
    let mut seen = Vec::new();

    for ((s, event), n) in lines.into_iter().zip(1..) {
        run = fold(run, &written(n, Open::Known(Via::Engine), s, event));
        if let Turn::Running(running) = &run.turn {
            seen.push((running.turn, running.first_claim));
        }
    }

    assert_eq!(
        seen,
        [
            (turn(1), None),
            (turn(1), None),
            (turn(1), Some(at(10))),
            (turn(1), Some(at(10))),
            (turn(1), Some(at(10))),
            (turn(1), Some(at(10))),
            (turn(2), None),
        ]
    );
}
