// SPDX-License-Identifier: Apache-2.0
//! A pool whose runner keeps the protocol, and the engine that takes what it tells and advances the card, played in every order of a claim, a return, a lapse and a stop: two attempts of a card are never at work at once.

use std::collections::BTreeSet;

use flow_application::Attempt;
use wire::board::CardId;
use wire::flow::{AttemptRef, ReturnedLoss};

use super::whole::{Program, handed};
use crate::engine::Both;
use crate::engine::offers::LAPSES_AFTER;
use Happens::{Claims, Lapses, Returns, Stops};

/// One thing that happens to a card's turn.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Happens {
    /// The runner claims, naming each Job that stands, and does what it is answered.
    Claims,
    /// The Job that stands crashes, and the runner returns its attempt.
    Returns,
    /// Fifteen minutes pass, in which nothing is heard of a claim, and the engine advances the card.
    Lapses,
    /// A person holds the card's turns, the engine advances the card, and the person lets them go on.
    Stops,
}

/// Has `happens` happen to `card` in `program`, whose pool runs `jobs`, each a pod at work; the engine then takes what arrived, and advances the card.
async fn play(
    program: &mut Program,
    card: CardId,
    jobs: &mut BTreeSet<AttemptRef>,
    happens: Happens,
) {
    let names: Vec<_> = jobs.iter().copied().collect();
    match happens {
        Happens::Claims => {
            let claims = program.claims(&names).await;
            for attempt in claims.stopped.iter().chain(&claims.lapsed) {
                jobs.remove(attempt);
            }
            jobs.extend(handed(&claims));
        }
        Happens::Returns => {
            for attempt in names {
                program.returns(attempt, ReturnedLoss::Crashed).await;
                jobs.remove(&attempt);
            }
        }
        Happens::Lapses => {
            program.seconds += LAPSES_AFTER;
            program.advances(card).await;
        }
        Happens::Stops => {
            program.tagged(card, "paused").await;
            program.advances(card).await;
            program.untagged(card, "paused").await;
        }
    }
    program.takes_all().await;
    program.advances(card).await;
}

/// What [`walked`] returns of an order in which it found no fault.
const NONE: [&str; 0] = [];

/// Plays `order` on a card whose turn the engine began, as [`Both::walked`] does, and returns each fault that it found; what is to be at work at the end is the attempt that the store keeps of the card. Each of the 24 orders is a test of its own, so that none pays for another's.
async fn walked(order: [Happens; 4]) -> Vec<String> {
    let mut program = Program::begun().await;
    let card = program.waiting().await;
    program.advances(card).await;
    let plays = async |program: &mut Program, jobs: &mut BTreeSet<AttemptRef>, happens| {
        play(program, card, jobs, happens).await;
    };
    let works = async |program: &mut Program, jobs: &BTreeSet<AttemptRef>| {
        let kept = program.kept(card).await;
        let kept: Vec<_> = kept.iter().map(|kept| (kept.attempt, kept.is)).collect();
        let at_work: Vec<_> = jobs.iter().map(|job| (*job, Attempt::Claimed)).collect();
        jobs.len() == 1 && kept == at_work
    };
    let faults = Both::walked(&mut program, &order, Claims, plays, works).await;
    program.both.remove().await;
    faults
}

