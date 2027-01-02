// SPDX-License-Identifier: Apache-2.0
//! The clauses of the cards that an organisation's pause concerns: those that have an attempt are made due by the one call, and those whose turn the pause kept back by the other, and no other card by either.

use crate::Store;
use crate::suite::Stores;
use crate::suite::attempts::shared::handed_out;
use crate::suite::due::pool::due;
use crate::suite::given::{
    ORGANISATION, OTHER, at, by_token, card, engine, fenced, fenced_in, kept_in, offer, order,
    organisation, sure,
};

/// A card that waits for its organisation to be resumed is made due by the call that makes those due, once, and by nothing that makes due a card that waits for a pool; a step of it that is kept before ends its wait; no other card is made due, and none of another organisation's.
///
/// Scenario: a lease is claimed at 0 s, and a unit at 1 s keeps the card 1 of `acme` as failing. Units at 1 s keep that a pause kept back the offers of `acme`'s cards 1 to 6, the card 6 having waited for a pool before, and of `beta`'s card 1; and `acme`'s make its card 2 due at 900 s. A unit of `acme`'s at 2 s reads the card 1's due time and since when it has failed; keeps the card 3 due at no time, the card 4 as failing and due at 800 s, that the offer of the card 5 found no pool, and the card 7, which waits for nothing, due at no time. `acme` gets the pool `main`. A unit at 3 s makes due what waits for `acme` to be resumed, and is dropped, and one at 4 s does it and is kept. A unit then keeps the cards 1, 2, 5 and 6 due at no time, and one at 5 s makes due once more what waits for `acme` to be resumed. What is due by 5 s is read after the pool, after the unit dropped and after each kept one.
///
/// Expected behavior:
/// - the card 1 has no due time, and has failed since no time, once it is kept so;
/// - before `acme` is resumed its card 5 alone is due, since it has a pool, and that still after the unit dropped;
/// - then its cards 1, 2 and 6 are due too, before the card 5, which has no due time of its own;
/// - once those four are kept, nothing is due, nor once what waits is made due again; and `beta` is never due.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_card_that_a_pause_kept_back_is_made_due_once_and_no_other_is<S: Stores>(stores: &S) {
    let (acme, beta) = (organisation(ORGANISATION), organisation(OTHER));
    let store = stores.store();
    let number = engine(stores, at(0, 0)).await;
    let unit = fenced(stores, at(1, 0), number).await;
    let failing = store.keep_failing(unit, card(1), at(1, 0), at(11, 0)).await;
    let unit = sure(failing, "keep_failing");
    let waits = store.await_pool(unit, card(6), at(1, 0), None).await;
    let mut unit = sure(waits, "await_pool");
    for n in 1..=6 {
        let kept = store.await_resume(unit, card(n), at(1, 0)).await;
        unit = sure(kept, "await_resume");
    }
    let later = store.make_due(unit, &[card(2)], at(900, 0)).await;
    stores.finish(sure(later, "make_due")).await;
    let unit = fenced_in(stores, &beta, at(1, 0), number).await;
    let theirs = stores.store_of(&beta);
    let kept = theirs.await_resume(unit, card(1), at(1, 0)).await;
    stores.finish(sure(kept, "await_resume")).await;
    let unit = fenced(stores, at(2, 0), number).await;
    let (unit, own) = sure(store.due_at(unit, card(1)).await, "due_at");
    let (unit, since) = sure(store.failing_since(unit, card(1)).await, "failing_since");
    let unit = sure(store.keep_due(unit, card(3), None).await, "keep_due");
    let failing = store.keep_failing(unit, card(4), at(2, 0), at(800, 0));
    let unit = sure(failing.await, "keep_failing");
    let waits = store.await_pool(unit, card(5), at(2, 0), None).await;
    let unit = sure(waits, "await_pool");
    let unit = sure(store.keep_due(unit, card(7), None).await, "keep_due");
    stores.finish(unit).await;
    stores.make_pool(&acme, &by_token("main", 1)).await;

    let mut read = vec![due(stores, [&acme, &beta]).await];
    let unit = fenced(stores, at(3, 0), number).await;
    let made = store.make_resumed_due(unit, at(3, 0)).await;
    drop(sure(made, "make_resumed_due"));
    read.push(due(stores, [&acme, &beta]).await);
    let unit = fenced(stores, at(4, 0), number).await;
    let made = store.make_resumed_due(unit, at(4, 0)).await;
    stores.finish(sure(made, "make_resumed_due")).await;
    read.push(due(stores, [&acme, &beta]).await);
    let mut unit = fenced(stores, at(5, 0), number).await;
    for n in [1, 2, 5, 6] {
        unit = sure(store.keep_due(unit, card(n), None).await, "keep_due");
    }
    stores.finish(unit).await;
    read.push(due(stores, [&acme, &beta]).await);
    let unit = fenced(stores, at(5, 0), number).await;
    let made = store.make_resumed_due(unit, at(5, 0)).await;
    stores.finish(sure(made, "make_resumed_due")).await;
    read.push(due(stores, [&acme, &beta]).await);

    assert_eq!((own, since), (None, None));
    let none = (vec![], [vec![], vec![]]);
    let found = |cards: &[u8]| {
        let cards = cards.iter().map(|n| card(*n)).collect();
        (vec![acme.clone()], [cards, vec![]])
    };
    let pooled = found(&[5]);
    assert_eq!(
        read,
        [
            pooled.clone(),
            pooled,
            found(&[1, 2, 6, 5]),
            none.clone(),
            none
        ]
    );
}

