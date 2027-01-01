// SPDX-License-Identifier: Apache-2.0
//! Laws 63 to 65: the line (of the log) that says that an attempt was heard to run, and what the word of what ran an attempt that it has ended makes of its turn, which goes or is stopping, whose claim lapsed or did not, and whose attempt a report marked stopped before its log says so.

use firstorder_flow_domain::{
    Afterwards, Attempt, ClaimLine, GoneLine, KeptAttempt, LoggedAttempt, ended_line, gone_line,
    heard_line, lost_line,
};
use serde_json::json;
use wire::Open;
use wire::access::Kind;
use wire::board::{CardId, Seq};
use wire::flow::{AttemptLost, AttemptStarted, EndedArrival, Ending, Loss, TurnEnded};
use wire::log::Event;

use super::lines::{cents, end, settled, written};
use super::now;
use crate::fixtures::{
    attempt, claimed, ended, folded, heard, kept, lost, lost_spending, marked, reported, seq,
    started, stopping, turn,
};

/// Returns an ending that a newer program writes, `newer`.
fn newer() -> Open<Ending> {
    Open::Unknown(json!("newer"))
}

/// Returns the word of what ran the attempt `a` of the tests' first turn that it ended as `how` says, having spent $0.50, its session having read through the line (of the log) numbered 2.
fn told(a: u32, how: impl Into<Open<Ending>>) -> EndedArrival {
    EndedArrival {
        card: CardId::numbered(1),
        turn: turn(1),
        attempt: attempt(a),
        how: how.into(),
        spend: cents(50),
        read_through: Some(seq(2)),
    }
}

/// Returns the line that `told` writes on the card whose log is `log`, where the store has its attempt as `is` says, which reported nothing and was given every line of the log.
fn line(log: &[Event], told: &EndedArrival, is: Attempt) -> Option<GoneLine> {
    let kept = KeptAttempt {
        attempt: told.attempt_ref(),
        ..kept(1, 1, is)
    };
    let given = Seq::new(u64::try_from(log.len()).unwrap());
    ended_line(&folded(log).turn, told, Some(&kept), given)
}

/// That an attempt was heard to run is written once, and only where the card's turn runs that attempt and its log has it as offered or claimed.
///
/// Scenario: that attempt 1 of turn 1 was heard to run is asked of a run whose turn has just started, and of one whose log has the claim of that attempt; each line is folded, and the same is asked again. It is asked too of a run whose turn is stopping; of one on which no turn ran, one whose turn 1 ended, one whose turn 1 runs attempt 2, and one that runs turn 2.
///
/// Expected behavior:
/// - the first two write the line, and the run that folds it has the attempt started, the line of its claim unwritten and written;
/// - asked again, neither writes one, and nor does any other.
#[test]
fn an_attempt_heard_to_run_is_written_once_and_only_where_it_is_offered_or_claimed() {
    let start = started(1, 1, Kind::Build);
    let over = ended(1, 1, Ending::Stopped);
    let word = AttemptStarted {
        turn: turn(1),
        attempt: attempt(1),
    };

    for (mut log, claim) in [
        (vec![start.clone()], ClaimLine::Unwritten),
        (vec![start.clone(), claimed(1, 1)], ClaimLine::Written),
    ] {
        assert_eq!(heard_line(&folded(&log).turn, word), Some(word));
        log.push(heard(1, 1));
        assert_eq!(now(&log).is, LoggedAttempt::Started(claim));
        assert_eq!(heard_line(&folded(&log).turn, word), None);
    }
    for (said, log) in [
        (
            "stopping",
            vec![start.clone(), claimed(1, 1), stopping(1, 1)],
        ),
        ("no turn ran", vec![]),
        ("turn 1 ended", vec![start.clone(), over.clone()]),
        (
            "attempt 1 was lost",
            vec![start.clone(), lost(1, 1, Loss::Crashed)],
        ),
        ("turn 2 runs", vec![start, over, started(2, 1, Kind::Build)]),
    ] {
        assert_eq!(heard_line(&folded(&log).turn, word), None, "{said}");
    }
}