/// The tests of this file that play an order play each order of a claim, a return, a lapse and a stop once, and each is named for the order that it plays.
///
/// Scenario: the text of this file is read, for the name of each test that plays an order and for the order that it is given.
///
/// Expected behavior:
/// - each of the orders that [`Both::orders`] gives is played by a test of its own name, and no test plays another;
/// - it gives 24, and the 24 differ, so that as many tests play them, and none plays an order again.
#[test]
fn each_order_of_a_claim_a_return_a_lapse_and_a_stop_is_played_by_one_test_named_for_it() {
    let tests = include_str!("orders.rs").split("\nasync fn ");
    let played: BTreeSet<_> = tests
        .filter_map(|test| {
            let (name, body) = test.split_once("() {\n")?;
            let order = body.trim_start().strip_prefix("assert_eq!(walked(")?;
            let (order, _) = order.split_once(").await")?;
            Some((name.to_owned(), order.to_owned()))
        })
        .collect();

    let word = |happens: &Happens| match happens {
        Claims => "claim",
        Returns => "return",
        Lapses => "lapse",
        Stops => "stop",
    };
    let orders = Both::orders(&[], &[Claims, Returns, Lapses, Stops]);
    let named = orders.iter().map(|order| {
        let words: Vec<_> = order.iter().map(word).collect();
        let words = words.join("_a_");
        let (before, last) = words.rsplit_once("_a_").unwrap();
        let name =
            format!("two_attempts_of_a_card_are_never_at_work_where_a_{before}_and_a_{last}_come");
        (name, format!("{order:?}"))
    });
    let given: BTreeSet<_> = named.collect();
    assert_eq!((orders.len(), given.len()), (24, 24));
    assert_eq!(&played ^ &given, BTreeSet::new());
}

/// Two attempts of a card are never at work at once where a claim, a return, a lapse and a stop come, in that order; and one is at work within three more claims.
///
/// Scenario: a claim, a return, a lapse and a stop come to a card whose turn began, as [`walked`] says; the claim is handed the card's first offer.
///
/// Expected behavior:
/// - after each thing that happens at most one Job stands, and after the last claim that of the card's attempt stands, and no other.
#[tokio::test]
async fn two_attempts_of_a_card_are_never_at_work_where_a_claim_a_return_a_lapse_and_a_stop_come() {
    assert_eq!(walked([Claims, Returns, Lapses, Stops]).await, NONE);
}

/// Two attempts of a card are never at work at once where a claim, a return, a stop and a lapse come, in that order; and one is at work within three more claims.
///
/// Scenario: a claim, a return, a stop and a lapse come to a card whose turn began, as [`walked`] says; the claim is handed the card's first offer.
///
/// Expected behavior:
/// - after each thing that happens at most one Job stands, and after the last claim that of the card's attempt stands, and no other.
#[tokio::test]
async fn two_attempts_of_a_card_are_never_at_work_where_a_claim_a_return_a_stop_and_a_lapse_come() {
    assert_eq!(walked([Claims, Returns, Stops, Lapses]).await, NONE);
}

/// Two attempts of a card are never at work at once where a claim, a lapse, a return and a stop come, in that order; and one is at work within three more claims.
///
/// Scenario: a claim, a lapse, a return and a stop come to a card whose turn began, as [`walked`] says; the claim is handed the card's first offer.
///
/// Expected behavior:
/// - after each thing that happens at most one Job stands, and after the last claim that of the card's attempt stands, and no other.
#[tokio::test]
async fn two_attempts_of_a_card_are_never_at_work_where_a_claim_a_lapse_a_return_and_a_stop_come() {
    assert_eq!(walked([Claims, Lapses, Returns, Stops]).await, NONE);
}

/// Two attempts of a card are never at work at once where a claim, a lapse, a stop and a return come, in that order; and one is at work within three more claims.
///
/// Scenario: a claim, a lapse, a stop and a return come to a card whose turn began, as [`walked`] says; the claim is handed the card's first offer.
///
/// Expected behavior:
/// - after each thing that happens at most one Job stands, and after the last claim that of the card's attempt stands, and no other.
#[tokio::test]
async fn two_attempts_of_a_card_are_never_at_work_where_a_claim_a_lapse_a_stop_and_a_return_come() {
    assert_eq!(walked([Claims, Lapses, Stops, Returns]).await, NONE);
}

/// Two attempts of a card are never at work at once where a claim, a stop, a return and a lapse come, in that order; and one is at work within three more claims.
///
/// Scenario: a claim, a stop, a return and a lapse come to a card whose turn began, as [`walked`] says; the claim is handed the card's first offer.
///
/// Expected behavior:
/// - after each thing that happens at most one Job stands, and after the last claim that of the card's attempt stands, and no other.
#[tokio::test]
async fn two_attempts_of_a_card_are_never_at_work_where_a_claim_a_stop_a_return_and_a_lapse_come() {
    assert_eq!(walked([Claims, Stops, Returns, Lapses]).await, NONE);
}

