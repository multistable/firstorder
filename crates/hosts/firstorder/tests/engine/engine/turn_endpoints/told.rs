// SPDX-License-Identifier: Apache-2.0
//! A turn played by what its turn host tells over HTTP, beside an engine and a pool that a test drives by hand: from the offer of its attempt to the line of its end; what the answer to a report says once the attempt is to go, and which token it gives; and what the program holds of an end before the engine takes it.

use std::convert::identity;

use flow_application::{Advanced, Taking, Turned};
use serde_json::json;
use wire::Open;
use wire::board::{CardTaken, Holder, Seq};
use wire::flow::{AttemptLost, Ending, Loss, ReturnedLoss, TurnNumber};
use wire::log::Event;

use super::super::arrivals::ended::{cents, over};
use super::super::arrivals::reference;
use super::super::at;
use super::super::claims::begun;
use super::super::offers::LAPSES_AFTER;
use super::super::turns::kinds;
use super::{answered, claimed, end, handed, not_live, posted, refusal, report, token_of};
use crate::asking::Known;

/// Fails unless the row of the one attempt says what three reports said: what the second said that the turn does, the third's spend, and the time of each, the first's as when the attempt was heard to run.
const REPORTED: &str = "DO $$ BEGIN
    ASSERT (SELECT doing = 'Reading the code.' AND spend = 750000
        AND started_at < doing_at AND doing_at < heard_at FROM attempts);
END $$";

/// A turn is played whole by what its turn host asks and tells: its attempt's order is read by the token of its claim, its reports are kept and the first says that the attempt was heard to run, and its end ends the turn, after which the card's next step is decided.
///
/// Scenario: a card waits to start; the engine begins its turn, a pool claims the attempt, and the engine takes that. The turn host reads the order; it reports three times, that it spent nothing, that it reads the code and spent $0.40, and that it spent $0.75, and the engine takes what each told; and it says that its work is done, at $0.90, having read the card through the turn's own start. The engine takes that, and advances the card.
///
/// Expected behavior:
/// - the order is the claim's, and each report is told to go on, with no token;
/// - the first report writes `attempt.started`, and the other two no line; the row says what the second does and what the third spent;
/// - the end writes `turn.ended`, completed, at $0.90 and through that line, and the card then waits for a line.
#[tokio::test]
async fn a_turn_whose_host_reads_its_order_reports_and_ends_runs_whole() {
    let (mut program, _, card, claim) = claimed().await;
    let start = program.both.last_line(1).await;
    let own = token_of(&claim);
    let mut wrote = vec![kinds(&program.takes(card).await)];

    let order = program.reads(&claim).await;
    let mut answers = Vec::new();
    for said in [
        report(None, 0),
        report(Some("Reading the code."), 40),
        report(None, 75),
    ] {
        answers.push(program.tells(&claim, &own, "report", &said).await);
        wrote.push(kinds(&program.takes(card).await));
    }
    let row = program.both.empty.kept(REPORTED).await;
    let said = end("completed", 90, start);
    let ended = program.tells(&claim, &own, "end", &said).await;
    let last = program.takes(card).await;
    let next = program.advances(card).await;
    program.both.remove().await;

    assert_eq!(order, handed(&claim));
    let goes_on = answered("report", &json!({ "stop": false }));
    assert_eq!(answers, vec![goes_on; 3]);
    let claim_taken = vec!["attempt.claimed", "card.moved"];
    let started = vec!["attempt.started"];
    assert_eq!(wrote, [claim_taken, started, vec![], vec![]]);
    assert_eq!(row, Ok(()));
    assert_eq!(ended, answered("end", &json!({})));
    assert_eq!(last, [over(1, Ending::Completed, 90, start)]);
    assert_eq!(next, Advanced::Waits { until: None });
}

