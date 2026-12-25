// SPDX-License-Identifier: Apache-2.0
//! The clauses of two units on the fleet: the second waits for the first's lock, and a wait is given up in time; and of a place that stands at none, which holds no lock.

use crate::suite::Stores;
use crate::suite::given::{
    ORGANISATION, OTHER, at, card, case, engine, fenced, fenced_in, kept_in, organisation, seq,
    sure,
};
use crate::{Failure, Store};

/// A place that stands at none holds no lock: another writer may make it while a unit holds it read, and the unit's move then goes only past where that writer left it, or is misused and keeps nothing.
///
/// Scenario: a lease is claimed at 0 s. A unit of `acme` at 1 s, fenced for it, reads its place; meanwhile `acme`'s place is kept at the line 4 by another writer, and the unit then makes the card 1 due at 1 s through the line 2. A unit of `beta` at 2 s does the same, its place kept at the line 1 meanwhile, and makes the card 1 due at 2 s through the line 3. Last, each reads its place and when its card 1 is due.
///
/// Expected behavior:
/// - each unit reads its place as none, and the other writer's place is kept while the unit holds it read, without waiting for it;
/// - `acme`'s move through the line 2, behind the line 4, is `Misused`, and keeps nothing: its place is the line 4, and its card 1 due at no time;
/// - `beta`'s move through the line 3, past the line 1, is kept: its place is the line 3, and its card 1 due at 2 s.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_place_at_none_holds_no_lock_and_a_later_move_goes_only_past_another_writers<
    S: Stores,
>(
    stores: &S,
) {
    let (acme, beta) = (organisation(ORGANISATION), organisation(OTHER));
    let (ours, theirs) = (stores.store_of(&acme), stores.store_of(&beta));
    let number = engine(stores, at(0, 0)).await;
    let unit = fenced_in(stores, &acme, at(1, 0), number).await;
    let (unit, acme_read) = sure(ours.place(unit).await, "place");
    stores.keep_place(&acme, seq(4)).await;
    let behind = ours
        .mark_due(unit, &[card(1)], at(1, 0), seq(2))
        .await
        .err();
    let unit = fenced_in(stores, &beta, at(2, 0), number).await;
    let (unit, beta_read) = sure(theirs.place(unit).await, "place");
    stores.keep_place(&beta, seq(1)).await;
    let unit = sure(
        theirs.mark_due(unit, &[card(1)], at(2, 0), seq(3)).await,
        "mark_due",
    );
    stores.finish(unit).await;

    let in_acme = kept_in(stores, &acme, at(3, 0), number, &[card(1)]).await;
    let in_beta = kept_in(stores, &beta, at(3, 0), number, &[card(1)]).await;

    assert_eq!((acme_read, beta_read), (None, None));
    assert_eq!(case(behind.as_ref()), Some("Misused"));
    assert_eq!(in_acme, (Some(seq(4)), vec![None]));
    assert_eq!(in_beta, (Some(seq(3)), vec![Some(at(2, 0))]));
}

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
