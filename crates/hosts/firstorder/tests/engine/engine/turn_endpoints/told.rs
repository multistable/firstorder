// SPDX-License-Identifier: Apache-2.0
//! A turn played by what its turn host tells over HTTP, beside an engine and a pool that a test drives by hand: from the offer of its attempt to the line of its end; what the answer to a report says once the attempt is to go, and which token it gives; and what the program holds of an end before the engine takes it.

use std::convert::identity;

use flow_application::{Advanced, AttemptBearer, Taking, Turned, attempt_of};
use serde_json::json;
use wire::Open;
use wire::access::Kind;
use wire::board::{CardTaken, Holder};
use wire::flow::{AttemptLost, Ending, Loss, ReturnedLoss, TurnNumber};
use wire::log::Event;

use super::super::arrivals::ended::{cents, over};
use super::super::arrivals::reference;
use super::super::at;
use super::super::offers::LAPSES_AFTER;
use super::super::turns::kinds;
use super::{TOLD, answered, claimed, end, not_live, posted, refusal, report, token_of, told_card};
use crate::asking::Known;

/// Fails unless the row of the one attempt says what three reports said: what the second said that the turn does, the third's spend, and the time of each, the first's as when the attempt was heard to run.
const REPORTED: &str = "DO $$ BEGIN
    ASSERT (SELECT doing = 'Reading the code.' AND spend = 750000
        AND started_at < doing_at AND doing_at < heard_at FROM attempts);
END $$";

/// A turn is played whole by what its turn host asks and tells: its card is read by the token of its claim, its reports are kept and the first says that the attempt was heard to run, and its end ends the turn, after which the card's next step is decided.
///
/// Scenario: a card waits to start; the engine begins its turn, a pool claims the attempt, and the engine takes that. The turn host reads the card; it reports three times, that it spent nothing, that it reads the code and spent $0.40, and that it spent $0.75, and the engine takes what each told; and it says that its work is done, at $0.90, having read the card through the turn's own start. The engine takes that, and advances the card.
///
/// Expected behavior:
/// - the card is told, and each report is told to go on, with no token;
/// - the first report writes `attempt.started`, and the other two no line; the row says what the second does and what the third spent;
/// - the end writes `turn.ended`, completed, at $0.90 and through that line, and the card then waits for a line.
#[tokio::test]
async fn a_turn_whose_host_reads_its_card_reports_and_ends_runs_whole() {
    let (mut program, _, card, claim) = claimed().await;
    let start = program.both.last_line(1).await;
    let own = token_of(&claim);
    let mut wrote = vec![kinds(&program.takes(card).await)];

    let read = program.reads(&claim).await;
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

    assert_eq!(told_card(&read), TOLD);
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

/// Fails unless the row of the one attempt says what the first of two reports said that the turn does, with the second's time and spend.
const DROPPED: &str = "DO $$ BEGIN
    ASSERT (SELECT doing = 'Reading the code.' AND spend = 750000 AND started_at < heard_at
        FROM attempts);
END $$";

/// What a turn is reported to do is dropped where it holds a credential, and the report is taken all the same: nothing keeps the credential, what an earlier report said stands, and what was spent is counted.
///
/// Scenario: a card's turn is begun and claimed, and the claim taken. The attempt is reported on, that it reads the code, at $0.40, and then that it sets a token, whose own characters follow, at $0.75: one of GitHub's, made up and put together here from parts.
///
/// Expected behavior:
/// - each report is told to go on;
/// - the row says what the first said that the turn does, and what the second spent.
#[tokio::test]
async fn what_a_turn_does_is_dropped_where_it_holds_a_credential_and_the_report_is_taken() {
    let (mut program, _, card, claim) = claimed().await;
    program.takes(card).await;
    let own = token_of(&claim);
    let key = ["gh", "p_", &"MadeUpForATest".repeat(3)].concat();

    let mut answers = Vec::new();
    for said in [
        report(Some("Reading the code."), 40),
        report(Some(&format!("Setting the token {key}.")), 75),
    ] {
        answers.push(program.tells(&claim, &own, "report", &said).await);
    }
    let row = program.both.empty.kept(DROPPED).await;
    program.both.remove().await;

    let goes_on = answered("report", &json!({ "stop": false }));
    assert_eq!(answers, vec![goes_on; 2]);
    assert_eq!(row, Ok(()));
}

/// A stop of a turn is told by the answer to its next report, and by each after; the report and the end are taken all the same, and the read of the card is not; and the end that follows ends the turn, stopped.
///
/// Scenario: a card's turn is begun and claimed, and the claim taken. The attempt is reported on, and the engine takes that; a person takes the card from the program, and it is reported on; the engine advances the card, and it is reported on twice, last at $0.30. Its card is asked for, and the turn host says that it stopped, at $0.30. The engine takes what was told.
///
/// Expected behavior:
/// - the first two reports are told to go on, since a take alone asks no attempt to go, and the last two to stop;
/// - the card is 409 `not_live`, `stopped`;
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
    let read = program.reads(&claim).await;
    let said = end("stopped", 30, None);
    let ended = program.tells(&claim, &own, "end", &said).await;
    let wrote = program.takes(card).await;
    program.both.remove().await;

    let stopping = Turned::Stopping(reference(1, 1));
    assert_eq!(marked, Advanced::Turned(stopping));
    let [goes_on, stops] = [false, true].map(|stop| answered("report", &json!({ "stop": stop })));
    assert_eq!(answers, [goes_on.clone(), goes_on, stops.clone(), stops]);
    assert_eq!(refusal(&read), not_live("stopped"));
    assert_eq!(ended, answered("end", &json!({})));
    assert_eq!(kinds(&started), ["attempt.started"]);
    assert_eq!(wrote, [over(1, Ending::Stopped, 30, None)]);
}

