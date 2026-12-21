// SPDX-License-Identifier: Apache-2.0
//! The clauses of two units on the fleet: the second waits for the first's lock, and a wait is given up in time.

use crate::suite::Stores;
use crate::suite::given::{at, card, engine, fenced, seq, sure};
use crate::{Failure, Store};

/// A unit fenced while another is fenced waits until the other ends, then reads what the other kept.
///
/// Scenario: a lease is claimed at 0 s. A first unit at 1 s is fenced for it and makes the card 1 due through the line 1; a second unit at 2 s is fenced for it while the first is, and the first is kept once the second waits; the second reads the engine's place and the card's due time.
///
/// Expected behavior:
/// - the second unit's fence waits, which the store's tests see;
/// - it reads the place as the line 1, and the card as due at 1 s.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_second_fence_waits_for_the_first_and_reads_what_it_kept<S: Stores>(stores: &S) {
    let (store, other) = (stores.store(), stores.store());
    let number = engine(stores, at(0, 0)).await;
    let unit = fenced(stores, at(1, 0), number).await;
    let fencing = sure(
        store.mark_due(unit, &[card(1)], at(1, 0), seq(1)).await,
        "mark_due",
    );
    let waiting = stores.begin(at(2, 0)).await;

    let (second, ()) = stores
        .both(other.fence(waiting, number), async {
            stores.waiting().await;
            stores.finish(fencing).await;
        })
        .await;
    let unit = sure(second, "fence");
    let (unit, place) = sure(store.place(unit).await, "place");
    let (_, due) = sure(store.due_at(unit, card(1)).await, "due_at");

    assert_eq!(place, Some(seq(1)));
    assert_eq!(due, Some(at(1, 0)));
}

/// A unit that waits for the fleet's lock past the time that the store gives a wait meets `Busy`.
///
/// Scenario: a lease is claimed at 0 s. A first unit is fenced for it and never ends; a second unit is fenced for it while the first is.
///
/// Expected behavior:
/// - the second unit's fence is `Busy`.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_wait_for_the_fleet_past_its_time_is_busy<S: Stores>(stores: &S) {
    let store = stores.store();
    let number = engine(stores, at(0, 0)).await;
    let fencing = fenced(stores, at(1, 0), number).await;
    let unit = stores.begin(at(1, 0)).await;
    let busy = store.fence(unit, number).await.err();
    drop(fencing);

    assert_eq!(busy, Some(Failure::Busy));
}
