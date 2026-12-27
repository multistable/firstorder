// SPDX-License-Identifier: Apache-2.0
//! The clauses of the attempts of a card's turns: a turn has one at a time, an offer (of an attempt) is removed whole, a claimed attempt that is stopped stands and says since when, and a second unit waits for the lock of a card's attempts.

use flow_domain::{Attempt, KeptAttempt};
use wire::Time;
use wire::flow::AttemptRef;

use crate::suite::Stores;
use crate::suite::given::{
    ORGANISATION, at, attempts_in, card, engine, offer, order, organisation, ready, sure, turn,
};
use crate::{Attempts, Store};

/// Returns the attempt that `order(card, turn, attempt)` names, at `place`, stopped since `stopped`.
fn kept(names: (u8, u32, u32), place: Attempt, stopped: Option<Time>) -> KeptAttempt {
    let order = order(ORGANISATION, names.0, names.1, names.2);
    KeptAttempt {
        attempt: AttemptRef {
            card: order.card,
            turn: order.turn,
            attempt: order.attempt,
        },
        place,
        stopped,
    }
}

/// A turn has one attempt at a time: a next one is kept only once the one before is removed, whatever its number, beside the attempts of the card's other turns and of other cards; and a unit dropped keeps and removes none.
///
/// Scenario: units at 1 s keep as offered the attempt 1 of the card 1's turn 1, then the attempt 2 of that turn, then the attempt 1 of the card's turn 2, which is the greatest number that a turn has, and then the attempt 1 of the card 2's turn 1. A unit at 2 s keeps an attempt of the card 3 and is dropped, and another removes that of the card 1's turn 1 and is dropped. The attempts of each card are read. Then a unit at 3 s removes the attempt of the card 1's turn 1, the attempts of the cards 1 and 2 are read, and the attempt 2 of that turn is kept.
///
/// Expected behavior:
/// - the attempt 2 is answered as none while the attempt 1 stands, and kept once it is removed; each other is kept;
/// - each card's attempts read as offered, by their turn, the card 1's first as its attempt 1; and the card 3 has none;
/// - once it is removed, the card 1 has the attempt of its other turn alone, until the attempt 2 is kept, and the card 2 has its own still.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_turn_has_one_attempt_at_a_time<S: Stores>(stores: &S) {
    let ours = organisation(ORGANISATION);
    let attempts = stores.attempts();
    let number = engine(stores, at(0, 0)).await;
    let last = u32::MAX;

    let mut made = Vec::new();
    for (card, turn, attempt) in [(1, 1, 1), (1, 1, 2), (1, last, 1), (2, 1, 1)] {
        let order = order(ORGANISATION, card, turn, attempt);
        made.push(offer(stores, &ours, number, at(1, 0), &order).await);
    }
    let unit = ready(stores, &ours, at(2, 0), number, card(3)).await;
    let dropped = order(ORGANISATION, 3, 1, 1);
    drop(sure(
        attempts.keep_offer(unit, &dropped, at(2, 0)).await,
        "keep_offer",
    ));
    let unit = ready(stores, &ours, at(2, 0), number, card(1)).await;
    drop(sure(
        attempts.remove_offer(unit, card(1), turn(1)).await,
        "remove_offer",
    ));
    let mut read = Vec::new();
    for n in [1, 2, 3] {
        read.push(attempts_in(stores, &ours, card(n)).await);
    }
    let unit = ready(stores, &ours, at(3, 0), number, card(1)).await;
    let removed = attempts.remove_offer(unit, card(1), turn(1)).await;
    stores.finish(sure(removed, "remove_offer")).await;
    for n in [1, 2] {
        read.push(attempts_in(stores, &ours, card(n)).await);
    }
    let next = order(ORGANISATION, 1, 1, 2);
    made.push(offer(stores, &ours, number, at(3, 0), &next).await);
    read.push(attempts_in(stores, &ours, card(1)).await);

    let offered = |names| kept(names, Attempt::Offered, None);
    assert_eq!(made, [true, false, true, true, true]);
    assert_eq!(
        read,
        [
            vec![offered((1, 1, 1)), offered((1, last, 1))],
            vec![offered((2, 1, 1))],
            vec![],
            vec![offered((1, last, 1))],
            vec![offered((2, 1, 1))],
            vec![offered((1, 1, 2)), offered((1, last, 1))],
        ]
    );
}