/// A stop of a turn is told by the answer to its next report, and by each after; the report and the end are taken all the same, and the read of the order is not; and the end that follows ends the turn, stopped.
///
/// Scenario: a card's turn is begun and claimed, and the claim taken. The attempt is reported on, and the engine takes that; a person takes the card from the program, and it is reported on; the engine advances the card, and it is reported on twice, last at $0.30. Its order is asked for, and the turn host says that it stopped, at $0.30. The engine takes what was told.
///
/// Expected behavior:
/// - the first two reports are told to go on, since a take alone asks no attempt to go, and the last two to stop;
/// - the order is 409 `not_live`, `stopped`;
/// - the engine writes `attempt.started` of the first report, and of all that comes after `turn.ended` alone, stopped, at $0.30.
#[tokio::test]
async fn a_stop_is_told_by_the_answer_to_a_report_and_the_end_that_follows_is_taken() {
    let (mut program, _, card, claim) = claimed().await;
    program.takes(card).await;
    let own = token_of(&claim);

    let mut answers = vec![
        program
            .tells(&claim, &own, "report", &report(None, 10))
            .await,
    ];
    let started = program.takes(card).await;
    let taken = CardTaken {
        from: Open::Known(Holder::Program),
    };
    program.writes(Event::CardTaken(taken), card).await;
    answers.push(
        program
            .tells(&claim, &own, "report", &report(None, 20))
            .await,
    );
    let marked = program.advances(card).await;
    for spent in [25, 30] {
        let said = report(None, spent);
        answers.push(program.tells(&claim, &own, "report", &said).await);
    }
    let order = program.reads(&claim).await;
    let said = end("stopped", 30, None);
    let ended = program.tells(&claim, &own, "end", &said).await;
    let wrote = program.takes(card).await;
    program.both.remove().await;

    let stopping = Turned::Stopping(reference(1, 1));
    assert_eq!(marked, Advanced::Turned(stopping));
    let [goes_on, stops] = [false, true].map(|stop| answered("report", &json!({ "stop": stop })));
    assert_eq!(answers, [goes_on.clone(), goes_on, stops.clone(), stops]);
    assert_eq!(refusal(&order), not_live("stopped"));
    assert_eq!(ended, answered("end", &json!({})));
    assert_eq!(kinds(&started), ["attempt.started"]);
    assert_eq!(wrote, [over(1, Ending::Stopped, 30, None)]);
}

/// A report says that its attempt's claim was heard of, so that the claim lapses only fifteen minutes after the last; and one that comes once it lapsed is kept, told to stop and given a token anew all the same, so that the attempt may say how it ended, which loses it lapsed where it stopped.
///
/// Scenario: a card's turn is begun and claimed, and the claim taken. Fourteen minutes after, the attempt is reported on at $0.10, and a minute and a half later the engine advances the card; fifteen minutes after the report it advances it again. Then the attempt is reported on at $0.40, its order is asked for, and it says by the token that the report was given that it stopped, at $0.40; and the engine takes what was told.
///
/// Expected behavior:
/// - the first advance waits until fifteen minutes after the report, and the second lapses the claim;
/// - the late report is told to stop, and given a token; the order is 409 `not_live`, `lapsed`;
/// - the engine writes `attempt.started`, and then that the attempt was lost, lapsed, at $0.40.
#[tokio::test]
async fn a_report_that_comes_once_its_claim_lapsed_is_kept_and_told_to_stop() {
    let (mut program, _, card, claim) = claimed().await;
    let claimed_at = program.seconds;
    program.takes(card).await;
    let own = token_of(&claim);

    program.seconds = claimed_at + 840;
    let first = program
        .tells(&claim, &own, "report", &report(None, 10))
        .await;
    let heard = program.seconds;
    program.seconds = heard + 90;
    let waits = program.advances(card).await;
    program.seconds = heard + LAPSES_AFTER;
    let lapse = program.advances(card).await;
    let late = program
        .tells(&claim, &own, "report", &report(None, 40))
        .await;
    let order = program.reads(&claim).await;
    let anew = late.1["result"]["attempt_token"].as_str().unwrap();
    let said = end("stopped", 40, None);
    let ended = program.tells(&claim, anew, "end", &said).await;
    let wrote = program.takes(card).await;
    program.both.remove().await;

    assert_eq!(first, answered("report", &json!({ "stop": false })));
    let until = Some(at(heard + LAPSES_AFTER));
    assert_eq!(waits, Advanced::Waits { until });
    assert_eq!(lapse, Advanced::Turned(Turned::Lapsed(reference(1, 1))));
    let given = json!({ "stop": true, "attempt_token": anew });
    assert_eq!(late, answered("report", &given));
    assert_eq!(refusal(&order), not_live("lapsed"));
    assert_eq!(ended, answered("end", &json!({})));
    let lost = Event::AttemptLost(AttemptLost {
        turn: TurnNumber::FIRST,
        attempt: reference(1, 1).attempt,
        how: Open::Known(Loss::Lapsed),
        spend: Some(cents(40)),
    });
    assert_eq!(wrote.last(), Some(&lost));
    assert_eq!(kinds(&wrote), ["attempt.started", "attempt.lost"]);
}