/// Two attempts of a card are never at work at once where a claim, a stop, a lapse and a return come, in that order; and one is at work within three more claims.
///
/// Scenario: a claim, a stop, a lapse and a return come to a card whose turn began, as [`walked`] says; the claim is handed the card's first offer.
///
/// Expected behavior:
/// - after each thing that happens at most one Job stands, and after the last claim that of the card's attempt stands, and no other.
#[tokio::test]
async fn two_attempts_of_a_card_are_never_at_work_where_a_claim_a_stop_a_lapse_and_a_return_come() {
    assert_eq!(walked([Claims, Stops, Lapses, Returns]).await, NONE);
}

/// Two attempts of a card are never at work at once where a return, a claim, a lapse and a stop come, in that order; and one is at work within three more claims.
///
/// Scenario: a return, a claim, a lapse and a stop come to a card whose turn began, as [`walked`] says; the return finds no Job yet.
///
/// Expected behavior:
/// - after each thing that happens at most one Job stands, and after the last claim that of the card's attempt stands, and no other.
#[tokio::test]
async fn two_attempts_of_a_card_are_never_at_work_where_a_return_a_claim_a_lapse_and_a_stop_come() {
    assert_eq!(walked([Returns, Claims, Lapses, Stops]).await, NONE);
}

/// Two attempts of a card are never at work at once where a return, a claim, a stop and a lapse come, in that order; and one is at work within three more claims.
///
/// Scenario: a return, a claim, a stop and a lapse come to a card whose turn began, as [`walked`] says; the return finds no Job yet.
///
/// Expected behavior:
/// - after each thing that happens at most one Job stands, and after the last claim that of the card's attempt stands, and no other.
#[tokio::test]
async fn two_attempts_of_a_card_are_never_at_work_where_a_return_a_claim_a_stop_and_a_lapse_come() {
    assert_eq!(walked([Returns, Claims, Stops, Lapses]).await, NONE);
}

/// Two attempts of a card are never at work at once where a return, a lapse, a claim and a stop come, in that order; and one is at work within three more claims.
///
/// Scenario: a return, a lapse, a claim and a stop come to a card whose turn began, as [`walked`] says; the return finds no Job yet.
///
/// Expected behavior:
/// - after each thing that happens at most one Job stands, and after the last claim that of the card's attempt stands, and no other.
#[tokio::test]
async fn two_attempts_of_a_card_are_never_at_work_where_a_return_a_lapse_a_claim_and_a_stop_come() {
    assert_eq!(walked([Returns, Lapses, Claims, Stops]).await, NONE);
}

/// Two attempts of a card are never at work at once where a return, a lapse, a stop and a claim come, in that order; and one is at work within three more claims.
///
/// Scenario: a return, a lapse, a stop and a claim come to a card whose turn began, as [`walked`] says; the return finds no Job yet.
///
/// Expected behavior:
/// - after each thing that happens at most one Job stands, and after the last claim that of the card's attempt stands, and no other.
#[tokio::test]
async fn two_attempts_of_a_card_are_never_at_work_where_a_return_a_lapse_a_stop_and_a_claim_come() {
    assert_eq!(walked([Returns, Lapses, Stops, Claims]).await, NONE);
}

/// Two attempts of a card are never at work at once where a return, a stop, a claim and a lapse come, in that order; and one is at work within three more claims.
///
/// Scenario: a return, a stop, a claim and a lapse come to a card whose turn began, as [`walked`] says; the return finds no Job yet.
///
/// Expected behavior:
/// - after each thing that happens at most one Job stands, and after the last claim that of the card's attempt stands, and no other.
#[tokio::test]
async fn two_attempts_of_a_card_are_never_at_work_where_a_return_a_stop_a_claim_and_a_lapse_come() {
    assert_eq!(walked([Returns, Stops, Claims, Lapses]).await, NONE);
}

