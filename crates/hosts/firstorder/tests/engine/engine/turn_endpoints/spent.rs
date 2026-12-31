// SPDX-License-Identifier: Apache-2.0
//! What an attempt that went is counted to have spent: what its last report said, however it went, by the return of its runner (of a pool), by a call of its pool that names it no more, as its stopping turn asked, at its turn's limit, or by an end that a report crossed.

use flow_application::{Advanced, Turned};
use wire::Open;
use wire::board::{CardId, CardTaken, Holder};
use wire::flow::{AttemptLost, Ending, Loss, ReturnedLoss, TurnNumber};
use wire::log::Event;

use super::super::arrivals::ended::{cents, over};
use super::super::arrivals::reference;
use super::super::turns::Program;
use super::{claimed, end, report, token_of};

/// Returns the lines of the loss of a turn's attempt 1, taken as `how` says, which had spent $0.40, and of the turn's end by its attempt 2, which failed, having spent $0.10.
fn lost_and_over(how: Loss) -> [Event; 2] {
    let lost = Event::AttemptLost(AttemptLost {
        turn: TurnNumber::FIRST,
        attempt: reference(1, 1).attempt,
        how: Open::Known(how),
        spend: Some(cents(40)),
    });
    [lost, over(2, Ending::Failed, 50, None)]
}

impl Program {
    /// Has the engine take what tells that the attempt 1 of `card` is gone, and offer the turn's next, which the pool claims and which says that it failed, at $0.10; and returns the last line that each taking wrote on the card.
    async fn goes_on_and_fails(&mut self, card: CardId) -> [Option<Event>; 2] {
        let lost = self.takes(card).await.pop();
        self.advances(card).await;
        let next = self.claims(&[]).await.claims.remove(0);
        let said = end("failed", 10, None);
        self.tells(&next, &token_of(&next), "end", &said).await;
        [lost, self.takes(card).await.pop()]
    }
}

/// An attempt that its runner (of a pool) returns costs what its last report said, though the return says nothing of it: its loss names that, and its turn's end counts it.
///
/// Scenario: a card's turn is begun and claimed. The attempt is reported on at $0.20, and at $0.40, and its pool returns it, crashed. The engine takes what was told and offers the next attempt, which is claimed and says that it failed, at $0.10; and the engine takes that.
///
/// Expected behavior:
/// - the attempt's loss is crashed, at $0.40;
/// - the turn's end is failed, at $0.50.
#[tokio::test]
async fn an_attempt_that_is_returned_costs_what_its_last_report_said() {
    let (mut program, _, card, claim) = claimed().await;
    let own = token_of(&claim);
    for spent in [20, 40] {
        let said = report(None, spent);
        program.tells(&claim, &own, "report", &said).await;
    }

    program
        .returns(reference(1, 1), ReturnedLoss::Crashed)
        .await;
    let wrote = program.goes_on_and_fails(card).await;
    program.both.remove().await;

    assert_eq!(wrote, lost_and_over(Loss::Crashed).map(Some));
}

/// An attempt that a call of its pool named, and that the next names no more, costs what its last report said: its loss names that, and its turn's end counts it.
///
/// Scenario: a card's turn is begun and claimed. The attempt is reported on at $0.40; a call of its pool names it, and the next names nothing. The engine takes what was told and offers the next attempt, which is claimed and says that it failed, at $0.10; and the engine takes that.
///
/// Expected behavior:
/// - the attempt's loss is vanished, at $0.40;
/// - the turn's end is failed, at $0.50.
#[tokio::test]
async fn an_attempt_that_its_pool_names_no_more_costs_what_its_last_report_said() {
    let (mut program, _, card, claim) = claimed().await;
    let said = report(None, 40);
    program
        .tells(&claim, &token_of(&claim), "report", &said)
        .await;

    program.hands(&[reference(1, 1)]).await;
    program.hands(&[]).await;
    let wrote = program.goes_on_and_fails(card).await;
    program.both.remove().await;

    assert_eq!(wrote, lost_and_over(Loss::Vanished).map(Some));
}