/// A report is given a token anew once less than half of the life of the one that it shows is left, and not before; the attempt is reported on by the new one from then on, and by the old one until its own end.
///
/// Scenario: a card's turn is begun and claimed, and the claim taken. By the claim's token, whose life is thirty minutes, the attempt is reported on with fifteen minutes left of it, and a second later; by the token that this report is given, a second after; by the claim's a second before its end, and at it; and by the other a second after that.
///
/// Expected behavior:
/// - the first report is given no token, and the second one that is not the claim's;
/// - by the new one the report is told to go on, and given none;
/// - by the claim's it is told so and given one more, a second before its end, and is 401 `token_ended` at it;
/// - by the new one it is told to go on after the claim's has ended.
#[tokio::test]
async fn a_token_given_anew_is_taken_beside_the_old_one_which_stands_to_its_own_end() {
    let (mut program, _, card, claim) = claimed().await;
    let ends = program.seconds + 1_800;
    program.takes(card).await;
    let (own, said) = (token_of(&claim), report(None, 10));

    program.seconds = ends - 901;
    let half = program.tells(&claim, &own, "report", &said).await;
    let given = program.tells(&claim, &own, "report", &said).await;
    let anew = given.1["result"]["attempt_token"].as_str().unwrap();
    let by_anew = program.tells(&claim, anew, "report", &said).await;
    program.seconds = ends - 2;
    let last = program.tells(&claim, &own, "report", &said).await;
    let ended = program.tells(&claim, &own, "report", &said).await;
    let after = program.tells(&claim, anew, "report", &said).await;
    program.both.remove().await;

    let goes_on = answered("report", &json!({ "stop": false }));
    assert_eq!(half, goes_on);
    assert_ne!(anew, own);
    let with_one = json!({ "stop": false, "attempt_token": anew });
    assert_eq!(given, answered("report", &with_one));
    assert_eq!([by_anew, after], [goes_on.clone(), goes_on]);
    let one_more = &last.1["result"]["attempt_token"];
    assert!(one_more.is_string(), "{}", last.1);
    let with_one = json!({ "stop": false, "attempt_token": one_more });
    assert_eq!(last, answered("report", &with_one));
    assert_eq!(refusal(&ended), (401, "token_ended", ""));
}

/// A report whose token anew cannot be signed is refused as the program's own failure, and what it said is kept all the same, so that it may be made again.
///
/// Scenario: a card's turn is begun and claimed, and the claim taken. Ten minutes before the end of the claim's token the attempt is reported on by it at $0.40, to a front whose keys sign nothing, and a second later to one whose keys do. It says that it failed, at $0.10, and the engine takes what was told.
///
/// Expected behavior:
/// - the first report is 500 `bug`, for the reason `no_token`, and the second is told to go on, and given a token;
/// - the engine writes `attempt.started` once, and `turn.ended`, failed, at $0.40.
#[tokio::test]
async fn a_report_whose_token_anew_is_not_signed_is_refused_and_kept_all_the_same() {
    let (mut program, _, card, claim) = claimed().await;
    let ends = program.seconds + 1_800;
    program.takes(card).await;
    let (own, said) = (token_of(&claim), report(None, 40));

    program.seconds = ends - 600;
    let unsigning = program.hosts(program.seconds, Known::unsigning(), identity);
    let failed = posted(unsigning, &claim, &own, "report", &said).await;
    let again = program.tells(&claim, &own, "report", &said).await;
    let ended = end("failed", 10, None);
    program.tells(&claim, &own, "end", &ended).await;
    let wrote = program.takes(card).await;
    program.both.remove().await;

    assert_eq!(refusal(&failed), (500, "bug", "no_token"));
    let anew = &again.1["result"]["attempt_token"];
    assert!(anew.is_string(), "{}", again.1);
    let with_one = json!({ "stop": false, "attempt_token": anew });
    assert_eq!(again, answered("report", &with_one));
    assert_eq!(kinds(&wrote), ["attempt.started", "turn.ended"]);
    assert_eq!(wrote[1], over(1, Ending::Failed, 40, None));
}

