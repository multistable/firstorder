// SPDX-License-Identifier: Apache-2.0
//! Law 42, the table of a turn's lines: which line (of the log) each thing that happens to a card's turn writes, what the line carries, and that a run which folds it is as what happened left it.

use firstorder_flow_domain::{
    Afterwards, Attempt, Begin, ClaimLine, Ended, GoneLine, LoggedAttempt, Phase, Running,
    StopLine, Turn, claim_line, gone_line, limit_line, start_line, stop_line,
};
use wire::Open;
use wire::access::{Classification, Kind};
use wire::flow::{
    AttemptClaimed, AttemptLost, AttemptNumber, Ending, Loss, Occasion, Spend, TurnEnded,
    TurnStarted, TurnStopping, UsdMicros,
};
use wire::log::Event;

use super::now;
use crate::fixtures::{
    at, attempt, claimed, ended, folded, heard, kept, lost, lost_spending, reported, session,
    started, stopping, turn,
};

/// Returns the spend of `n` cents.
pub(super) fn cents(n: u64) -> Spend {
    Spend {
        usd_micros: UsdMicros::new(n * 10_000).unwrap(),
    }
}

/// Returns the claim of attempt `a` of turn `n` by the pool `default`, through its runner (of a pool) `runner-1`, as the fixture's line (of the log) says it.
fn claim(n: u32, a: u32) -> AttemptClaimed {
    AttemptClaimed {
        turn: turn(n),
        attempt: attempt(a),
        pool: "default".parse().unwrap(),
        runner: "runner-1".parse().unwrap(),
    }
}

/// Returns the end of the tests' first turn by its attempt `a`, as `how` says, at a cost of `n` cents, naming no line (of the log) that its session read through.
pub(super) fn end(a: u32, how: Ending, n: u64) -> TurnEnded {
    TurnEnded {
        turn: turn(1),
        attempt: attempt(a),
        how: Open::Known(how),
        spend: cents(n),
        read_through: None,
    }
}

/// Returns where `running` stands: its attempt that runs, where the log has that attempt, how many of its lost attempts count, and its phase (of a turn).
fn place(running: &Running) -> (AttemptNumber, LoggedAttempt, u32, Phase) {
    (running.attempt, running.is, running.counted, running.phase)
}

/// Returns how the turn of `log` ended, and what it cost, where none runs.
pub(super) fn settled(log: &[Event]) -> (Open<Ending>, UsdMicros) {
    let run = folded(log);
    match run.turn {
        Turn::Settled(Some(Ended {
            turn: _,
            session: _,
            occasion: _,
            how,
            unclaimed_since: _,
        })) => (how, run.spent),
        Turn::Settled(None) | Turn::Running(_) => panic!("the turn has not ended"),
    }
}

/// A turn that begins writes its start, with its session, the session's kind, why it began and what the policy lets its kind read, and the run that folds it goes at its first attempt, offered.
///
/// Scenario: the turn 3 is to begin, a build in session 2, for news, where the policy lets a build read public data alone; its line is folded into the run of a card on which nothing happened.
///
/// Expected behavior:
/// - the line is the start of turn 3 in session 2, of the kind build, for news, and it may read public data;
/// - the run's turn goes at attempt 1, offered, with none counted.
#[test]
fn a_turn_that_begins_writes_its_start() {
    let begin = Begin {
        turn: turn(3),
        session: session(2),
        kind: Kind::Build,
        occasion: Occasion::News,
    };

    let line = start_line(&begin, Classification::Public);

    assert_eq!(
        line,
        TurnStarted {
            turn: turn(3),
            session: session(2),
            kind: Open::Known(Kind::Build),
            occasion: Open::Known(Occasion::News),
            may_read: Some(Open::Known(Classification::Public)),
        }
    );
    let running = now(&[Event::TurnStarted(line)]);
    assert_eq!(running.turn, turn(3));
    assert_eq!(
        place(&running),
        (attempt(1), LoggedAttempt::Offered, 0, Phase::Going)
    );
}

