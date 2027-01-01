// SPDX-License-Identifier: Apache-2.0
//! The clause of the cards that wait for a pool: each is due once its organisation has one, and no other card is.

use std::num::NonZeroU16;

use flow_domain::LeaseNumber;
use wire::Time;
use wire::access::OrganisationId;
use wire::board::CardId;

use crate::suite::Stores;
use crate::suite::given::{
    ORGANISATION, OTHER, at, by_token, card, engine, fenced, fenced_in, organisation, sure,
};
use crate::{Cell, Store};

/// A card whose offer found no pool is due from when its organisation has one, whichever of the two is kept first, whatever its own due time, until a step of it is kept again; no other card is, no later pool makes one due, and one organisation's pool makes none of another's due.
///
/// Scenario: a lease is claimed at 0 s, and a unit at 1 s keeps the card 1 of `acme` as failing. Units at 1 s keep that the offers of `acme`'s cards 1 to 5, the card 2 due at 900 s and the others at no time, and of `beta`'s card 1 found no pool. A unit of `acme`'s at 2 s keeps the card 3 due at no time, the card 4 as failing and due at 800 s, and the card 6, which waits for no pool, due at no time; and makes the card 5 due at 700 s. A unit that keeps that the offer of the card 6 found no pool is dropped. `acme` gets the pool `main`; a unit then keeps the cards 1, 2 and 5 due at no time; `acme` gets the pool `second`; and a unit keeps that the offer of the card 6 found no pool. After each of the last five, what is due at 5 s is read: the organisations by the cell's side, and each organisation's cards by its own store.
///
/// Expected behavior:
/// - before `acme` has a pool, nothing is due; the card 1 has no due time and has failed since no time;
/// - once it has one, `acme` alone is due, by its cards 5, 2 and 1, in the order of their own due times, the one with none last;
/// - once those three are kept, nothing is due, nor once `acme` has the pool `second`;
/// - the card 6 is due as soon as its unit is kept.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_card_that_found_no_pool_is_due_once_its_organisation_has_one<S: Stores>(stores: &S) {
    let (acme, beta) = (organisation(ORGANISATION), organisation(OTHER));
    let store = stores.store();
    let number = engine(stores, at(0, 0)).await;
    let unit = fenced(stores, at(1, 0), number).await;
    let failing = store.keep_failing(unit, card(1), at(1, 0), at(11, 0)).await;
    stores.finish(sure(failing, "keep_failing")).await;
    for n in 1..=5 {
        let due = (n == 2).then(|| at(900, 0));
        awaits(stores, &acme, number, card(n), due).await;
    }
    awaits(stores, &beta, number, card(1), None).await;
    let unit = fenced(stores, at(2, 0), number).await;
    let (unit, own) = sure(store.due_at(unit, card(1)).await, "due_at");
    let (unit, since) = sure(store.failing_since(unit, card(1)).await, "failing_since");
    let unit = sure(store.keep_due(unit, card(3), None).await, "keep_due");
    let failing = store.keep_failing(unit, card(4), at(2, 0), at(800, 0));
    let unit = sure(failing.await, "keep_failing");
    let unit = sure(store.keep_due(unit, card(6), None).await, "keep_due");
    let made = store.make_due(unit, &[card(5)], at(700, 0)).await;
    stores.finish(sure(made, "make_due")).await;
    let unit = fenced(stores, at(3, 0), number).await;
    let dropped = store.await_pool(unit, card(6), at(3, 0), None).await;
    drop(sure(dropped, "await_pool"));

    let before = due(stores, [&acme, &beta]).await;
    stores.make_pool(&acme, &by_token("main", 1)).await;
    let first = due(stores, [&acme, &beta]).await;
    let mut unit = fenced(stores, at(4, 0), number).await;
    for n in [1, 2, 5] {
        unit = sure(store.keep_due(unit, card(n), None).await, "keep_due");
    }
    stores.finish(unit).await;
    let stepped = due(stores, [&acme, &beta]).await;
    stores.make_pool(&acme, &by_token("second", 1)).await;
    let second = due(stores, [&acme, &beta]).await;
    awaits(stores, &acme, number, card(6), None).await;
    let raced = due(stores, [&acme, &beta]).await;

    let none = (vec![], [vec![], vec![]]);
    assert_eq!((own, since), (None, None));
    assert_eq!(before, none);
    let waited = [5, 2, 1].map(card).to_vec();
    assert_eq!(first, (vec![acme.clone()], [waited, vec![]]));
    assert_eq!((stepped, second), (none.clone(), none));
    assert_eq!(raced, (vec![acme], [vec![card(6)], vec![]]));
}

/// Keeps, in a unit of the organisation `id` at 1 s, fenced for the lease numbered `number`, that the offer of `card` found no pool then, and `due` as when it is next due.
async fn awaits<S: Stores>(
    stores: &S,
    id: &OrganisationId,
    number: LeaseNumber,
    card: CardId,
    due: Option<Time>,
) {
    let unit = fenced_in(stores, id, at(1, 0), number).await;
    let store = stores.store_of(id);
    let kept = store.await_pool(unit, card, at(1, 0), due).await;
    stores.finish(sure(kept, "await_pool")).await;
}

/// Returns which organisations the cell's side finds due at 5 s, and the cards of each of `ids` that are due by then.
pub(super) async fn due<S: Stores>(
    stores: &S,
    ids: [&OrganisationId; 2],
) -> (Vec<OrganisationId>, [Vec<CardId>; 2]) {
    let found = stores.cell(at(5, 0)).organisations_due(None).await;
    let ten = sure(NonZeroU16::new(10).ok_or("zero"), "a limit");
    let mut cards = [vec![], vec![]];
    for (id, cards) in ids.into_iter().zip(&mut cards) {
        *cards = sure(stores.store_of(id).due(at(5, 0), ten).await, "due");
    }
    (sure(found, "organisations_due"), cards)
}
