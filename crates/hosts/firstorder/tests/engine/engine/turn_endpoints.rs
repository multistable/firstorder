// SPDX-License-Identifier: Apache-2.0
//! The endpoint of a turn host over the program's own stores, asked over HTTP by the token that a claim handed, at times that the test chooses, beside an engine and a pool that a test drives by hand: until when an attempt's work order is read, and by which reason it is refused from then on. What the endpoint reads and refuses before it asks for an attempt is in the test target's own `endpoints/turns.rs`.

use board_infrastructure::PostgresStore as BoardStore;
use board_infrastructure::testing::bound_to;
use flow_api::turn_endpoints;
use flow_application::{Advanced, LeaseNumber, Taking, TurnParts, Turned};
use flow_infrastructure::PostgresAttempts;
use serde_json::{Value, json};
use wire::Open;
use wire::access::OrganisationId;
use wire::board::{CardId, CardTaken, Holder};
use wire::flow::HandedClaim;
use wire::log::Event;

use super::arrivals::reference;
use super::claims::begun;
use super::offers::LAPSES_AFTER;
use super::turns::Program;
use super::{micros, stopped};
use crate::asking::{Known, get, served};

impl Program {
    /// Asks over HTTP, at the second after the last unit's, for the work order of the attempt that `claim` hands, at its own address and by its own token; and returns the status and the JSON that it answers.
    async fn reads(&mut self, claim: &HandedClaim) -> (u16, Value) {
        self.seconds += 1;
        let (database, seconds) = (self.both.empty.database().clone(), self.seconds);
        let endpoints = turn_endpoints(Known::new(), move |organisation: &OrganisationId| {
            let bound = bound_to(database.clone(), organisation);
            TurnParts {
                board: BoardStore::new(bound.clone().fixed(micros(seconds))),
                hosts: PostgresAttempts::new(bound),
            }
        });
        let of = claim.attempt_ref();
        let path = format!("/v1/orgs/local/turns/{}/{}/order", of.card, of.turn);
        let token = json!(claim.attempt_token).as_str().unwrap().to_owned();
        let answer = served(endpoints, move |listen| get(listen, &path, Some(&token))).await;
        // The read's unit was dropped, and may hold the attempt, which the next unit locks.
        self.both.until_free().await;
        answer
    }
}

/// Returns a program whose engine, by the lease that comes beside it, began the turn 1 of a card, the card 1, and whose pool claimed the turn's attempt; the card, and the claim that the pool was handed.
async fn claimed() -> (Program, LeaseNumber, CardId, HandedClaim) {
    let (both, lease) = begun(1).await;
    let mut program = both.driven(lease, 1);
    let card = program.waiting().await;
    program.advances(card).await;
    let claim = program.claims(&[]).await.claims.remove(0);
    (program, lease, card, claim)
}

/// Returns the answer that hands the work order of `claim`, as the claim handed it.
fn handed(claim: &HandedClaim) -> (u16, Value) {
    let order = json!(claim.work_order);
    let answer = json!({ "ok": true, "command": "order", "result": order, "next_actions": [] });
    (200, answer)
}

/// Returns the status of an answer, and of a refusal its code and its reason.
fn refusal((status, answer): &(u16, Value)) -> (u16, &str, &str) {
    let said = |field: &str| answer["error"][field].as_str().unwrap_or_default();
    (*status, said("code"), said("reason"))
}

/// Returns the refusal of an attempt that is not live, for the reason `why`.
const fn not_live(why: &str) -> (u16, &str, &str) {
    (409, "not_live", why)
}

/// A turn host reads its attempt's work order whole, as the claim handed it, as often as it asks, from the claim on, whether the engine took the claim yet or not; and no read writes anything.
///
/// Scenario: a card waits to start, and the engine begins its turn; a pool claims the attempt. The attempt's work order is asked for by the claim's token before the engine takes that it was claimed, and twice after.
///
/// Expected behavior:
/// - each read is 200, with every field of the order that the claim handed;
/// - the card has as many lines after the last two reads as before them, and nothing arrived.
#[tokio::test]
async fn a_turn_host_reads_its_attempts_work_order_as_often_as_it_asks() {
    let (mut program, _, card, claim) = claimed().await;

    let before = program.reads(&claim).await;
    program.takes(card).await;
    let lines = program.both.entries(card).await.len();
    let after = [program.reads(&claim).await, program.reads(&claim).await];
    let told = program.takes_next().await;
    let wrote = program.both.entries(card).await.len() - lines;
    program.both.remove().await;

    assert_eq!(before, handed(&claim));
    assert_eq!(after, [handed(&claim), handed(&claim)]);
    assert_eq!((told, wrote), (Ok(Taking::Nothing), 0));
}