/// A report says that its attempt's claim was heard of, so that the claim lapses only fifteen minutes after the last; and one that comes once it lapsed is kept and told to stop, and given no token; the attempt says how it ended by the claim's own, which loses it lapsed where it stopped.
///
/// Scenario: a card's turn is begun and claimed, and the claim taken. Fourteen minutes after, the attempt is reported on at $0.10, and a minute and a half later the engine advances the card; fifteen minutes after the report it advances it again. Then, less than a minute before the end of the claim's token, the attempt is reported on at $0.40, its card is asked for, and it says that it stopped, at $0.40; and the engine takes what was told.
///
/// Expected behavior:
/// - the first advance waits until fifteen minutes after the report, and the second lapses the claim;
/// - the late report is told to stop, and given no token; the card is 409 `not_live`, `lapsed`; and the end is taken;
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
    let read = program.reads(&claim).await;
    let said = end("stopped", 40, None);
    let ended = program.tells(&claim, &own, "end", &said).await;
    let wrote = program.takes(card).await;
    program.both.remove().await;

    assert_eq!(first, answered("report", &json!({ "stop": false })));
    let until = Some(at(heard + LAPSES_AFTER));
    assert_eq!(waits, Advanced::Waits { until });
    assert_eq!(lapse, Advanced::Turned(Turned::Lapsed(reference(1, 1))));
    assert_eq!(late, answered("report", &json!({ "stop": true })));
    assert_eq!(refusal(&read), not_live("lapsed"));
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

/// An attempt that was asked to stop is given no token anew, however little of its own is left: it says how it ended by the one that it holds, and none of its tokens outlasts the stop by more than one lasts.
///
/// Scenario: a card's turn is begun and claimed, and the claim taken; a person takes the card from the program, and the engine advances it. Ten seconds before the end of the claim's token the attempt is reported on by it at $0.30, and it says by it that it stopped, at that. The engine takes what was told.
///
/// Expected behavior:
/// - the advance asks the attempt to go;
/// - the report is told to stop, and given no token; and the end is taken;
/// - the engine writes `turn.ended`, stopped, at $0.30.
#[tokio::test]
async fn an_attempt_that_is_to_stop_is_given_no_token_and_says_its_end_by_the_one_it_holds() {
    let (mut program, _, card, claim) = claimed().await;
    let ends = program.seconds + 1_800;
    program.takes(card).await;
    let taken = CardTaken {
        from: Open::Known(Holder::Program),
    };
    program.writes(Event::CardTaken(taken), card).await;
    let marked = program.advances(card).await;
    let own = token_of(&claim);

    program.seconds = ends - 10;
    let reported = program
        .tells(&claim, &own, "report", &report(None, 30))
        .await;
    let said = end("stopped", 30, None);
    let ended = program.tells(&claim, &own, "end", &said).await;
    let wrote = program.takes(card).await;
    program.both.remove().await;

    let stopping = Turned::Stopping(reference(1, 1));
    assert_eq!(marked, Advanced::Turned(stopping));
    assert_eq!(reported, answered("report", &json!({ "stop": true })));
    assert_eq!(ended, answered("end", &json!({})));
    assert_eq!(wrote, [over(1, Ending::Stopped, 30, None)]);
}

