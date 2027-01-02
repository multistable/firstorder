// SPDX-License-Identifier: Apache-2.0
//! A pause of the organisation as a running turn meets it: the next report of its attempt is answered to stop, by the unit that keeps the report, whether an engine runs or not and however close the two come; and the attempt, which that report marked as stopped, is counted once, whichever of its turn host, its runner (of a pool) and the engine tells its end first.

use std::convert::identity;

use board_ports::suite::Stores as _;
use board_ports::{Arrival, Inbox as _, Store as _};
use flow_application::{Advanced, Turned};
use flow_ports::Readers as _;
use pg::Transaction;
use serde_json::{Value, json};
use wire::access::Kind;
use wire::board::Seq;
use wire::flow::{
    AttemptArrival, AttemptNumber, AttemptRef, Ending, ReturnedLoss, StartedArrival, TurnNumber,
    TurnStopping,
};
use wire::log::Event;

use super::super::advance::kept_back;
use super::super::arrivals::ended::over;
use super::super::arrivals::reference;
use super::super::turns::{Program, kinds};
use super::super::{at, card as named};
use super::met::TWO_WAIT;
use super::{answered, claimed, end, not_live, posted, refusal, report, token_of};
use crate::asking::Known;

/// Returns the answer to a report whose attempt is to stop, and is given no token.
fn stops() -> (u16, Value) {
    answered("report", &json!({ "stop": true }))
}

/// Returns the first attempt of the turn 2 of the card 1.
fn second_turn() -> AttemptRef {
    AttemptRef {
        turn: TurnNumber::FIRST.next(),
        ..reference(1, 1)
    }
}

/// A pause stops a running turn by the answer to its next report, with no engine at work, and for good: a report after the resume is told to stop too. The turn ends, stopped, by its turn host's word, and once the organisation is resumed the card's next turn begins.
///
/// Scenario: a card's turn is begun and claimed, and the claim taken. The attempt is reported on at $0.10; the organisation is paused; the attempt is reported on at $0.20, its pool calls, naming it, and its card is asked for; the organisation is resumed; and the attempt is reported on at $0.30, and says that it stopped, at that. No engine did anything since the claim was taken. It now takes what was told and advances the card, and the pool calls, naming none.
///
/// Expected behavior:
/// - the first report is told to go on, and the other two to stop, with no token;
/// - the pool is told to remove the attempt, as stopped, and the read of the card is 409 `not_live`, `stopped`;
/// - the engine writes `attempt.started`, and that the turn ended, stopped, at $0.30;
/// - the turn 2 begins, and the pool is handed its attempt 1.
#[tokio::test]
async fn a_pause_stops_a_running_turn_by_its_next_report_with_no_engine_at_work() {
    let (mut program, _, card, claim) = claimed().await;
    program.takes(card).await;
    let (own, one) = (token_of(&claim), reference(1, 1));

    let first = report(None, 10);
    let mut told = vec![program.tells(&claim, &own, "report", &first).await];
    program.paused().await;
    let second = report(None, 20);
    told.push(program.tells(&claim, &own, "report", &second).await);
    let removes = program.claims(&[one]).await;
    let read = program.reads(&claim).await;
    program.resumed().await;
    let third = report(None, 30);
    told.push(program.tells(&claim, &own, "report", &third).await);
    let said = end("stopped", 30, None);
    let ended = program.tells(&claim, &own, "end", &said).await;
    let wrote = program.takes(card).await;
    let next = program.advances(card).await;
    let handed = program.hands(&[]).await;
    program.both.remove().await;

    let goes_on = answered("report", &json!({ "stop": false }));
    assert_eq!(told, [goes_on, stops(), stops()]);
    assert_eq!((removes.claims, removes.stopped), (vec![], vec![one]));
    assert_eq!(refusal(&read), not_live("stopped"));
    assert_eq!(ended, answered("end", &json!({})));
    assert_eq!(kinds(&wrote), ["attempt.started", "turn.ended"]);
    assert_eq!(wrote[1], over(1, Ending::Stopped, 30, None));
    assert_eq!(next, Advanced::Turned(Turned::Began(second_turn())));
    assert_eq!(handed, [second_turn()]);
}