/// A going turn ends as what ran its attempt says, past its limit and in a way that this program does not know too, and though the attempt's claim lapsed; it costs what every attempt of it spent, and only one whose work is done names what its session read.
///
/// Scenario: a turn starts, its first attempt crashes having spent $0.75, and its second is claimed. What ran that says that it ended in each way but stopped and lost, having spent $0.50 and read through the line 2; each is asked where the store has the attempt as claimed, as started, and as leaving, its claim lapsed.
///
/// Expected behavior:
/// - each is written as the turn's end, by attempt 2, as it was told, at $1.25, and the run that folds it has settled so;
/// - the completed one names the line 2, and no other names one.
#[test]
fn a_going_turn_ends_as_what_ran_its_attempt_says() {
    let log = vec![
        started(1, 1, Kind::Build),
        lost_spending(1, 1, Loss::Crashed, 750_000),
        claimed(1, 2),
    ];

    for (how, read_through) in [
        (Ending::Completed.into(), Some(seq(2))),
        (Ending::Failed.into(), None),
        (Ending::OutOfSteps.into(), None),
        (Ending::OutOfMoney.into(), None),
        (Ending::OverDeadline.into(), None),
        (newer(), None),
    ] {
        let over = TurnEnded {
            how: how.clone(),
            read_through,
            ..end(2, Ending::Stopped, 125)
        };
        for is in [Attempt::Claimed, Attempt::Started, Attempt::Leaving] {
            let line = line(&log, &told(2, how.clone()), is);

            assert_eq!(line, Some(GoneLine::Ended(over.clone())), "{how:?} {is:?}");
        }
        let mut then = log.clone();
        then.push(Event::TurnEnded(over));
        assert_eq!(settled(&then), (how, cents(125).usd_micros));
    }
}

/// A stopping turn ends stopped, however what ran its attempt says that it ended, unless its work was done, which it ends as.
///
/// Scenario: a turn starts, its attempt is claimed, and the turn is asked to stop. What ran the attempt says that it ended in each way, having spent $0.50 and read through the line 2.
///
/// Expected behavior:
/// - the completed one is written as the turn's end, completed, and names the line 2;
/// - each other is written as its end, stopped, and names none;
/// - each costs $0.50, and none writes a loss.
#[test]
fn a_stopping_turn_ends_stopped_unless_its_work_was_done() {
    let log = [started(1, 1, Kind::Build), claimed(1, 1), stopping(1, 1)];

    let completed = line(&log, &told(1, Ending::Completed), Attempt::Leaving);
    let others = [
        Ending::Stopped.into(),
        Ending::Failed.into(),
        Ending::OutOfSteps.into(),
        Ending::OutOfMoney.into(),
        Ending::Lost.into(),
        Ending::OverDeadline.into(),
        newer(),
    ]
    .map(|how| line(&log, &told(1, how), Attempt::Leaving));

    let done = TurnEnded {
        read_through: Some(seq(2)),
        ..end(1, Ending::Completed, 50)
    };
    assert_eq!(completed, Some(GoneLine::Ended(done)));
    let stopped = GoneLine::Ended(end(1, Ending::Stopped, 50));
    assert_eq!(others, [(); 7].map(|()| Some(stopped.clone())));
}

/// The end of a turn that completed names the line that its session read through, as what ran its attempt says, and never one past the last that the program gave the attempt; the end of a turn that ended in another way names none.
///
/// Scenario: a turn's attempt was claimed and heard to run, and the last line that it was given is the line 3. What ran it says that its work is done and that its session read through the line 1, the line 3, the line 9, and no line that it names; and that it failed, having read through the line 1.
///
/// Expected behavior:
/// - the ends name the lines 1, 3, 3 and none;
/// - the failed one names none.
#[test]
fn a_turn_that_completed_alone_names_what_its_session_read_and_never_past_what_it_was_given() {
    let log = [started(1, 1, Kind::Build), claimed(1, 1), heard(1, 1)];
    let names = |how: Ending, read_through: Option<u64>| {
        let told = EndedArrival {
            read_through: read_through.map(seq),
            ..told(1, how)
        };
        match line(&log, &told, Attempt::Started) {
            Some(GoneLine::Ended(ended)) => ended.read_through,
            other => panic!("the turn did not end: {other:?}"),
        }
    };

    let completed = [Some(1), Some(3), Some(9), None].map(|read| names(Ending::Completed, read));
    let failed = names(Ending::Failed, Some(1));

    assert_eq!(completed, [Some(seq(1)), Some(seq(3)), Some(seq(3)), None]);
    assert_eq!(failed, None);
}