/// A claim is written once, and only where the card's turn runs the attempt that it names.
///
/// Scenario: the claim of attempt 1 of turn 1 is asked of a run whose turn has just started; of one whose log has that claim, the attempt claimed, started and leaving; and of one on which no turn ran, one whose turn 1 ended, and one whose turn 1 runs attempt 2. The first run is asked for a claim of its attempt 2, and of attempt 1 of turn 2, too.
///
/// Expected behavior:
/// - the first is written as it was made, with its pool and its runner (of a pool), and the run that folds it has the attempt claimed;
/// - every other writes nothing.
#[test]
fn a_claim_is_written_once_and_only_of_the_attempt_that_runs() {
    let start = started(1, 1, Kind::Build);
    let mut log = vec![start.clone()];

    let line = claim_line(&folded(&log).turn, claim(1, 1));

    assert_eq!(line, Some(claim(1, 1)));
    assert_eq!(claim_line(&folded(&log).turn, claim(1, 2)), None);
    assert_eq!(claim_line(&folded(&log).turn, claim(2, 1)), None);
    log.extend(line.map(Event::AttemptClaimed));
    assert_eq!(
        place(&now(&log)),
        (attempt(1), LoggedAttempt::Claimed, 0, Phase::Going)
    );
    for (said, before) in [
        ("claimed", log.clone()),
        ("started", vec![start.clone(), claimed(1, 1), heard(1, 1)]),
        (
            "leaving",
            vec![start.clone(), claimed(1, 1), stopping(1, 1)],
        ),
        ("no turn ran", vec![]),
        ("ended", vec![start.clone(), ended(1, 1, Ending::Stopped)]),
        ("lost", vec![start, lost(1, 1, Loss::Crashed)]),
    ] {
        assert_eq!(
            claim_line(&folded(&before).turn, claim(1, 1)),
            None,
            "{said}"
        );
    }
}

/// A claim whose line is not written yet is written, once, whatever else is written of its attempt: a stop of the turn first, of its first attempt and of a later one, or that the attempt was heard to run. So the turn reaches its limit four hours after its first claim.
///
/// Scenario: each line at noon, a turn is stopped, the pool having claimed its attempt that runs, though no line says so: once at its first attempt, and once at its second, the first claimed and crashed; and once its first attempt is heard to run, with no line of its claim. The claim of that attempt then comes, twice.
///
/// Expected behavior:
/// - the stop of each is written as the turn's stopping;
/// - the first time, the claim is written as it was made, and the second time nothing is;
/// - the turn whose first claim it is had no limit before it, and each then has its limit at four in the afternoon.
#[test]
fn a_claim_that_comes_after_a_stop_is_written_once_and_gives_the_turn_its_limit() {
    let start = started(1, 1, Kind::Build);
    let before = vec![start.clone(), claimed(1, 1), lost(1, 1, Loss::Crashed)];
    let stopped = |a, log: Vec<Event>| match stop_line(&now(&log), &kept(1, a, Attempt::Claimed)) {
        Some(StopLine::Stopping(asked)) => [log, vec![Event::TurnStopping(asked)]].concat(),
        other => panic!("the stop asks no attempt to go: {other:?}"),
    };
    let four_hours_on = Some(at(4 * 60 * 60));

    for (which, a, mut log, limit) in [
        (
            "the first, stopped",
            1,
            stopped(1, vec![start.clone()]),
            None,
        ),
        ("the second, stopped", 2, stopped(2, before), four_hours_on),
        ("the first, heard", 1, vec![start, heard(1, 1)], None),
    ] {
        assert_eq!(now(&log).limit(), limit, "{which}");

        let line = claim_line(&folded(&log).turn, claim(1, a));

        assert_eq!(line, Some(claim(1, a)), "{which}");
        log.extend(line.map(Event::AttemptClaimed));
        assert_eq!(now(&log).limit(), four_hours_on, "{which}");
        assert_eq!(
            claim_line(&folded(&log).turn, claim(1, a)),
            None,
            "{which}, again"
        );
    }
}