/// A report that comes as a pause is being kept waits for it, and is told to stop: no report is told to go on by a read that is older than a pause that was kept. Where it is the attempt's first, the attempt is told as heard by it all the same, since it is kept before the attempt is marked as stopped.
///
/// Scenario: a card's turn is begun and claimed, and the claim taken. A unit pauses the organisation, and stays open; the attempt is reported on for the first time, and once that waits, or is answered, the unit is kept. What is unlogged of the card is read, and the pool calls, naming the attempt.
///
/// Expected behavior:
/// - the report is told to stop, and its pool is told to remove the attempt, as stopped;
/// - the attempt is told as having reported at that report's time.
#[tokio::test]
async fn a_report_that_meets_a_pause_being_kept_is_told_to_stop() {
    let (mut program, _, card, claim) = claimed().await;
    program.takes(card).await;
    let (own, said) = (token_of(&claim), report(None, 40));

    program.seconds += 2;
    let (unit, _) = program.both.paused_open(program.seconds - 1).await;
    let endpoints = program.hosts(program.seconds, Known::new(), identity);
    let mut reporting = Box::pin(posted(endpoints, &claim, &own, "report", &said));
    let answer = tokio::select! {
        biased;
        answer = &mut reporting => Some(answer),
        () = program.both.empty.waiting() => None,
    };
    let kept = program.both.board(program.seconds).finish(unit).await;
    let told = match answer {
        Some(told) => told,
        None => reporting.await,
    };
    let reported = at(program.seconds);
    let unit = program.both.board(program.seconds).begin().await.unwrap();
    let unlogged = program.both.attempts().unlogged(unit, card).await;
    let heard = unlogged.unwrap().1.reported.map(|last| last.at);
    let removes = program.claims(&[reference(1, 1)]).await.stopped;
    program.both.remove().await;

    assert_eq!(kept, Ok(()));
    assert_eq!(told, stops());
    assert_eq!(removes, [reference(1, 1)]);
    assert_eq!(heard, Some(reported));
}

/// Keeps in a unit of `program`'s that the attempt of another card was heard to run, and returns the unit open: until it is finished, no other unit keeps an arrival, so that an attempt's first report waits once it has read all that it reads.
async fn holds_the_inbox(program: &Program) -> Transaction {
    let board = program.both.board(program.seconds);
    let other = AttemptArrival::Started(StartedArrival {
        card: named(9),
        turn: TurnNumber::FIRST,
        attempt: AttemptNumber::FIRST,
    });
    let arrivals = [Arrival::of_attempt(other, None)];
    let unit = board.begin().await.unwrap();
    board.keep_arrivals(unit, &arrivals).await.unwrap()
}

/// A pause that comes as a report is being kept waits for it: the pause is kept only after the report that was told to go on, and the next report is told to stop.
///
/// Scenario: a card's turn is begun and claimed, and the claim taken. A unit keeps an arrival of another card's, and stays open, for which the attempt's first report waits, its unit open. The organisation is paused meanwhile, and once that waits too, or is done, the unit of the arrival is kept. The attempt is reported on again.
///
/// Expected behavior:
/// - the pause is not done while the first report's unit is open;
/// - the first report is told to go on, and the second to stop.
#[tokio::test]
async fn a_pause_that_meets_a_report_being_kept_waits_for_it() {
    let (mut program, _, card, claim) = claimed().await;
    program.takes(card).await;
    let (own, said) = (token_of(&claim), report(None, 40));

    let held = holds_the_inbox(&program).await;
    program.seconds += 2;
    let endpoints = program.hosts(program.seconds - 1, Known::new(), identity);
    let mut reporting = Box::pin(posted(endpoints, &claim, &own, "report", &said));
    tokio::select! {
        biased;
        answer = &mut reporting => panic!("the report waited for no unit: {answer:?}"),
        () = program.both.empty.waiting() => {}
    }
    let (early, first) = {
        let mut pausing = Box::pin(program.both.paused(program.seconds));
        let early = tokio::select! {
            biased;
            pause = &mut pausing => Some(pause.line),
            met = program.both.empty.kept(TWO_WAIT) => {
                met.unwrap();
                None
            }
        };
        let kept = program.both.board(program.seconds).finish(held).await;
        kept.unwrap();
        let first = reporting.await;
        if early.is_none() {
            pausing.await;
        }
        (early, first)
    };
    let again = report(None, 50);
    let second = program.tells(&claim, &own, "report", &again).await;
    program.both.remove().await;

    assert_eq!(early, None, "the pause waited for no report");
    let goes_on = answered("report", &json!({ "stop": false }));
    assert_eq!([first, second], [goes_on, stops()]);
}

/// One that tells the program that a stopped attempt goes, or went.
#[derive(Clone, Copy)]
enum Tells {
    /// Its turn host, which says that it stopped, at $0.30.
    Host,
    /// Its runner (of a pool), which returns it, crashed.
    Runner,
    /// The engine, which advances the card.
    Engine,
}

/// What came of a stopped attempt whose end three told.
struct Told {
    /// Each line that was written on the card after the attempt was marked as stopped, with its cause, until the organisation was resumed.
    wrote: Vec<(Option<Seq>, Event)>,
    /// What the engine's advance answered under the pause.
    advanced: Advanced,
    /// The number of the pause's line.
    pause: Seq,
    /// What the next advance answered, once the organisation was resumed.
    next: Advanced,
}