/// What ran an attempt never takes back what the attempt reported: where its end says less, what it reported is what it cost, whether the end ends the turn or loses the attempt.
///
/// Scenario: a turn starts, its attempt is claimed, and what ran it says that it ended, having spent $0.50: completed, and stopped, though nothing asked it to. Each is asked where the attempt's last report said that it had spent $0.75, and where it said $0.25.
///
/// Expected behavior:
/// - the turn's end and the attempt's loss each name $0.75 where that was reported, and $0.50 where $0.25 was.
#[test]
fn an_end_costs_the_greater_of_what_it_says_and_what_its_attempt_reported() {
    let turn_now = folded(&[started(1, 1, Kind::Build), claimed(1, 1)]).turn;
    let costs = |how: Ending, reported: u64| {
        let kept = KeptAttempt {
            spent: Some(cents(reported).usd_micros),
            ..kept(1, 1, Attempt::Started)
        };
        match ended_line(&turn_now, &told(1, how), Some(&kept), None) {
            Some(GoneLine::Ended(ended)) => Some(ended.spend),
            Some(GoneLine::Lost(lost)) => lost.spend,
            None => None,
        }
    };

    for how in [Ending::Completed, Ending::Stopped] {
        let costs = [75, 25].map(|reported| costs(how, reported));

        assert_eq!(costs, [Some(cents(75)), Some(cents(50))], "{how:?}");
    }
}

/// Returns the line of the loss of the attempt `a`, taken as `how` says, which had spent $0.50, as [`told`] says.
fn loss(a: u32, how: Loss) -> GoneLine {
    GoneLine::Lost(AttemptLost {
        turn: turn(1),
        attempt: attempt(a),
        how: Open::Known(how),
        spend: Some(cents(50)),
    })
}

/// Returns the log of a turn whose first three attempts crashed, and whose fourth is claimed.
fn worn() -> [Event; 5] {
    [
        started(1, 1, Kind::Build),
        lost(1, 1, Loss::Crashed),
        lost(1, 2, Loss::Crashed),
        lost(1, 3, Loss::Crashed),
        claimed(1, 4),
    ]
}

/// An attempt of a going turn that stopped is lost: crashed, which counts, where nothing asked it to, and lapsed, which counts none, where its claim lapsed. The fourth that counts ends the turn, lost.
///
/// Scenario: a turn starts and its attempt is claimed. What ran it says that it stopped, having spent $0.50, where the store has the attempt as claimed, as started, as leaving, and not at all. Then the same of a turn whose first three attempts crashed, by its fourth, claimed and leaving.
///
/// Expected behavior:
/// - each loss names $0.50, and the run that folds one runs attempt 2; it is crashed, with one counted, but for the leaving attempt, lapsed, with none;
/// - the fourth attempt's is the turn's end, lost, at $0.50, where it was claimed, and its loss, lapsed, where it was leaving.
#[test]
fn an_attempt_that_stopped_unasked_is_lost_and_counts_and_one_whose_claim_lapsed_counts_none() {
    let going = vec![started(1, 1, Kind::Build), claimed(1, 1)];
    let worn = worn();
    let stops = |log: &[Event], a, is| line(log, &told(a, Ending::Stopped), is);
    let unkept = ended_line(
        &folded(&going).turn,
        &told(1, Ending::Stopped),
        None,
        Some(seq(2)),
    );

    for (line, how, counted) in [
        (stops(&going, 1, Attempt::Claimed), Loss::Crashed, 1),
        (stops(&going, 1, Attempt::Started), Loss::Crashed, 1),
        (stops(&going, 1, Attempt::Leaving), Loss::Lapsed, 0),
        (unkept, Loss::Crashed, 1),
    ] {
        assert_eq!(line, Some(loss(1, how)));
        let mut log = going.clone();
        log.push(written(line));
        let running = now(&log);
        assert_eq!((running.attempt, running.counted), (attempt(2), counted));
    }
    assert_eq!(
        stops(&worn, 4, Attempt::Claimed),
        Some(GoneLine::Ended(end(4, Ending::Lost, 50)))
    );
    assert_eq!(
        stops(&worn, 4, Attempt::Leaving),
        Some(loss(4, Loss::Lapsed))
    );
}