/// An attempt that reported is not handed out again, though no call of its pool ever named it: that it was heard to run says that its claim reached the pool, so the next call that does not name it says that it is gone, and what it reported is counted.
///
/// Scenario: a card's turn is begun and claimed, by a call whose answer the pool never names after. The attempt is reported on at $0.40, and the pool calls again, naming nothing. The engine takes what was told and offers the next attempt, which is claimed and says that it failed, at $0.10; and the engine takes that.
///
/// Expected behavior:
/// - the second call is handed nothing;
/// - the attempt's loss is vanished, at $0.40, and the turn's end is failed, at $0.50.
#[tokio::test]
async fn an_attempt_that_reported_and_that_no_call_lists_is_gone_and_not_handed_again() {
    let (mut program, _, card, claim) = claimed().await;
    let said = report(None, 40);
    program
        .tells(&claim, &token_of(&claim), "report", &said)
        .await;

    let handed = program.hands(&[]).await;
    let wrote = program.goes_on_and_fails(card).await;
    program.both.remove().await;

    assert!(handed.is_empty(), "{handed:?}");
    assert_eq!(wrote, lost_and_over(Loss::Vanished).map(Some));
}

/// An attempt that was stopped, and that went without telling how it ended, costs what its last report said, one made after the stop too: its turn's end counts it.
///
/// Scenario: a card's turn is begun and claimed, and the claim taken. The attempt is reported on at $0.40; a person takes the card from the program, and the engine advances it; the attempt is reported on at $0.45, and the next call of its pool names nothing. The engine takes what was told.
///
/// Expected behavior:
/// - the advance asks the attempt to go;
/// - the last line that the engine writes is the turn's end, stopped, at $0.45.
#[tokio::test]
async fn an_attempt_that_was_stopped_and_told_no_end_costs_what_its_last_report_said() {
    let (mut program, _, card, claim) = claimed().await;
    program.takes(card).await;
    let own = token_of(&claim);
    program
        .tells(&claim, &own, "report", &report(None, 40))
        .await;

    let taken = CardTaken {
        from: Open::Known(Holder::Program),
    };
    program.writes(Event::CardTaken(taken), card).await;
    let marked = program.advances(card).await;
    program
        .tells(&claim, &own, "report", &report(None, 45))
        .await;
    program.hands(&[]).await;
    let wrote = program.takes(card).await;
    program.both.remove().await;

    let stopping = Turned::Stopping(reference(1, 1));
    assert_eq!(marked, Advanced::Turned(stopping));
    assert_eq!(wrote.last(), Some(&over(1, Ending::Stopped, 45, None)));
}

/// A turn that ends at its limit costs what the last report of its attempt said, which runs still as the turn ends.
///
/// Scenario: a card's turn is begun and claimed, and the claim taken. The attempt is reported on at $0.40, and the engine takes that. As long passes as a turn may take, and the engine advances the card.
///
/// Expected behavior:
/// - the advance ends the turn, over its deadline;
/// - the line of that end is at $0.40.
#[tokio::test]
async fn a_turn_that_ends_at_its_limit_costs_what_its_attempts_last_report_said() {
    let (mut program, _, card, claim) = claimed().await;
    program.takes(card).await;
    let said = report(None, 40);
    program
        .tells(&claim, &token_of(&claim), "report", &said)
        .await;
    program.takes(card).await;

    program.waits_out_the_limit();
    let ended = program.advances(card).await;
    let last = program.both.entries(card).await.pop();
    program.both.remove().await;

    let limit = Turned::Ended(reference(1, 1), Ending::OverDeadline);
    assert_eq!(ended, Advanced::Turned(limit));
    let costs = over(1, Ending::OverDeadline, 40, None);
    assert_eq!(last.map(|line| line.event), Some(costs));
}

/// An end that crosses a report on its way takes nothing back of what the report said: where the report is kept after the end and before the engine takes it, the turn's end counts what the report said.
///
/// Scenario: a card's turn is begun and claimed, and the claim taken. The attempt is reported on at $0.40; it says that it failed, at $0.50; and it is reported on at $0.60. The engine takes what was told.
///
/// Expected behavior:
/// - the turn's end is failed, at $0.60.
#[tokio::test]
async fn an_end_that_crosses_a_later_report_costs_what_the_report_said() {
    let (mut program, _, card, claim) = claimed().await;
    program.takes(card).await;
    let own = token_of(&claim);

    for (act, said) in [
        ("report", report(None, 40)),
        ("end", end("failed", 50, None)),
        ("report", report(None, 60)),
    ] {
        program.tells(&claim, &own, act, &said).await;
    }
    let wrote = program.takes(card).await;
    program.both.remove().await;

    assert_eq!(wrote.last(), Some(&over(1, Ending::Failed, 60, None)));
}