/// Has the attempt of a card's turn reported on at $0.10, which the engine takes, and at $0.30 once the organisation is paused, which marks it as stopped; then has each of `tellers` tell its end in turn, the engine taking what arrived after each; and resumes the organisation and advances the card. Returns what came of it.
async fn told_by(tellers: [Tells; 3]) -> Told {
    let (mut program, _, card, claim) = claimed().await;
    program.takes(card).await;
    let own = token_of(&claim);
    let first = report(None, 10);
    program.tells(&claim, &own, "report", &first).await;
    program.takes(card).await;
    let pause = program.paused().await.line;
    let last = report(None, 30);
    let marked = program.tells(&claim, &own, "report", &last).await;
    assert_eq!(marked, stops());
    let before = program.both.entries(card).await.len();

    let mut advanced = None;
    for teller in tellers {
        match teller {
            Tells::Host => {
                let said = end("stopped", 30, None);
                let ended = program.tells(&claim, &own, "end", &said).await;
                assert_eq!(ended, answered("end", &json!({})));
            }
            Tells::Runner => {
                let one = reference(1, 1);
                program.returns(one, ReturnedLoss::Crashed).await;
            }
            Tells::Engine => advanced = Some(program.advances(card).await),
        }
        program.takes(card).await;
    }
    let entries = program.both.entries(card).await.into_iter().skip(before);
    let wrote = entries.map(|entry| (entry.cause, entry.event)).collect();
    program.resumed().await;
    let next = program.advances(card).await;
    program.both.remove().await;
    Told {
        wrote,
        advanced: advanced.unwrap(),
        pause,
        next,
    }
}

/// A stopped attempt whose turn host tells its end first is counted once, by that: its runner's return and the engine's step after it write nothing.
///
/// Scenario: the organisation is paused, and the attempt of a card's turn is reported on at $0.30, which marks it as stopped. Its turn host says that it stopped, at that; its runner returns it, crashed; and the engine advances the card, and once more after the organisation is resumed.
///
/// Expected behavior:
/// - one line is written, that the turn ended, stopped, at $0.30;
/// - the first advance leaves the beginning of the turn 2, since the organisation is paused, and the second begins it.
#[tokio::test]
async fn a_stopped_attempt_whose_host_tells_its_end_first_is_counted_once() {
    let told = told_by([Tells::Host, Tells::Runner, Tells::Engine]).await;

    assert_eq!(told.wrote, [(None, over(1, Ending::Stopped, 30, None))]);
    let second = TurnNumber::FIRST.next();
    assert_eq!(told.advanced, kept_back(second, Kind::Build));
    assert_eq!(told.next, Advanced::Turned(Turned::Began(second_turn())));
}

/// A stopped attempt that its runner (of a pool) returns first, crashed, is counted once, as stopped and as no loss, at what its last report said: its turn host's end and the engine's step after it write nothing.
///
/// Scenario: the organisation is paused, and the attempt of a card's turn is reported on at $0.30, which marks it as stopped. Its runner returns it, crashed; its turn host says that it stopped; and the engine advances the card, and once more after the organisation is resumed.
///
/// Expected behavior:
/// - one line is written, that the turn ended, stopped, at $0.30, and none that the attempt was lost;
/// - the first advance leaves the beginning of the turn 2, since the organisation is paused, and the second begins it.
#[tokio::test]
async fn a_stopped_attempt_whose_runner_tells_its_end_first_is_counted_once_and_as_no_loss() {
    let told = told_by([Tells::Runner, Tells::Host, Tells::Engine]).await;

    assert_eq!(told.wrote, [(None, over(1, Ending::Stopped, 30, None))]);
    let second = TurnNumber::FIRST.next();
    assert_eq!(told.advanced, kept_back(second, Kind::Build));
    assert_eq!(told.next, Advanced::Turned(Turned::Began(second_turn())));
}

/// A stopped attempt whose turn the engine stops first is counted once, by its turn host's end after it: the engine writes that the turn is stopping, for the organisation's pause, and the runner's return writes nothing.
///
/// Scenario: the organisation is paused, and the attempt of a card's turn is reported on at $0.30, which marks it as stopped. The engine advances the card; the attempt's turn host says that it stopped, at that; and its runner returns it, crashed. The organisation is resumed, and the card advanced.
///
/// Expected behavior:
/// - the advance asks the attempt to go, and writes `turn.stopping`, whose cause is the line of the pause;
/// - one line more is written, that the turn ended, stopped, at $0.30;
/// - the last advance begins the turn 2.
#[tokio::test]
async fn a_stopped_attempt_whose_turn_the_engine_stops_first_is_counted_once() {
    let told = told_by([Tells::Engine, Tells::Host, Tells::Runner]).await;

    let one = reference(1, 1);
    let stopping = Event::TurnStopping(TurnStopping {
        turn: one.turn,
        attempt: one.attempt,
    });
    let ended = over(1, Ending::Stopped, 30, None);
    assert_eq!(told.wrote, [(Some(told.pause), stopping), (None, ended)]);
    assert_eq!(told.advanced, Advanced::Turned(Turned::Stopping(one)));
    assert_eq!(told.next, Advanced::Turned(Turned::Began(second_turn())));
}