/// Each card of which the store keeps an attempt, wherever the attempt is, is made due by the call that makes those due, and stays due at its own time where that is earlier; no other card is, and none of another organisation's.
///
/// Scenario: a lease is claimed at 0 s. In `acme`, the attempts of the cards 1 and 2 are offered at 1 s, and those of the card 3 and of the card 4's turns 1 and 2 are claimed. A unit at 1 s keeps the card 1 due at 2 s, the card 2 at 900 s and the cards 3 and 5 due at no time; the card 5 has no attempt, and the card 4 was never due. `beta`'s card 1 has an attempt that is offered. A unit of `acme`'s at 4 s makes due each card that has an attempt, and each organisation's due times are read.
///
/// Expected behavior:
/// - the card 1 is due at 2 s still, the cards 2, 3 and 4 at 4 s, and the card 5 at no time;
/// - `beta`'s card 1 is due at no time.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn each_card_that_has_an_attempt_is_made_due_and_no_other_is<S: Stores>(stores: &S) {
    let (acme, beta) = (organisation(ORGANISATION), organisation(OTHER));
    let store = stores.store();
    let number = engine(stores, at(0, 0)).await;
    for n in [1, 2] {
        let order = order(ORGANISATION, n, 1, 1);
        assert!(offer(stores, &acme, number, at(1, 0), &order).await);
    }
    for (n, turn) in [(3, 1), (4, 1), (4, 2)] {
        handed_out(stores, &acme, number, &order(ORGANISATION, n, turn, 1)).await;
    }
    let theirs = order(OTHER, 1, 1, 1);
    assert!(offer(stores, &beta, number, at(1, 0), &theirs).await);
    let mut unit = fenced(stores, at(1, 0), number).await;
    for (n, own) in [
        (1, Some(at(2, 0))),
        (2, Some(at(900, 0))),
        (3, None),
        (5, None),
    ] {
        unit = sure(store.keep_due(unit, card(n), own).await, "keep_due");
    }
    stores.finish(unit).await;

    let unit = fenced(stores, at(4, 0), number).await;
    let made = store.make_attempted_due(unit, at(4, 0)).await;
    stores.finish(sure(made, "make_attempted_due")).await;
    let cards = [1, 2, 3, 4, 5].map(card);
    let (_, in_acme) = kept_in(stores, &acme, at(5, 0), number, &cards).await;
    let (_, in_beta) = kept_in(stores, &beta, at(5, 0), number, &[card(1)]).await;

    let then = Some(at(4, 0));
    assert_eq!(in_acme, [Some(at(2, 0)), then, then, then, None]);
    assert_eq!(in_beta, [None]);
}
