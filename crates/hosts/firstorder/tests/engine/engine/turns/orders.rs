// SPDX-License-Identifier: Apache-2.0
//! A pool whose runner keeps the protocol, and the engine that takes what it tells and advances the card, played in every order of a claim, a return, a lapse and a stop: two attempts of a card are never at work at once.

use std::collections::BTreeSet;

use flow_application::Attempt;
use wire::board::CardId;
use wire::flow::{AttemptRef, ReturnedLoss};

use super::whole::{Program, handed};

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

/// The things that happen, in each order.
const EACH: [Happens; 4] = [
    Happens::Claims,
    Happens::Returns,
    Happens::Lapses,
    Happens::Stops,
];

/// Returns every order of `rest`, each after `before`.
fn orders(before: &[Happens], rest: &[Happens]) -> Vec<Vec<Happens>> {
    if rest.is_empty() {
        return vec![before.to_vec()];
    }
    let mut all = Vec::new();
    for place in 0..rest.len() {
        let (mut before, mut rest) = (before.to_vec(), rest.to_vec());
        before.push(rest.remove(place));
        all.extend(orders(&before, &rest));
    }
    all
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
            program.seconds += 900;
            program.advances(card).await;
        }
        Happens::Stops => {
            program.tagged(card, "paused").await;
            program.advances(card).await;
            program.untagged(card, "paused").await;
        }
    }
    program.takes(card).await;
    program.advances(card).await;
}

/// Plays each order of [`EACH`] that `first` and then `second` begin, each on a card of its own whose turn the engine began, and returns how many it played and each fault that it found: a time at which two Jobs stood, and an order after which the attempt that the store keeps of the card was not at work, alone, within three more claims.
async fn walked(first: Happens, second: Happens) -> (usize, Vec<String>) {
    let mut program = Program::begun().await;
    let mut rest = EACH.to_vec();
    rest.retain(|happens| ![first, second].contains(happens));
    let played = orders(&[first, second], &rest);
    let mut faults = Vec::new();
    for all in &played {
        // The slots of the card before are free again.
        let emptied = program.both.empty.kept("DELETE FROM attempts").await;
        emptied.unwrap();
        let card = program.waiting().await;
        program.advances(card).await;
        let mut jobs = BTreeSet::new();
        for happens in all {
            play(&mut program, card, &mut jobs, *happens).await;
            if jobs.len() > 1 {
                faults.push(format!("{all:?}: {jobs:?} after {happens:?}"));
            }
        }
        let mut works = false;
        for _ in 0..3 {
            play(&mut program, card, &mut jobs, Happens::Claims).await;
            let kept = program.kept(card).await;
            let kept: Vec<_> = kept.iter().map(|kept| (kept.attempt, kept.is)).collect();
            let at_work: Vec<_> = jobs.iter().map(|job| (*job, Attempt::Claimed)).collect();
            works = jobs.len() == 1 && kept == at_work;
            if works {
                break;
            }
        }
        if !works {
            faults.push(format!("{all:?}: {jobs:?} at the end"));
        }
    }
    program.both.remove().await;
    (played.len(), faults)
}

/// Two attempts of a card are never at work at once where a claim and then a return come first; and one is at work within three more claims.
///
/// Scenario: a claim and a return come, and then a lapse and a stop, in each of their two orders, as [`walked`] says; the claim is handed the card's first offer.
///
/// Expected behavior:
/// - two orders are played; after each thing that happens at most one Job stands, and after the last claim that of the card's attempt stands, and no other.
#[tokio::test]
async fn two_attempts_of_a_card_are_never_at_work_where_a_claim_and_a_return_come_first() {
    let walked = walked(Happens::Claims, Happens::Returns).await;

    assert_eq!(walked, (2, vec![]));
}

/// Two attempts of a card are never at work at once where a claim and then a lapse come first; and one is at work within three more claims.
///
/// Scenario: a claim and a lapse come, and then a return and a stop, in each of their two orders, as [`walked`] says; the claim is handed the card's first offer.
///
/// Expected behavior:
/// - two orders are played; after each thing that happens at most one Job stands, and after the last claim that of the card's attempt stands, and no other.
#[tokio::test]
async fn two_attempts_of_a_card_are_never_at_work_where_a_claim_and_a_lapse_come_first() {
    let walked = walked(Happens::Claims, Happens::Lapses).await;

    assert_eq!(walked, (2, vec![]));
}

/// Two attempts of a card are never at work at once where a claim and then a stop come first; and one is at work within three more claims.
///
/// Scenario: a claim and a stop come, and then a return and a lapse, in each of their two orders, as [`walked`] says; the claim is handed the card's first offer.
///
/// Expected behavior:
/// - two orders are played; after each thing that happens at most one Job stands, and after the last claim that of the card's attempt stands, and no other.
#[tokio::test]
async fn two_attempts_of_a_card_are_never_at_work_where_a_claim_and_a_stop_come_first() {
    let walked = walked(Happens::Claims, Happens::Stops).await;

    assert_eq!(walked, (2, vec![]));
}

/// Two attempts of a card are never at work at once where a return and then a claim come first; and one is at work within three more claims.
///
/// Scenario: a return and a claim come, and then a lapse and a stop, in each of their two orders, as [`walked`] says; the return finds no Job yet.
///
/// Expected behavior:
/// - two orders are played; after each thing that happens at most one Job stands, and after the last claim that of the card's attempt stands, and no other.
#[tokio::test]
async fn two_attempts_of_a_card_are_never_at_work_where_a_return_and_a_claim_come_first() {
    let walked = walked(Happens::Returns, Happens::Claims).await;

    assert_eq!(walked, (2, vec![]));
}

