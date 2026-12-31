// SPDX-License-Identifier: Apache-2.0
//! What becomes of what a turn host tells where it meets another unit, or its answer never comes: two reports of one attempt at once, an attempt that another unit holds for too long, and a front that dies between what it kept and its answer.

use std::convert::identity;
use std::time::Duration;

use board_ports::Store as _;
use board_ports::suite::{Twist, Twisted};
use flow_application::Taking;
use flow_ports::TurnHosts as _;
use pg::{Timeouts, Transaction};
use serde_json::json;
use wire::board::Seq;
use wire::flow::Ending;

use super::super::arrivals::ended::over;
use super::super::arrivals::{reference, taken};
use super::super::turns::{Program, kinds};
use super::{answered, claimed, claimed_with, end, posted, refusal, report, token_of};
use crate::asking::Known;

/// Returns once two sessions of the database wait for a lock that another holds, as the server's own table of locks says, and fails where none did in 400 asks with a pause of 5 ms between two.
pub(super) const TWO_WAIT: &str = "DO $$ BEGIN
    FOR asked IN 1..400 LOOP
        IF (SELECT count(*) FROM pg_stat_activity
            WHERE datname = current_database() AND cardinality(pg_blocking_pids(pid)) > 0) = 2
        THEN RETURN; END IF;
        PERFORM pg_sleep(0.005);
        PERFORM pg_stat_clear_snapshot();
    END LOOP;
    RAISE EXCEPTION 'no two sessions came to wait for a lock';
END $$";

impl Program {
    /// Begins a unit that shares the attempt 1 of the card 1, as the read of its order does, and returns it: it holds the attempt until it is finished.
    async fn sharing(&self) -> Transaction {
        let unit = self.both.board(self.seconds).begin().await.unwrap();
        let attempts = self.both.attempts();
        let shared = attempts.share_attempt(unit, reference(1, 1)).await;
        shared.unwrap().0
    }

    /// Finishes `unit`, which wrote nothing.
    async fn lets_go(&self, unit: Transaction) {
        self.both.board(self.seconds).finish(unit).await.unwrap();
    }
}

/// Two reports of one attempt at once are each taken, one after the other: each takes the attempt alone from its start, so that neither holds what the other waits for.
///
/// Scenario: a card's turn is begun and claimed, and the claim taken. A unit that only reads shares the attempt. Two reports are made at once, at $0.40 and at $0.70, and once both wait the unit is let go. Then the attempt says that it failed, at $0.50, and the engine takes what was told.
///
/// Expected behavior:
/// - both reports are told to go on;
/// - the engine writes `attempt.started` once, and that the turn ended at $0.70, the greater of the two.
#[tokio::test]
async fn two_reports_of_one_attempt_at_once_are_each_taken() {
    let (mut program, _, card, claim) = claimed().await;
    program.takes(card).await;
    let own = token_of(&claim);

    let unit = program.sharing().await;
    program.seconds += 1;
    let (less, more) = (report(None, 40), report(None, 70));
    let reports = [&less, &more].map(|said| {
        let endpoints = program.hosts(program.seconds, Known::new(), identity);
        posted(endpoints, &claim, &own, "report", said)
    });
    let [first, second] = reports;
    let letting_go = async {
        program.both.empty.kept(TWO_WAIT).await.unwrap();
        program.lets_go(unit).await;
    };
    let (first, second, ()) = tokio::join!(first, second, letting_go);
    let said = end("failed", 50, None);
    let ended = program.tells(&claim, &own, "end", &said).await;
    let wrote = program.takes(card).await;
    program.both.remove().await;

    let goes_on = answered("report", &json!({ "stop": false }));
    assert_eq!([first, second], [goes_on.clone(), goes_on]);
    assert_eq!(ended.0, 200);
    assert_eq!(kinds(&wrote), ["attempt.started", "turn.ended"]);
    assert_eq!(wrote[1], over(1, Ending::Failed, 70, None));
}

/// A report or an end that waits for its attempt for longer than a lock is waited for is refused `busy`, so that it is told again, and keeps nothing.
///
/// Scenario: a card's turn is begun and claimed, and the claim taken, on a database whose units wait for a lock for 200 ms. A unit that only reads shares the attempt, while the attempt is reported on and says that it failed, at $5.00 each. Once the unit is let go it is reported on at $0.10, and says that it failed, at that.
///
/// Expected behavior:
/// - the first two are 503 `busy`;
/// - the last two are taken, and the engine writes that the attempt was heard to run, and that the turn ended at $0.10.
#[tokio::test]
async fn what_waits_too_long_for_its_attempt_is_told_to_ask_again_and_keeps_nothing() {
    let short = Timeouts {
        lock: Duration::from_millis(200),
        idle: Duration::from_secs(10),
    };
    let (mut program, _, card, claim) = claimed_with(short).await;
    program.takes(card).await;
    let own = token_of(&claim);
    let both = |spent| {
        [
            ("report", report(None, spent)),
            ("end", end("failed", spent, None)),
        ]
    };

    let unit = program.sharing().await;
    let mut held = Vec::new();
    for (act, said) in both(500) {
        let endpoints = program.hosts(program.seconds, Known::new(), identity);
        held.push(posted(endpoints, &claim, &own, act, &said).await);
    }
    program.lets_go(unit).await;
    program.both.until_free().await;
    let mut free = Vec::new();
    for (act, said) in both(10) {
        free.push(program.tells(&claim, &own, act, &said).await.0);
    }
    let wrote = program.takes(card).await;
    program.both.remove().await;

    let refused: Vec<_> = held.iter().map(refusal).collect();
    assert_eq!(refused, [(503, "busy", ""); 2]);
    assert_eq!(free, [200; 2]);
    assert_eq!(kinds(&wrote), ["attempt.started", "turn.ended"]);
    assert_eq!(wrote[1], over(1, Ending::Failed, 10, None));
}