/// An attempt's work order is refused for the first reason why the attempt is not live: that it is gone, before that it was stopped, before that its claim lapsed.
///
/// Scenario: a card's turn is begun and claimed, and the claim taken. Its pool is not heard for fifteen minutes, and the engine advances the card, which lapses the claim; then the engine stops the attempt; then the pool claims, naming it no more, and the engine takes that it is gone. The attempt's work order is asked for by the claim's token before the first of these and after each.
///
/// Expected behavior:
/// - the first read hands the order;
/// - each of the others is 409 `not_live`: `lapsed`; `stopped`, though its claim lapsed too; and `gone`.
#[tokio::test]
async fn an_attempts_work_order_is_refused_for_the_first_reason_why_it_is_not_live() {
    let (mut program, lease, card, claim) = claimed().await;
    program.takes(card).await;

    let live = program.reads(&claim).await;
    program.seconds += LAPSES_AFTER;
    let lapse = program.advances(card).await;
    let lapsed = program.reads(&claim).await;
    stopped(&program.both, program.seconds, lease, 1).await;
    let both_true = program.reads(&claim).await;
    program.hands(&[]).await;
    program.takes(card).await;
    let gone = program.reads(&claim).await;
    program.both.remove().await;

    assert_eq!(live, handed(&claim));
    assert_eq!(lapse, Advanced::Turned(Turned::Lapsed(reference(1, 1))));
    assert_eq!(
        [&lapsed, &both_true, &gone].map(refusal),
        ["lapsed", "stopped", "gone"].map(not_live)
    );
}

/// An attempt's work order stays open between a person's take of its card and the engine's mark of it, which the next advance of the card makes: a take alone asks no attempt to go.
///
/// Scenario: a card's turn is begun and claimed, and the claim taken. A person takes the card from the program; the attempt's work order is asked for by the claim's token; the engine advances the card; and the order is asked for again.
///
/// Expected behavior:
/// - the first read hands the order;
/// - the advance stops the attempt, and the second read is 409 `not_live`, `stopped`.
#[tokio::test]
async fn a_work_order_stays_open_from_a_persons_take_until_the_engine_marks_it() {
    let (mut program, _, card, claim) = claimed().await;
    program.takes(card).await;

    let taken = CardTaken {
        from: Open::Known(Holder::Program),
    };
    program.writes(Event::CardTaken(taken), card).await;
    let between = program.reads(&claim).await;
    let marked = program.advances(card).await;
    let after = program.reads(&claim).await;
    program.both.remove().await;

    assert_eq!(between, handed(&claim));
    let stopping = Turned::Stopping(reference(1, 1));
    assert_eq!(marked, Advanced::Turned(stopping));
    assert_eq!(refusal(&after), not_live("stopped"));
}

/// An attempt whose word that it is gone was set aside, and that nothing stops, is refused its work order once its lapse is marked, and not before: until then the program holds it as claimed, however long its pool is not heard to hold it.
///
/// Scenario: a card's investigation is begun and claimed, and the claim taken; a call of its pool names the attempt, and the next names none, which tells that it is gone. The body of that arrival is written by hand as `{}`, and the engine fails to take it three times, which sets it aside. The attempt's work order is asked for by the claim's token then, and once fifteen minutes have passed since the pool named the attempt; then the engine advances the card, and the order is asked for once more.
///
/// Expected behavior:
/// - the third failure sets the arrival 2 aside;
/// - the first two reads hand the order;
/// - the advance lapses the claim, and the last read is 409 `not_live`, `lapsed`.
#[tokio::test]
async fn an_attempt_whose_gone_was_set_aside_is_refused_once_its_lapse_is_marked() {
    let (both, lease) = begun(1).await;
    let mut program = both.driven(lease, 1);
    let (card, one) = (program.created().await, reference(1, 1));
    program.advances(card).await;
    let claim = program.claims(&[]).await.claims.remove(0);
    program.takes(card).await;
    program.hands(&[one]).await;
    let heard = program.seconds;
    program.hands(&[]).await;
    program.both.unread().await;
    let aside = program.both.fails_thrice(20, lease).await;
    program.seconds = 22;

    let set_aside = program.reads(&claim).await;
    program.seconds = heard + LAPSES_AFTER;
    let unmarked = program.reads(&claim).await;
    let marked = program.advances(card).await;
    let lapsed = program.reads(&claim).await;
    program.both.remove().await;

    assert_eq!(aside, [(None, 1), (None, 1), (Some(2), 2)]);
    assert_eq!([set_aside, unmarked], [handed(&claim), handed(&claim)]);
    assert_eq!(marked, Advanced::Turned(Turned::Lapsed(one)));
    assert_eq!(refusal(&lapsed), not_live("lapsed"));
}

/// An attempt's token opens the read of its work order for thirty minutes from the claim, by the store's time; and once it has ended, it is refused for that, whatever became of its attempt.
///
/// Scenario: a card's turn is begun and claimed, and the claim taken. The work order is asked for by the claim's token two seconds before thirty minutes from the claim; the engine stops the attempt; and the order is asked for a second before the thirty minutes, and at them.
///
/// Expected behavior:
/// - the first read hands the order;
/// - the second is 409 `not_live`, `stopped`, and the third 401 `token_ended`.
#[tokio::test]
async fn an_attempts_token_that_has_ended_is_refused_before_its_attempt_is_asked_for() {
    let (mut program, lease, card, claim) = claimed().await;
    let ends = program.seconds + 1_800;
    program.takes(card).await;

    program.seconds = ends - 3;
    let live = program.reads(&claim).await;
    stopped(&program.both, program.seconds, lease, 1).await;
    let last = program.reads(&claim).await;
    let ended = program.reads(&claim).await;
    program.both.remove().await;

    assert_eq!(live, handed(&claim));
    assert_eq!(refusal(&last), not_live("stopped"));
    assert_eq!(refusal(&ended), (401, "token_ended", ""));
}