/// Two attempts of a card are never at work at once where a return, a stop, a lapse and a claim come, in that order; and one is at work within three more claims.
///
/// Scenario: a return, a stop, a lapse and a claim come to a card whose turn began, as [`walked`] says; the return finds no Job yet.
///
/// Expected behavior:
/// - after each thing that happens at most one Job stands, and after the last claim that of the card's attempt stands, and no other.
#[tokio::test]
async fn two_attempts_of_a_card_are_never_at_work_where_a_return_a_stop_a_lapse_and_a_claim_come() {
    assert_eq!(walked([Returns, Stops, Lapses, Claims]).await, NONE);
}

/// Two attempts of a card are never at work at once where a lapse, a claim, a return and a stop come, in that order; and one is at work within three more claims.
///
/// Scenario: a lapse, a claim, a return and a stop come to a card whose turn began, as [`walked`] says; the lapse finds no claim yet.
///
/// Expected behavior:
/// - after each thing that happens at most one Job stands, and after the last claim that of the card's attempt stands, and no other.
#[tokio::test]
async fn two_attempts_of_a_card_are_never_at_work_where_a_lapse_a_claim_a_return_and_a_stop_come() {
    assert_eq!(walked([Lapses, Claims, Returns, Stops]).await, NONE);
}

/// Two attempts of a card are never at work at once where a lapse, a claim, a stop and a return come, in that order; and one is at work within three more claims.
///
/// Scenario: a lapse, a claim, a stop and a return come to a card whose turn began, as [`walked`] says; the lapse finds no claim yet.
///
/// Expected behavior:
/// - after each thing that happens at most one Job stands, and after the last claim that of the card's attempt stands, and no other.
#[tokio::test]
async fn two_attempts_of_a_card_are_never_at_work_where_a_lapse_a_claim_a_stop_and_a_return_come() {
    assert_eq!(walked([Lapses, Claims, Stops, Returns]).await, NONE);
}

/// Two attempts of a card are never at work at once where a lapse, a return, a claim and a stop come, in that order; and one is at work within three more claims.
///
/// Scenario: a lapse, a return, a claim and a stop come to a card whose turn began, as [`walked`] says; the lapse finds no claim yet.
///
/// Expected behavior:
/// - after each thing that happens at most one Job stands, and after the last claim that of the card's attempt stands, and no other.
#[tokio::test]
async fn two_attempts_of_a_card_are_never_at_work_where_a_lapse_a_return_a_claim_and_a_stop_come() {
    assert_eq!(walked([Lapses, Returns, Claims, Stops]).await, NONE);
}

/// Two attempts of a card are never at work at once where a lapse, a return, a stop and a claim come, in that order; and one is at work within three more claims.
///
/// Scenario: a lapse, a return, a stop and a claim come to a card whose turn began, as [`walked`] says; the lapse finds no claim yet.
///
/// Expected behavior:
/// - after each thing that happens at most one Job stands, and after the last claim that of the card's attempt stands, and no other.
#[tokio::test]
async fn two_attempts_of_a_card_are_never_at_work_where_a_lapse_a_return_a_stop_and_a_claim_come() {
    assert_eq!(walked([Lapses, Returns, Stops, Claims]).await, NONE);
}

/// Two attempts of a card are never at work at once where a lapse, a stop, a claim and a return come, in that order; and one is at work within three more claims.
///
/// Scenario: a lapse, a stop, a claim and a return come to a card whose turn began, as [`walked`] says; the lapse finds no claim yet.
///
/// Expected behavior:
/// - after each thing that happens at most one Job stands, and after the last claim that of the card's attempt stands, and no other.
#[tokio::test]
async fn two_attempts_of_a_card_are_never_at_work_where_a_lapse_a_stop_a_claim_and_a_return_come() {
    assert_eq!(walked([Lapses, Stops, Claims, Returns]).await, NONE);
}

/// Two attempts of a card are never at work at once where a lapse, a stop, a return and a claim come, in that order; and one is at work within three more claims.
///
/// Scenario: a lapse, a stop, a return and a claim come to a card whose turn began, as [`walked`] says; the lapse finds no claim yet.
///
/// Expected behavior:
/// - after each thing that happens at most one Job stands, and after the last claim that of the card's attempt stands, and no other.
#[tokio::test]
async fn two_attempts_of_a_card_are_never_at_work_where_a_lapse_a_stop_a_return_and_a_claim_come() {
    assert_eq!(walked([Lapses, Stops, Returns, Claims]).await, NONE);
}