/// An end that names a line waits for no lock of its card, whoever holds it and for however long: what the line is held against is read as the engine takes the end.
///
/// Scenario: a card's turn is begun and claimed, and the claim taken. A unit locks the card, as a person's act does, and while it does the attempt says that its work is done, at $0.50, its session having read through the line 9,000. The unit is let go, and the engine takes what was told.
///
/// Expected behavior:
/// - the end is taken while the card is locked;
/// - the turn's end names the line of the turn's start.
#[tokio::test]
async fn an_end_that_names_a_line_waits_for_no_lock_of_its_card() {
    let (mut program, _, card, claim) = claimed().await;
    let start = program.both.last_line(1).await;
    program.takes(card).await;

    let unit = program.both.locked(program.seconds, &[card]).await;
    program.seconds += 1;
    let endpoints = program.hosts(program.seconds, Known::new(), identity);
    let said = end("completed", 50, Seq::new(9_000));
    let ended = posted(endpoints, &claim, &token_of(&claim), "end", &said).await;
    program.lets_go(unit).await;
    let wrote = program.takes(card).await;
    program.both.remove().await;

    assert_eq!(ended, answered("end", &json!({})));
    assert_eq!(wrote, [over(1, Ending::Completed, 50, start)]);
}

/// What a turn host tells is kept though the front dies before it answers; told again of another front it is answered as it would have been the first time, and nothing is kept of it twice: the first end that is kept is the one that counts, whatever the second says.
///
/// Scenario: a card's turn is begun and claimed, and the claim taken. A report is told a front whose connection to its store goes as its unit was kept, and told again of one that stands; and the engine takes twice. So is an end: the first says that the turn failed, at $0.50, and the second that its work is done, at $0.60. Once the engine took it, the end is told a third time, and the engine takes once more.
///
/// Expected behavior:
/// - of each, the first is 503 `busy`, which says that it may have been kept, and the second is answered;
/// - each time, the engine takes one arrival, and then finds none;
/// - the lines are `attempt.started` and `turn.ended`, failed, at $0.50;
/// - the third end is answered, and nothing arrived of it.
#[tokio::test]
async fn what_is_told_again_since_the_front_died_before_its_answer_is_kept_once() {
    let (mut program, _, card, claim) = claimed().await;
    program.takes(card).await;
    let (own, lines) = (token_of(&claim), program.both.entries(card).await.len());

    let (mut answers, mut took) = (Vec::new(), Vec::new());
    let said_twice = [
        ("report", report(None, 40), report(None, 40)),
        ("end", end("failed", 50, None), end("completed", 60, None)),
    ];
    for (act, first, again) in &said_twice {
        program.seconds += 1;
        let dies = program.hosts(program.seconds, Known::new(), |board| {
            Twisted::new(board, Twist::KeptThenLost)
        });
        let lost = posted(dies, &claim, &own, act, first).await;
        answers.push((lost, program.tells(&claim, &own, act, again).await));
        took.push([program.takes_next().await, program.takes_next().await]);
    }
    let last = &said_twice[1].2;
    let third = program.tells(&claim, &own, "end", last).await;
    let after = program.takes_next().await;
    let entries = program.both.entries(card).await.into_iter().skip(lines);
    let wrote: Vec<_> = entries.map(|entry| entry.event).collect();
    program.both.remove().await;

    let taken_in = "The store did not answer in time, or the connection to it went, so the call may have been kept, or not.";
    for (lost, _) in &answers {
        assert_eq!(refusal(lost), (503, "busy", ""));
        assert_eq!(lost.1["error"]["message"], taken_in);
    }
    let again: Vec<_> = answers.into_iter().map(|(_, again)| again).collect();
    let results = [
        answered("report", &json!({ "stop": false })),
        answered("end", &json!({})),
    ];
    assert_eq!(again, results);
    let one = |n| [Ok(taken(n)), Ok(Taking::Nothing)];
    assert_eq!(took, [one(2), one(3)]);
    assert_eq!(third, results[1]);
    assert_eq!(after, Ok(Taking::Nothing));
    assert_eq!(kinds(&wrote), ["attempt.started", "turn.ended"]);
    assert_eq!(wrote[1], over(1, Ending::Failed, 50, None));
}