/// A report is given a token anew once less than half of the life of the one that it shows is left, and not before; the attempt is reported on by the new one, which says the same attempt and lasts thirty minutes from the report that gave it, and by the old one until its own end.
///
/// Scenario: a card's turn is begun and claimed, and the claim taken. By the claim's token, whose life is thirty minutes, the attempt is reported on with fifteen minutes left of it, and a second later; by the token that this report is given, a second after; by the claim's a second before its end, and at it; by the other a second after that, and a second before thirty minutes from the report that gave it, and at them.
///
/// Expected behavior:
/// - the first report is given no token, and the second one that is not the claim's, and that says the attempt, by its card, its turn and its number, the kind of its session, and that it ends thirty minutes after that report;
/// - by the new one the report is told to go on, and given none;
/// - by the claim's it is told so and given one more, a second before its end, and is 401 `token_ended` at it;
/// - by the new one it is told to go on after the claim's has ended, and so a second before its own end, and is 401 `token_ended` at it.
#[tokio::test]
async fn a_token_given_anew_is_taken_beside_the_old_one_which_stands_to_its_own_end() {
    let (mut program, _, card, claim) = claimed().await;
    let ends = program.seconds + 1_800;
    program.takes(card).await;
    let (own, said) = (token_of(&claim), report(None, 10));

    program.seconds = ends - 901;
    let half = program.tells(&claim, &own, "report", &said).await;
    let given = program.tells(&claim, &own, "report", &said).await;
    let anew_ends = program.seconds + 1_800;
    let anew = given.1["result"]["attempt_token"].as_str().unwrap();
    let by_anew = program.tells(&claim, anew, "report", &said).await;
    program.seconds = ends - 2;
    let last = program.tells(&claim, &own, "report", &said).await;
    let ended = program.tells(&claim, &own, "report", &said).await;
    let after = program.tells(&claim, anew, "report", &said).await;
    program.seconds = anew_ends - 2;
    let last_by_anew = program.tells(&claim, anew, "report", &said).await;
    let anew_ended = program.tells(&claim, anew, "report", &said).await;
    program.both.remove().await;

    let goes_on = answered("report", &json!({ "stop": false }));
    assert_eq!(half, goes_on);
    assert_ne!(anew, own);
    let signed = attempt_of("local", Some(anew), &Known::new()).unwrap();
    let bearer = AttemptBearer {
        attempt: reference(1, 1),
        kind: Open::Known(Kind::Build),
        ends: at(anew_ends),
    };
    assert_eq!(signed.lasting(at(anew_ends - 1)), Ok(bearer));
    let with_one = json!({ "stop": false, "attempt_token": anew });
    assert_eq!(given, answered("report", &with_one));
    assert_eq!([by_anew, after], [goes_on.clone(), goes_on]);
    let one_more = &last.1["result"]["attempt_token"];
    assert!(one_more.is_string(), "{}", last.1);
    let with_one = json!({ "stop": false, "attempt_token": one_more });
    assert_eq!(last, answered("report", &with_one));
    assert_eq!(last_by_anew.0, 200, "{}", last_by_anew.1);
    let refused = [&ended, &anew_ended].map(refusal);
    assert_eq!(refused, [(401, "token_ended", ""); 2]);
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

/// What is told of an attempt that is gone is kept nowhere: its report is told to stop, and given no token, its end is answered as taken, and the turn's next attempt, which runs, is as it was.
///
/// Scenario: a card's turn is begun and claimed, and the claim taken; the pool returns the attempt, preempted; the engine takes that and offers the next, which the pool claims. By the first attempt's token, ten seconds before its end, the turn host reports a spend of $5.00 and says that its work is done at that; and the engine takes the next arrival. Then the card is asked for by the second attempt's token, and it says that it failed, at $0.10.
///
/// Expected behavior:
/// - the report is told to stop, with no token, and the end is answered;
/// - of what arrived after the second claim nothing is there to take;
/// - the second attempt is told the card, and its end ends the turn at $0.10.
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
    let read = program.reads(&second).await;
    let (own, said) = (token_of(&second), end("failed", 10, None));
    program.tells(&second, &own, "end", &said).await;
    let wrote = program.takes(card).await;
    program.both.remove().await;

    let stops = answered("report", &json!({ "stop": true }));
    assert_eq!(told, [stops, answered("end", &json!({}))]);
    assert_eq!(took, Ok(Taking::Nothing));
    assert_eq!(told_card(&read), TOLD);
    assert_eq!(wrote, [over(2, Ending::Failed, 10, None)]);
}
