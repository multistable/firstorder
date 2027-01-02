// SPDX-License-Identifier: Apache-2.0
//! The queue (of offers) as the engine and a pool's calls keep it between them: two calls at once, a card whose priority changes while it waits, and a turn that a pause withdrew. The order itself is the domain's, whose tests hold it.

use board_ports::Store as _;
use board_ports::suite::Stores as _;
use flow_application::{Advanced, Attempts as _, Turned};
use flow_domain::Queued;
use pg::TestDatabase;
use wire::board::{CardEdited, Priority};
use wire::flow::{AttemptRef, Ending, TurnNumber};
use wire::log::Event;

use super::meeting::open;
use super::{begun, claims, handed, offered, order};
use crate::engine::arrivals::reference;
use crate::engine::turns::Program;
use crate::engine::{at, card};

/// Returns the priority `n`.
fn priority(n: u8) -> Priority {
    n.try_into().unwrap()
}

/// Returns a program whose pool has one slot of a build, driven by hand from the second after 1 s.
async fn of_one_slot() -> Program {
    let (both, lease) = begun(1).await;
    both.driven(lease, 1)
}

/// Of two claims of a pool at once none hands out an offer (of an attempt) twice, and none passes over one that is free: the first passes over the one that another unit holds alone, and the second, which waits for the first, is handed that one before a later one.
///
/// Scenario: the attempts of the cards 1, 2 and 3 are offered in that order to a pool of 3 slots, and a unit locks the card 2's as the engine does. A call that says that the pool holds nothing claims, and stays open, and the attempt of the card 4 is offered. A second call, which names what the first is handed, claims, and once it waits, the engine's unit ends and the first's is kept.
///
/// Expected behavior:
/// - the first waits for none, and is handed the attempts of the cards 1 and 3;
/// - the second is handed the card 2's for the one slot left, and neither the card 4's nor any of the first's.
#[tokio::test]
async fn of_two_claims_at_once_none_hands_out_an_offer_twice_or_passes_over_one_that_is_free() {
    let (both, lease) = begun(3).await;
    for (seconds, n) in [(2, 1), (3, 2), (4, 3)] {
        let order = order(&both, n, 1);
        assert!(offered(&both, &both.attempts(), seconds, lease, &order).await);
    }
    let engines = both.locked(5, &[card(2)]).await;
    let locked = both.attempts().lock_attempts(engines, card(2)).await;
    let (engines, _) = locked.unwrap();

    let (unit, one) = open(&both, 6).await;
    let last = order(&both, 4, 1);
    assert!(offered(&both, &both.attempts(), 7, lease, &last).await);
    let names = [1, 3].map(|n| reference(n, 1));
    let (two, ()) = TestDatabase::both(claims(&both, 8, "one", Some(&names)), async {
        both.empty.waiting().await;
        both.board(5).finish(engines).await.unwrap();
        both.board(6).finish(unit).await.unwrap();
    })
    .await;
    both.remove().await;

    assert_eq!(handed(&one), [names.to_vec(), vec![]]);
    assert_eq!(handed(&two.unwrap()), [vec![reference(2, 1)], vec![]]);
}

/// A card whose priority a person changes while it waits takes its new place at the engine's next look: the change makes the card due, its advance keeps the new priority with its offer (of an attempt), and neither its work order nor when its turn asked changes by it.
///
/// Scenario: the turns of two cards of the priority 2 begin, one after the other, for a pool with one slot of a build, and the engine follows the log and advances both. A person gives the second card the priority 1; the engine follows that, and advances the card; and the pool claims.
///
/// Expected behavior:
/// - by the change the second card alone is due, and it waits for no time;
/// - its offer is as it was, signed, but for its priority, which was 2 and is 1;
/// - the pool is handed the second card's attempt, and not the first's.
#[tokio::test]
async fn a_card_whose_priority_changes_while_it_waits_takes_its_new_place() {
    let mut program = of_one_slot().await;
    let (first, second) = (program.waiting().await, program.waiting().await);
    for card in [first, second] {
        program.advances(card).await;
    }
    let asked = at(program.seconds);
    program.follows().await;
    for card in [first, second] {
        program.advances(card).await;
    }
    let before = program.offer(second).await;
    let edited = CardEdited {
        title: None,
        body: None,
        r#type: None,
        priority: Some(priority(1)),
    };

    program.writes(Event::CardEdited(edited), second).await;
    program.follows().await;
    let due = program.both.due(program.seconds).await;
    let waits = program.advances(second).await;
    let mut after = program.offer(second).await;
    let handed = program.hands(&[]).await;
    program.both.remove().await;

    assert_eq!(due, [second]);
    assert_eq!(waits, Advanced::Waits { until: None });
    let queued = |n| Queued {
        priority: priority(n),
        asked,
    };
    assert_eq!([before.queued, after.queued], [2, 1].map(queued));
    assert!(before.is_signed, "{before:?}");
    after.queued = before.queued;
    assert_eq!(after, before);
    assert_eq!(handed, [reference(2, 1)]);
}

/// A turn that a pause withdrew before any pool claimed its attempt keeps its place: begun again once the organisation is resumed, it asked when it first did, and goes before one that asked meanwhile.
///
/// Scenario: the turn of a card begins, for a pool with one slot of a build. The organisation is paused, and the engine advances the card. It is resumed; the turn of another card of the same priority begins, and then the first card's again; and the pool claims.
///
/// Expected behavior:
/// - the pause ends the first card's turn 1, stopped, and after it the other's turn 1 begins, and then the first's turn 2;
/// - the turn 2 asked when the turn 1 did, and the pool is handed its attempt, and not the other's.
#[tokio::test]
async fn a_turn_that_a_pause_withdrew_keeps_its_place() {
    let mut program = of_one_slot().await;
    let (first, other) = (program.waiting().await, program.waiting().await);

    program.advances(first).await;
    let asked = at(program.seconds);
    program.paused().await;
    let mut turned = vec![program.advances(first).await];
    program.resumed().await;
    for card in [other, first] {
        turned.push(program.advances(card).await);
    }
    let queued = program.offer(first).await.queued;
    let handed = program.hands(&[]).await;
    program.both.remove().await;

    let again = AttemptRef {
        turn: TurnNumber::FIRST.next(),
        ..reference(1, 1)
    };
    assert_eq!(
        turned,
        [
            Turned::Ended(reference(1, 1), Ending::Stopped),
            Turned::Began(reference(2, 1)),
            Turned::Began(again),
        ]
        .map(Advanced::Turned)
    );
    let priority = priority(2);
    assert_eq!(queued, Queued { priority, asked });
    assert_eq!(handed, [again]);
}