/// That a turn is lost is the program's word alone: an attempt of a going turn that says so of itself is lost, crashed, which counts, whether or not its claim lapsed, and only the fourth loss that counts ends the turn.
///
/// Scenario: a turn starts and its attempt is claimed. What ran it says that it ended, lost, having spent $0.50, where the store has the attempt as claimed, as started, as leaving, and not at all. Then the same of a turn whose first three attempts crashed, by its fourth, claimed.
///
/// Expected behavior:
/// - each of the first four writes the loss of the attempt 1, crashed, with $0.50, and the run that folds it runs attempt 2, with one counted;
/// - the fourth attempt's is the turn's end, lost, at $0.50.
#[test]
fn an_attempt_that_says_that_it_was_lost_is_lost_crashed_and_ends_no_turn_of_itself() {
    let going = [started(1, 1, Kind::Build), claimed(1, 1)];
    let said = told(1, Ending::Lost);
    let unkept = ended_line(&folded(&going).turn, &said, None, Some(seq(2)));

    let lines = [Attempt::Claimed, Attempt::Started, Attempt::Leaving]
        .map(|is| line(&going, &said, is))
        .into_iter()
        .chain([unkept]);
    for line in lines {
        assert_eq!(line, Some(loss(1, Loss::Crashed)));
        let running = now(&[going.as_slice(), &[written(line)]].concat());
        assert_eq!((running.attempt, running.counted), (attempt(2), 1));
    }
    assert_eq!(
        line(&worn(), &told(4, Ending::Lost), Attempt::Claimed),
        Some(GoneLine::Ended(end(4, Ending::Lost, 50)))
    );
}

/// A turn whose attempt the store keeps as stopped, though no line (of the log) says that it is stopping, ends stopped, whoever tells that the attempt is gone and however they say that it went, and none of it is a loss: a report of a paused organisation's attempt leaves it so until the engine writes the line. Only a turn whose work was done ends completed.
///
/// Scenario: a turn starts, three of its attempts crash and its fourth is claimed; that one reported $0.50, and the report marked it stopped. What ran it says that it ended in each way, having spent $0.50; its runner (of a pool) returns it, taken in each way that a return says and in one that no program knows yet; and its pool no longer lists it.
///
/// Expected behavior:
/// - what ran it says completed: the turn ends completed, by attempt 4, naming the line 2;
/// - each other is the turn's end, stopped, by attempt 4, at $0.50, and names no line.
#[test]
fn an_attempt_kept_as_stopped_ends_its_going_turn_stopped_whoever_tells_that_it_is_gone() {
    let log = worn();
    let turn_now = folded(&log).turn;
    let kept = marked(reported(1, 4, 500_000));
    let ends = |how: Open<Ending>| ended_line(&turn_now, &told(4, how), Some(&kept), Some(seq(5)));
    let returns = |how| lost_line(&turn_now, turn(1), attempt(4), how, Some(&kept));

    let completed = ends(Ending::Completed.into());
    let gone = [
        ends(Ending::Stopped.into()),
        ends(Ending::Failed.into()),
        ends(Ending::Lost.into()),
        ends(newer()),
        returns(Open::Known(Loss::NeverStarted)),
        returns(Open::Known(Loss::Crashed)),
        returns(Open::Known(Loss::Preempted)),
        returns(Open::Known(Loss::Unreachable)),
        returns(Open::Unknown(json!("newer"))),
        gone_line(
            &turn_now,
            turn(1),
            attempt(4),
            Afterwards::Stopped,
            Some(&kept),
        ),
    ];

    let done = TurnEnded {
        read_through: Some(seq(2)),
        ..end(4, Ending::Completed, 50)
    };
    assert_eq!(completed, Some(GoneLine::Ended(done)));
    let stopped = GoneLine::Ended(end(4, Ending::Stopped, 50));
    assert_eq!(gone, [(); 10].map(|()| Some(stopped.clone())));
}

/// The word that an attempt has ended writes nothing where the card's turn does not run that attempt, however it says that it ended, so that a turn ends once.
///
/// Scenario: what ran attempt 1 of turn 1 says that it completed, that it stopped and that it failed, each of a run on which no turn ran, of one whose turn 1 ended, of one whose turn 1 runs attempt 2, and of one that runs turn 2.
///
/// Expected behavior:
/// - none writes a line.
#[test]
fn an_end_of_an_attempt_that_does_not_run_writes_nothing() {
    let start = started(1, 1, Kind::Build);
    let over = ended(1, 1, Ending::Completed);
    let logs = [
        ("no turn ran", vec![]),
        ("turn 1 ended", vec![start.clone(), over.clone()]),
        (
            "attempt 1 was lost",
            vec![start.clone(), lost(1, 1, Loss::Lapsed)],
        ),
        ("turn 2 runs", vec![start, over, started(2, 1, Kind::Build)]),
    ];

    for (said, log) in logs {
        for how in [Ending::Completed, Ending::Stopped, Ending::Failed] {
            let line = line(&log, &told(1, how), Attempt::Leaving);

            assert_eq!(line, None, "{said}, {how:?}");
        }
    }
}