/// What an attempt has spent is never less than what an earlier report of it said, whichever call says less: a report that comes late, or its end.
///
/// Scenario: a card's turn is begun and claimed, and the claim taken. The attempt is reported on at $0.60, and then at $0.40; and it says that it failed, at $0.50. The engine takes what was told.
///
/// Expected behavior:
/// - each is taken;
/// - the engine writes `turn.ended`, failed, at $0.60.
#[tokio::test]
async fn what_an_attempt_spent_is_never_less_than_what_a_report_of_it_said() {
    let (mut program, _, card, claim) = claimed().await;
    program.takes(card).await;
    let own = token_of(&claim);

    let mut statuses = Vec::new();
    for spent in [60, 40] {
        let said = report(None, spent);
        statuses.push(program.tells(&claim, &own, "report", &said).await.0);
    }
    let said = end("failed", 50, None);
    statuses.push(program.tells(&claim, &own, "end", &said).await.0);
    let wrote = program.takes(card).await;
    program.both.remove().await;

    assert_eq!(statuses, [200; 3]);
    assert_eq!(wrote.last(), Some(&over(1, Ending::Failed, 60, None)));
}

/// An end that names a line past the last that the program gave its attempt is taken as naming that one, which is its turn's own start: so what the card's log gained after it is news to the next turn still. One before it is taken as it is told, and none as none.
///
/// Scenario: of each of three cards, one after another, the turn is begun, its attempt claimed, and the claim taken, which writes lines on the card after the turn's start. Then the attempt says that its work is done: the first card's having read through the line 9,000, which no card has; the second's through its card's first line; and the third's naming none.
///
/// Expected behavior:
/// - each end is taken;
/// - the first turn's end names the line of the turn's start, the second's its card's first line, and the third's none.
#[tokio::test]
async fn an_end_names_no_line_past_what_its_attempt_was_given() {
    let (both, lease) = begun(1).await;
    let mut program = both.driven(lease, 1);

    let (mut answers, mut wrote, mut named) = (Vec::new(), Vec::new(), Vec::new());
    for n in 0..3 {
        let card = program.waiting().await;
        program.advances(card).await;
        let lines = program.both.entries(card).await;
        let [first, start] = [lines.first(), lines.last()].map(|line| line.map(|line| line.seq));
        assert!(first < start, "{first:?} before {start:?}");
        let claim = program.claims(&[]).await.claims.remove(0);
        program.takes(card).await;
        let (told, through) = [(Seq::new(9_000), start), (first, first), (None, None)][n];
        let said = end("completed", 10, told);
        let own = token_of(&claim);
        answers.push(program.tells(&claim, &own, "end", &said).await);
        wrote.extend(program.takes(card).await);
        named.push(through);
    }
    program.both.remove().await;

    assert_eq!(answers, vec![answered("end", &json!({})); 3]);
    let ends = named
        .iter()
        .map(|line| over(1, Ending::Completed, 10, *line));
    assert_eq!(wrote, ends.collect::<Vec<_>>());
}

/// What is told of an attempt that is gone is kept nowhere: its report is told to stop, and given no token, its end is answered as taken, and the turn's next attempt, which runs, is as it was.
///
/// Scenario: a card's turn is begun and claimed, and the claim taken; the pool returns the attempt, preempted; the engine takes that and offers the next, which the pool claims. By the first attempt's token, ten seconds before its end, the turn host reports a spend of $5.00 and says that its work is done at that; and the engine takes the next arrival. Then the second attempt's order is read, and it says that it failed, at $0.10.
///
/// Expected behavior:
/// - the report is told to stop, with no token, and the end is answered;
/// - of what arrived after the second claim nothing is there to take;
/// - the second attempt's order is handed, and its end ends the turn at $0.10.
#[tokio::test]
async fn what_is_told_of_an_attempt_that_is_gone_is_kept_nowhere() {
    let (mut program, _, card, first) = claimed().await;
    let ends = program.seconds + 1_800;
    program.takes(card).await;
    let gone = reference(1, 1);
    program.returns(gone, ReturnedLoss::Preempted).await;
    program.takes(card).await;
    program.advances(card).await;
    let second = program.claims(&[]).await.claims.remove(0);
    program.takes(card).await;

    program.seconds = ends - 10;
    let mut told = Vec::new();
    for (act, said) in [
        ("report", report(Some("Working."), 500)),
        ("end", end("completed", 500, None)),
    ] {
        told.push(program.tells(&first, &token_of(&first), act, &said).await);
    }
    let took = program.takes_next().await;
    let order = program.reads(&second).await;
    let (own, said) = (token_of(&second), end("failed", 10, None));
    program.tells(&second, &own, "end", &said).await;
    let wrote = program.takes(card).await;
    program.both.remove().await;

    let stops = answered("report", &json!({ "stop": true }));
    assert_eq!(told, [stops, answered("end", &json!({}))]);
    assert_eq!(took, Ok(Taking::Nothing));
    assert_eq!(order, handed(&second));
    assert_eq!(wrote, [over(2, Ending::Failed, 10, None)]);
}