/// An attempt that is gone writes its loss where its turn goes on, and its turn's end where the turn ends, and one that is not gone writes nothing.
///
/// Scenario: a turn starts and its attempt 1, claimed, had spent $0.75 when it was last heard of. What becomes of that attempt is asked, each on that run: it crashed, was preempted, is as it was, leaving, and is handed out again. Then on a run whose three attempts crashed, the crash and the preemption of its attempt 4; and on a run whose turn is stopping, the crash of its attempt, and that it went as asked. Last, that the going turn's attempt was withdrawn (of an offer), which its stop writes.
///
/// Expected behavior:
/// - the crash and the preemption of a going turn's first attempt are each written as its loss, so taken, with $0.75, and the run that folds one runs attempt 2, offered, one counted after the crash and none after the preemption;
/// - an attempt that is leaving, handed out again or withdrawn (of an offer) writes nothing;
/// - the fourth crash is written as the turn's end, lost, by attempt 4, and the preemption as a loss;
/// - each of the stopping turn's is written as its end, stopped, by attempt 1, and the run that folds it has settled so.
#[test]
fn an_attempt_that_is_gone_writes_its_loss_or_its_turns_end() {
    let going = vec![started(1, 1, Kind::Build), claimed(1, 1)];
    let worn = vec![
        started(1, 1, Kind::Build),
        lost(1, 1, Loss::Crashed),
        lost(1, 2, Loss::Crashed),
        lost(1, 3, Loss::Crashed),
        claimed(1, 4),
    ];
    let stopped = vec![started(1, 1, Kind::Build), claimed(1, 1), stopping(1, 1)];
    let gone = |log: &[Event], a: u32, afterwards| {
        let turn_now = folded(log).turn;
        let kept = reported(1, a, 750_000);
        gone_line(&turn_now, turn(1), attempt(a), afterwards, Some(&kept))
    };
    let loss = |a: u32, how| {
        GoneLine::Lost(AttemptLost {
            turn: turn(1),
            attempt: attempt(a),
            how: Open::Known(how),
            spend: Some(cents(75)),
        })
    };

    for (how, counted) in [(Loss::Crashed, 1), (Loss::Preempted, 0)] {
        let line = gone(&going, 1, Afterwards::Gone(how));

        assert_eq!(line, Some(loss(1, how)));
        let mut log = going.clone();
        log.push(written(line));
        assert_eq!(
            place(&now(&log)),
            (attempt(2), LoggedAttempt::Offered, counted, Phase::Going)
        );
    }
    for afterwards in [
        Afterwards::Is(Attempt::Leaving),
        Afterwards::HandedAgain,
        Afterwards::Withdrawn,
    ] {
        assert_eq!(gone(&going, 1, afterwards), None, "{afterwards:?}");
    }
    assert_eq!(
        gone(&worn, 4, Afterwards::Gone(Loss::Crashed)),
        Some(GoneLine::Ended(end(4, Ending::Lost, 75)))
    );
    assert_eq!(
        gone(&worn, 4, Afterwards::Gone(Loss::Preempted)),
        Some(loss(4, Loss::Preempted))
    );
    for afterwards in [Afterwards::Gone(Loss::Crashed), Afterwards::Stopped] {
        let line = gone(&stopped, 1, afterwards);

        assert_eq!(
            line,
            Some(GoneLine::Ended(end(1, Ending::Stopped, 75))),
            "{afterwards:?}"
        );
        let mut log = stopped.clone();
        log.push(written(line));
        assert_eq!(
            settled(&log),
            (Open::Known(Ending::Stopped), cents(75).usd_micros)
        );
    }
}

/// A loss whose spend is not known is written as not known, and never as nothing spent.
///
/// Scenario: a turn starts, a pool claims its first attempt, and that crashes, what it spent not known.
///
/// Expected behavior:
/// - the loss names no spend.
#[test]
fn a_loss_whose_spend_is_not_known_is_written_as_not_known() {
    let log = [started(1, 1, Kind::Build), claimed(1, 1)];

    let line = gone_line(
        &folded(&log).turn,
        turn(1),
        attempt(1),
        Afterwards::Gone(Loss::Crashed),
        Some(&kept(1, 1, Attempt::Claimed)),
    );

    assert_eq!(
        line,
        Some(GoneLine::Lost(AttemptLost {
            turn: turn(1),
            attempt: attempt(1),
            how: Open::Known(Loss::Crashed),
            spend: None,
        }))
    );
}