/// Two attempts of a card are never at work at once where a stop, a claim, a return and a lapse come, in that order; and one is at work within three more claims.
///
/// Scenario: a stop, a claim, a return and a lapse come to a card whose turn began, as [`walked`] says; the stop is of an offer that no pool claimed.
///
/// Expected behavior:
/// - after each thing that happens at most one Job stands, and after the last claim that of the card's attempt stands, and no other.
#[tokio::test]
async fn two_attempts_of_a_card_are_never_at_work_where_a_stop_a_claim_a_return_and_a_lapse_come() {
    assert_eq!(walked([Stops, Claims, Returns, Lapses]).await, NONE);
}

/// Two attempts of a card are never at work at once where a stop, a claim, a lapse and a return come, in that order; and one is at work within three more claims.
///
/// Scenario: a stop, a claim, a lapse and a return come to a card whose turn began, as [`walked`] says; the stop is of an offer that no pool claimed.
///
/// Expected behavior:
/// - after each thing that happens at most one Job stands, and after the last claim that of the card's attempt stands, and no other.
#[tokio::test]
async fn two_attempts_of_a_card_are_never_at_work_where_a_stop_a_claim_a_lapse_and_a_return_come() {
    assert_eq!(walked([Stops, Claims, Lapses, Returns]).await, NONE);
}

/// Two attempts of a card are never at work at once where a stop, a return, a claim and a lapse come, in that order; and one is at work within three more claims.
///
/// Scenario: a stop, a return, a claim and a lapse come to a card whose turn began, as [`walked`] says; the stop is of an offer that no pool claimed.
///
/// Expected behavior:
/// - after each thing that happens at most one Job stands, and after the last claim that of the card's attempt stands, and no other.
#[tokio::test]
async fn two_attempts_of_a_card_are_never_at_work_where_a_stop_a_return_a_claim_and_a_lapse_come() {
    assert_eq!(walked([Stops, Returns, Claims, Lapses]).await, NONE);
}

/// Two attempts of a card are never at work at once where a stop, a return, a lapse and a claim come, in that order; and one is at work within three more claims.
///
/// Scenario: a stop, a return, a lapse and a claim come to a card whose turn began, as [`walked`] says; the stop is of an offer that no pool claimed.
///
/// Expected behavior:
/// - after each thing that happens at most one Job stands, and after the last claim that of the card's attempt stands, and no other.
#[tokio::test]
async fn two_attempts_of_a_card_are_never_at_work_where_a_stop_a_return_a_lapse_and_a_claim_come() {
    assert_eq!(walked([Stops, Returns, Lapses, Claims]).await, NONE);
}

/// Two attempts of a card are never at work at once where a stop, a lapse, a claim and a return come, in that order; and one is at work within three more claims.
///
/// Scenario: a stop, a lapse, a claim and a return come to a card whose turn began, as [`walked`] says; the stop is of an offer that no pool claimed.
///
/// Expected behavior:
/// - after each thing that happens at most one Job stands, and after the last claim that of the card's attempt stands, and no other.
#[tokio::test]
async fn two_attempts_of_a_card_are_never_at_work_where_a_stop_a_lapse_a_claim_and_a_return_come() {
    assert_eq!(walked([Stops, Lapses, Claims, Returns]).await, NONE);
}

/// Two attempts of a card are never at work at once where a stop, a lapse, a return and a claim come, in that order; and one is at work within three more claims.
///
/// Scenario: a stop, a lapse, a return and a claim come to a card whose turn began, as [`walked`] says; the stop is of an offer that no pool claimed.
///
/// Expected behavior:
/// - after each thing that happens at most one Job stands, and after the last claim that of the card's attempt stands, and no other.
#[tokio::test]
async fn two_attempts_of_a_card_are_never_at_work_where_a_stop_a_lapse_a_return_and_a_claim_come() {
    assert_eq!(walked([Stops, Lapses, Returns, Claims]).await, NONE);
}