/// Two attempts of a card are never at work at once where a return and then a lapse come first; and one is at work within three more claims.
///
/// Scenario: a return and a lapse come, and then a claim and a stop, in each of their two orders, as [`walked`] says; the return finds no Job yet.
///
/// Expected behavior:
/// - two orders are played; after each thing that happens at most one Job stands, and after the last claim that of the card's attempt stands, and no other.
#[tokio::test]
async fn two_attempts_of_a_card_are_never_at_work_where_a_return_and_a_lapse_come_first() {
    let walked = walked(Happens::Returns, Happens::Lapses).await;

    assert_eq!(walked, (2, vec![]));
}

/// Two attempts of a card are never at work at once where a return and then a stop come first; and one is at work within three more claims.
///
/// Scenario: a return and a stop come, and then a claim and a lapse, in each of their two orders, as [`walked`] says; the return finds no Job yet.
///
/// Expected behavior:
/// - two orders are played; after each thing that happens at most one Job stands, and after the last claim that of the card's attempt stands, and no other.
#[tokio::test]
async fn two_attempts_of_a_card_are_never_at_work_where_a_return_and_a_stop_come_first() {
    let walked = walked(Happens::Returns, Happens::Stops).await;

    assert_eq!(walked, (2, vec![]));
}

/// Two attempts of a card are never at work at once where a lapse and then a claim come first; and one is at work within three more claims.
///
/// Scenario: a lapse and a claim come, and then a return and a stop, in each of their two orders, as [`walked`] says; the lapse finds no claim yet.
///
/// Expected behavior:
/// - two orders are played; after each thing that happens at most one Job stands, and after the last claim that of the card's attempt stands, and no other.
#[tokio::test]
async fn two_attempts_of_a_card_are_never_at_work_where_a_lapse_and_a_claim_come_first() {
    let walked = walked(Happens::Lapses, Happens::Claims).await;

    assert_eq!(walked, (2, vec![]));
}

/// Two attempts of a card are never at work at once where a lapse and then a return come first; and one is at work within three more claims.
///
/// Scenario: a lapse and a return come, and then a claim and a stop, in each of their two orders, as [`walked`] says; the lapse finds no claim yet.
///
/// Expected behavior:
/// - two orders are played; after each thing that happens at most one Job stands, and after the last claim that of the card's attempt stands, and no other.
#[tokio::test]
async fn two_attempts_of_a_card_are_never_at_work_where_a_lapse_and_a_return_come_first() {
    let walked = walked(Happens::Lapses, Happens::Returns).await;

    assert_eq!(walked, (2, vec![]));
}

/// Two attempts of a card are never at work at once where a lapse and then a stop come first; and one is at work within three more claims.
///
/// Scenario: a lapse and a stop come, and then a claim and a return, in each of their two orders, as [`walked`] says; the lapse finds no claim yet.
///
/// Expected behavior:
/// - two orders are played; after each thing that happens at most one Job stands, and after the last claim that of the card's attempt stands, and no other.
#[tokio::test]
async fn two_attempts_of_a_card_are_never_at_work_where_a_lapse_and_a_stop_come_first() {
    let walked = walked(Happens::Lapses, Happens::Stops).await;

    assert_eq!(walked, (2, vec![]));
}

/// Two attempts of a card are never at work at once where a stop and then a claim come first; and one is at work within three more claims.
///
/// Scenario: a stop and a claim come, and then a return and a lapse, in each of their two orders, as [`walked`] says; the stop is of an offer that no pool claimed.
///
/// Expected behavior:
/// - two orders are played; after each thing that happens at most one Job stands, and after the last claim that of the card's attempt stands, and no other.
#[tokio::test]
async fn two_attempts_of_a_card_are_never_at_work_where_a_stop_and_a_claim_come_first() {
    let walked = walked(Happens::Stops, Happens::Claims).await;

    assert_eq!(walked, (2, vec![]));
}

/// Two attempts of a card are never at work at once where a stop and then a return come first; and one is at work within three more claims.
///
/// Scenario: a stop and a return come, and then a claim and a lapse, in each of their two orders, as [`walked`] says; the stop is of an offer that no pool claimed.
///
/// Expected behavior:
/// - two orders are played; after each thing that happens at most one Job stands, and after the last claim that of the card's attempt stands, and no other.
#[tokio::test]
async fn two_attempts_of_a_card_are_never_at_work_where_a_stop_and_a_return_come_first() {
    let walked = walked(Happens::Stops, Happens::Returns).await;

    assert_eq!(walked, (2, vec![]));
}

/// Two attempts of a card are never at work at once where a stop and then a lapse come first; and one is at work within three more claims.
///
/// Scenario: a stop and a lapse come, and then a claim and a return, in each of their two orders, as [`walked`] says; the stop is of an offer that no pool claimed.
///
/// Expected behavior:
/// - two orders are played; after each thing that happens at most one Job stands, and after the last claim that of the card's attempt stands, and no other.
#[tokio::test]
async fn two_attempts_of_a_card_are_never_at_work_where_a_stop_and_a_lapse_come_first() {
    let walked = walked(Happens::Stops, Happens::Lapses).await;

    assert_eq!(walked, (2, vec![]));
}
