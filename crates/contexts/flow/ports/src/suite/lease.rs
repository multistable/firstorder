// SPDX-License-Identifier: Apache-2.0
//! The clauses of the lease: one engine holds it at a time, it is taken only once the last has run out and renewed only before it does, and a unit of an engine whose lease another took keeps nothing.

use crate::Store;
use crate::suite::Stores;
use crate::suite::given::{at, card, case, held, kept, lease, leased, renewed, seq, sure, taken};

/// A lease is taken only once the last has run out, numbered one past it, until 45 seconds after the unit's time; it is renewed in the same way only by the engine that holds it, and only before it runs out.
///
/// Scenario: units, each at its own time, counted from 20 December 2026, 10:00:00 UTC: a take at 0 s; a take at 44.999999 s; the first lease renewed at 10 s; a take at 54.999999 s; a lease numbered 2 renewed at 20 s; a take at 55 s; the first lease renewed at 56 s; the second renewed at 99.999999 s, and again at 144.999999 s; a take at 144.999999 s.
///
/// Expected behavior:
/// - the first take gives the lease 1, until 45 s;
/// - the take at 44.999999 s gives none, nor does the one at 54.999999 s, after the renewal;
/// - the first lease's renewal at 10 s holds it until 55 s;
/// - the lease 2, which no one took yet, is renewed by none;
/// - the take at 55 s gives the lease 2, until 100 s, and the first lease is renewed no more;
/// - the second lease's renewal at 99.999999 s holds it until 144.999999 s; at 144.999999 s it is renewed by none, and the take then gives the lease 3, until 189.999999 s.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_lease_is_taken_only_once_the_last_has_run_out_and_renewed_only_before<S: Stores>(
    stores: &S,
) {
    let first = taken(stores, at(0, 0)).await;
    let early = taken(stores, at(44, 999_999)).await;
    let renewal = renewed(stores, at(10, 0), 1).await;
    let after_the_renewal = taken(stores, at(54, 999_999)).await;
    let of_none = renewed(stores, at(20, 0), 2).await;
    let second = taken(stores, at(55, 0)).await;
    let of_the_first = renewed(stores, at(56, 0), 1).await;
    let in_time = renewed(stores, at(99, 999_999), 2).await;
    let too_late = renewed(stores, at(144, 999_999), 2).await;
    let third = taken(stores, at(144, 999_999)).await;

    assert_eq!(first, Some(leased(1, at(45, 0))));
    assert_eq!((early, after_the_renewal), (None, None));
    assert_eq!(renewal, Some(at(55, 0)));
    assert_eq!(of_none, None);
    assert_eq!(second, Some(leased(2, at(100, 0))));
    assert_eq!(of_the_first, None);
    assert_eq!(in_time, Some(at(144, 999_999)));
    assert_eq!(too_late, None);
    assert_eq!(third, Some(leased(3, at(189, 999_999))));
}

/// Of two units that take a lease that ran out at once, the second waits for the first's lock, and then finds the lease taken.
///
/// Scenario: two units, each at 0 s; the first takes the lease and holds the fleet's lock; the second takes it while the first holds it, and the first is kept once the second waits.
///
/// Expected behavior:
/// - the second unit's take waits, which the store's tests see;
/// - the first gives the lease 1, until 45 s, and the second none.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn of_two_takes_at_once_the_second_waits_and_finds_the_lease_taken<S: Stores>(
    stores: &S,
) {
    let (store, other) = (stores.store(), stores.store());
    let unit = stores.begin(at(0, 0)).await;
    let (holding, first) = sure(store.take(unit).await, "take");
    let waiting = stores.begin(at(0, 0)).await;

    let (second, ()) = stores
        .both(other.take(waiting), async {
            stores.waiting().await;
            stores.finish(holding).await;
        })
        .await;
    let (_, second) = sure(second, "take");

    assert_eq!(first, Some(leased(1, at(45, 0))));
    assert_eq!(second, None);
}

/// A unit holds the lease where it is the last taken, whether or not it ran out since; a unit of an engine whose lease another took, or that holds none, is `Superseded`, and keeps nothing.
///
/// Scenario: a unit at 0 s holds a lease numbered 1, before any is taken. The lease 1 is taken at 0 s; a unit at 1 s holds it and makes the card 1 due at 1 s through the line 1; a unit at 50 s, after the lease ran out, holds it and makes the card 2 due at 50 s through the line 2. The lease 2 is taken at 50 s. Units at 51 s then hold the lease 1, and the lease 3; and a unit of the lease 2 reads the engine's place and the cards' due times.
///
/// Expected behavior:
/// - the hold before any lease is taken is `Superseded`;
/// - the holds at 1 s and at 50 s are given, and their units kept;
/// - the holds of the leases 1 and 3 at 51 s are `Superseded`;
/// - the engine's place is the line 2, the card 1 is due at 1 s and the card 2 at 50 s, as the units of the lease 1 kept them.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_unit_of_an_engine_whose_lease_another_took_keeps_nothing<S: Stores>(stores: &S) {
    let store = stores.store();
    let unit = stores.begin(at(0, 0)).await;
    let before_any = store.hold(unit, lease(1)).await.err();
    taken(stores, at(0, 0)).await;
    let unit = held(stores, at(1, 0), 1).await;
    let unit = sure(
        store.mark_due(unit, &[card(1)], at(1, 0), seq(1)).await,
        "mark_due",
    );
    stores.finish(unit).await;
    let unit = held(stores, at(50, 0), 1).await;
    let unit = sure(
        store.mark_due(unit, &[card(2)], at(50, 0), seq(2)).await,
        "mark_due",
    );
    stores.finish(unit).await;
    taken(stores, at(50, 0)).await;

    let unit = stores.begin(at(51, 0)).await;
    let superseded = store.hold(unit, lease(1)).await.err();
    let unit = stores.begin(at(51, 0)).await;
    let ahead = store.hold(unit, lease(3)).await.err();
    let (place, due) = kept(stores, at(51, 0), 2, &[card(1), card(2)]).await;

    assert_eq!(case(before_any.as_ref()), Some("Superseded"));
    assert_eq!(case(superseded.as_ref()), Some("Superseded"));
    assert_eq!(case(ahead.as_ref()), Some("Superseded"));
    assert_eq!(place, Some(seq(2)));
    assert_eq!(due, [Some(at(1, 0)), Some(at(50, 0))]);
}