/// A claimed attempt that is stopped stands, leaving, and says since when, to the microsecond, and no attempt of another turn of the card, or of another card's, is stopped with it; the next attempt of its turn is not kept beside it.
///
/// Scenario: the attempts of the card 1's turns 1 and 2 and of the card 2's turn 1 are kept as offered at 1 s, and a pool claims all three. A unit at 2 s and 7 µs stops that of the card 1's turn 1. The card 1's attempts are read before, and both cards' after. Last, the attempt 2 of the card 1's turn 1 is kept at 3 s, and that of its turn 2.
///
/// Expected behavior:
/// - the card 1's read as claimed at first, and stopped at no time;
/// - after it, that of its turn 1 is leaving, stopped since 2 s and 7 µs, and that of its turn 2 and the card 2's are claimed still, and stopped at no time;
/// - each attempt 2 is answered as none.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_stopped_attempt_stands_and_says_since_when<S: Stores>(stores: &S) {
    let ours = organisation(ORGANISATION);
    let number = engine(stores, at(0, 0)).await;
    for (c, n) in [(1, 1), (1, 2), (2, 1)] {
        let order = order(ORGANISATION, c, n, 1);
        assert!(offer(stores, &ours, number, at(1, 0), &order).await);
        stores.take_attempt(&ours, card(c), turn(n)).await;
    }

    let before = attempts_in(stores, &ours, card(1)).await;
    let unit = ready(stores, &ours, at(2, 7), number, card(1)).await;
    let stopped = stores
        .attempts()
        .keep_stopped(unit, card(1), turn(1), at(2, 7))
        .await;
    stores.finish(sure(stopped, "keep_stopped")).await;
    let after = attempts_in(stores, &ours, card(1)).await;
    let beside = attempts_in(stores, &ours, card(2)).await;
    let mut next = Vec::new();
    for n in [1, 2] {
        let order = order(ORGANISATION, 1, n, 2);
        next.push(offer(stores, &ours, number, at(3, 0), &order).await);
    }

    let claimed = |c, n| kept((c, n, 1), Attempt::Claimed, None);
    assert_eq!(before, [claimed(1, 1), claimed(1, 2)]);
    let leaving = kept((1, 1, 1), Attempt::Leaving, Some(at(2, 7)));
    assert_eq!(after, [leaving, claimed(1, 2)]);
    assert_eq!(beside, [claimed(2, 1)]);
    assert_eq!(next, [false, false]);
}

/// A unit that locks a card's attempts that another holds waits until the other ends, though the other has written nothing, and then reads what it kept; and it does not wait for a unit that holds another card's.
///
/// Scenario: the attempts of the card 1's and the card 2's turn 1 are kept as offered. A unit locks the card 1's attempts, and writes nothing; a unit locks the card 2's, and reads them; a third is asked to lock the card 1's, and once it waits, the first is fenced, removes the attempt and is kept.
///
/// Expected behavior:
/// - the unit of the card 2 reads its attempt, while the first holds the card 1's;
/// - the third waits, which the store's tests see, for the first's lock alone;
/// - it then reads that the card 1 has no attempt.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_second_unit_waits_for_the_lock_of_a_cards_attempts<S: Stores>(stores: &S) {
    let ours = organisation(ORGANISATION);
    let (attempts, other) = (stores.attempts(), stores.attempts());
    let number = engine(stores, at(0, 0)).await;
    for n in [1, 2] {
        let order = order(ORGANISATION, n, 1, 1);
        assert!(offer(stores, &ours, number, at(1, 0), &order).await);
    }

    let unit = stores.begin(at(2, 0)).await;
    let (holding, _) = sure(attempts.lock_attempts(unit, card(1)).await, "lock_attempts");
    let beside = attempts_in(stores, &ours, card(2)).await;
    let second = stores.begin(at(3, 0)).await;
    let (locked, ()) = stores
        .both(other.lock_attempts(second, card(1)), async {
            stores.waiting().await;
            let unit = sure(stores.store().fence(holding, number).await, "fence");
            let removed = attempts.remove_offer(unit, card(1), turn(1)).await;
            stores.finish(sure(removed, "remove_offer")).await;
        })
        .await;
    let (_, read) = sure(locked, "lock_attempts");

    assert_eq!(beside, [kept((2, 1, 1), Attempt::Offered, None)]);
    assert_eq!(read, []);
}