/// Returns the event of `line`, what an attempt that is gone writes.
pub(super) fn written(line: Option<GoneLine>) -> Event {
    match line {
        Some(GoneLine::Lost(lost)) => Event::AttemptLost(lost),
        Some(GoneLine::Ended(ended)) => Event::TurnEnded(ended),
        None => panic!("the attempt writes nothing"),
    }
}

/// What is learned of an attempt that the card's turn does not run writes nothing, so that an attempt is lost once, and an ended turn ends once.
///
/// Scenario: that attempt 1 of turn 1 crashed is learned on a run on which no turn ran, on one whose turn 1 ended, on one whose turn 1 runs attempt 2, since its first was lost already, and on one that runs turn 2.
///
/// Expected behavior:
/// - none writes a line.
#[test]
fn what_is_learned_of_an_attempt_that_does_not_run_writes_nothing() {
    let start = started(1, 1, Kind::Build);
    let over = ended(1, 1, Ending::Stopped);
    let logs = [
        ("no turn ran", vec![]),
        ("turn 1 ended", vec![start.clone(), over.clone()]),
        (
            "attempt 1 was lost",
            vec![start.clone(), lost(1, 1, Loss::Crashed)],
        ),
        ("turn 2 runs", vec![start, over, started(2, 1, Kind::Build)]),
    ];

    for (said, log) in logs {
        let learned = gone_line(
            &folded(&log).turn,
            turn(1),
            attempt(1),
            Afterwards::Gone(Loss::Crashed),
            None,
        );
        assert_eq!(learned, None, "{said}");
    }
}

/// A stop ends the turn of an attempt that is still offered, and asks a claimed one to go, once, whatever the run says of the attempt.
///
/// Scenario: a turn starts, and its first attempt, which had spent $0.75, crashes, so that the run has its second offered. The turn is stopped where that attempt is kept as offered, and as claimed, started and leaving, though no line (of the log) says so yet. Then the run folds the stopping, and the turn is stopped again, its attempt claimed, started and leaving.
///
/// Expected behavior:
/// - the stop of the offered attempt is the turn's end, stopped, by attempt 2, at $0.75, and the run that folds it has settled so;
/// - the stop of each of the others is the turn's stopping, asked of attempt 2, and the run that folds it is stopping, the attempt leaving;
/// - no stop of the stopping turn writes a line.
#[test]
fn a_stop_ends_an_offered_attempts_turn_and_asks_a_claimed_one_to_go_once() {
    let log = vec![
        started(1, 1, Kind::Build),
        lost_spending(1, 1, Loss::Crashed, 750_000),
    ];
    let running = now(&log);
    let then = |event| [log.clone(), vec![event]].concat();
    let claimed_ones = [Attempt::Claimed, Attempt::Started, Attempt::Leaving];

    let over = end(2, Ending::Stopped, 75);
    assert_eq!(
        stop_line(&running, &kept(1, 2, Attempt::Offered)),
        Some(StopLine::Ended(over.clone()))
    );
    assert_eq!(
        settled(&then(Event::TurnEnded(over))),
        (Open::Known(Ending::Stopped), cents(75).usd_micros)
    );
    let asked = TurnStopping {
        turn: turn(1),
        attempt: attempt(2),
    };
    for is in claimed_ones {
        assert_eq!(
            stop_line(&running, &kept(1, 2, is)),
            Some(StopLine::Stopping(asked.clone())),
            "{is:?}"
        );
    }
    let stopping = now(&then(Event::TurnStopping(asked)));
    assert_eq!(
        place(&stopping),
        (
            attempt(2),
            LoggedAttempt::Leaving(ClaimLine::Unwritten),
            1,
            Phase::Stopping
        )
    );
    for is in claimed_ones {
        assert_eq!(stop_line(&stopping, &kept(1, 2, is)), None, "{is:?}");
    }
}

/// A stop whose kept attempt is not the one that the run runs writes nothing, wherever that attempt is.
///
/// Scenario: a turn starts, and its first attempt crashes, so that its second runs. The turn is stopped where the attempt kept is still its first, and where it is the second of the turn 2, each kept as offered and as claimed.
///
/// Expected behavior:
/// - none writes a line.
#[test]
fn a_stop_of_an_attempt_that_does_not_run_writes_nothing() {
    let running = now(&[started(1, 1, Kind::Build), lost(1, 1, Loss::Crashed)]);

    for (n, a) in [(1, 1), (2, 2)] {
        for is in [Attempt::Offered, Attempt::Claimed] {
            assert_eq!(stop_line(&running, &kept(n, a, is)), None, "{n} {a} {is:?}");
        }
    }
}

