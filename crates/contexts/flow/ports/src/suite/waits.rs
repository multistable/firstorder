// SPDX-License-Identifier: Apache-2.0
//! The clauses of two units on the fleet: the second waits for the first's lock, and a wait is given up in time.

use crate::suite::Stores;
use crate::suite::given::{at, card, held, lease, seq, sure, taken};
use crate::{Failure, Store};

/// A unit that holds the lease while another holds it waits until the other ends, then reads what the other kept.
///
/// Scenario: the lease 1 is taken at 0 s. A first unit at 1 s holds it and makes the card 1 due through the line 1; a second unit at 2 s holds it while the first holds it, and the first is kept once the second waits; the second reads the engine's place and the card's due time.
///
/// Expected behavior:
/// - the second unit's hold waits, which the store's tests see;
/// - it reads the place as the line 1, and the card as due at 1 s.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_second_hold_waits_for_the_first_and_reads_what_it_kept<S: Stores>(stores: &S) {
    let (store, other) = (stores.store(), stores.store());
    taken(stores, at(0, 0)).await;
    let unit = held(stores, at(1, 0), 1).await;
    let holding = sure(
        store.mark_due(unit, &[card(1)], at(1, 0), seq(1)).await,
        "mark_due",
    );
    let waiting = stores.begin(at(2, 0)).await;

    let (second, ()) = stores
        .both(other.hold(waiting, lease(1)), async {
            stores.waiting().await;
            stores.finish(holding).await;
        })
        .await;
    let unit = sure(second, "hold");
    let (unit, place) = sure(store.place(unit).await, "place");
    let (_, due) = sure(store.due_at(unit, card(1)).await, "due_at");

    assert_eq!(place, Some(seq(1)));
    assert_eq!(due, Some(at(1, 0)));
}

/// A unit that waits for the fleet's lock past the time that the store gives a wait meets `Busy`.
///
/// Scenario: the lease 1 is taken at 0 s. A first unit holds it and never ends; a second unit holds it while the first holds it.
///
/// Expected behavior:
/// - the second unit's hold is `Busy`.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_wait_for_the_fleet_past_its_time_is_busy<S: Stores>(stores: &S) {
    let store = stores.store();
    taken(stores, at(0, 0)).await;
    let holding = held(stores, at(1, 0), 1).await;
    let unit = stores.begin(at(1, 0)).await;
    let busy = store.hold(unit, lease(1)).await.err();
    drop(holding);

    assert_eq!(busy, Some(Failure::Busy));
}