/// A turn at its limit is ended over its deadline by its attempt that runs, going or stopping.
///
/// Scenario: a turn starts and a pool claims its first attempt; its line at the limit is asked, and asked again once the turn is stopping, the attempt having spent $0.50.
///
/// Expected behavior:
/// - each is the turn's end over its deadline, by attempt 1, at $0.50.
#[test]
fn a_turn_at_its_limit_is_ended_over_its_deadline() {
    let mut log = vec![started(1, 1, Kind::Build), claimed(1, 1)];
    let expected = end(1, Ending::OverDeadline, 50);

    let going = limit_line(&now(&log), Some(cents(50)));
    log.push(stopping(1, 1));
    let stopping = limit_line(&now(&log), Some(cents(50)));

    assert_eq!([going, stopping], [expected.clone(), expected]);
}

/// The end of a turn costs what every attempt of it spent: the sum of what its lost attempts had spent, and what its last had, where that is known.
///
/// Scenario: a turn starts; its first attempt lapses, having spent $0.75, its second is preempted, naming no spend, and its third is claimed. The third is ended at the turn's limit having spent $1.25, and again where what it spent is not known; and it crashes on a stopping turn, having spent $1.25.
///
/// Expected behavior:
/// - at the limit the turn cost $2.00, and $0.75 where the third's spend is not known;
/// - the stopping turn's end cost $2.00.
#[test]
fn an_end_costs_what_every_attempt_of_its_turn_spent() {
    let mut log = vec![
        started(1, 1, Kind::Build),
        lost_spending(1, 1, Loss::Lapsed, 750_000),
        lost(1, 2, Loss::Preempted),
        claimed(1, 3),
    ];
    let running = now(&log);

    let known = limit_line(&running, Some(cents(125)));
    let unknown = limit_line(&running, None);
    log.push(stopping(1, 3));
    let crashed = gone_line(
        &folded(&log).turn,
        turn(1),
        attempt(3),
        Afterwards::Gone(Loss::Crashed),
        Some(&reported(1, 3, 1_250_000)),
    );

    assert_eq!((known.spend, unknown.spend), (cents(200), cents(75)));
    assert_eq!(crashed, Some(GoneLine::Ended(end(3, Ending::Stopped, 200))));
}

/// The end of a turn whose attempt is gone counts what its lost attempts spent, whichever way the attempt went: as its stopping turn asked, or lost past what a turn survives.
///
/// Scenario: a turn starts and its first attempt crashes, having spent $0.75. Its second is asked to stop, and goes as asked, having spent $1.25. On another run the second and the third crash too, naming no spend, and the fourth crashes, having spent $1.25.
///
/// Expected behavior:
/// - each is the turn's end, at $2.00: stopped by attempt 2, and lost by attempt 4.
#[test]
fn an_end_as_asked_or_lost_counts_what_the_lost_attempts_spent() {
    let first = vec![
        started(1, 1, Kind::Build),
        lost_spending(1, 1, Loss::Crashed, 750_000),
    ];
    let asked = [first.clone(), vec![claimed(1, 2), stopping(1, 2)]].concat();
    let worn = [
        first,
        vec![
            lost(1, 2, Loss::Crashed),
            lost(1, 3, Loss::Crashed),
            claimed(1, 4),
        ],
    ]
    .concat();

    for (log, a, afterwards, how) in [
        (&asked, 2, Afterwards::Stopped, Ending::Stopped),
        (&worn, 4, Afterwards::Gone(Loss::Crashed), Ending::Lost),
    ] {
        let line = gone_line(
            &folded(log).turn,
            turn(1),
            attempt(a),
            afterwards,
            Some(&reported(1, a, 1_250_000)),
        );

        assert_eq!(
            line,
            Some(GoneLine::Ended(end(a, how, 200))),
            "{afterwards:?}"
        );
    }
}
