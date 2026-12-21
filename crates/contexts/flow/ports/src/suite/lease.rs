// SPDX-License-Identifier: Apache-2.0
//! The clauses of the lease: one engine has it at a time, it is claimed only once the last has run out and renewed only before it does, its number is never given twice, and a unit of an engine whose lease another claimed keeps nothing.

use crate::Store;
use crate::suite::Stores;
use crate::suite::given::{
    at, card, case, claimed, engine, fenced, kept, lease, past, renewed, seq, sure,
};

/// A lease is claimed only once the last has run out, numbered past every number given before, until 45 seconds after the unit's time; it is renewed in the same way only by its engine, and only before it runs out.
///
/// Scenario: units, each at its own time, counted from 20 December 2026, 10:00:00 UTC: a claim at 0 s; a claim at 44.999999 s; the first lease renewed at 10 s; a claim at 54.999999 s; a lease numbered one past the first renewed at 20 s; a claim at 55 s; the first lease renewed at 56 s; the second renewed at 99.999999 s, and again at 144.999999 s; a claim at 144.999999 s.
///
/// Expected behavior:
/// - the first claim gives a lease until 45 s;
/// - the claim at 44.999999 s gives none, nor does the one at 54.999999 s, after the renewal;
/// - the first lease's renewal at 10 s makes it last until 55 s;
/// - the lease numbered one past the first, which no claim gave, is renewed by none;
/// - the claim at 55 s gives a lease of a greater number than the first, until 100 s, and the first lease is renewed no more;
/// - the second lease's renewal at 99.999999 s makes it last until 144.999999 s; at 144.999999 s it is renewed by none, and the claim then gives a lease of a greater number again, until 189.999999 s.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_lease_is_claimed_only_once_the_last_has_run_out_and_renewed_only_before<
    S: Stores,
>(
    stores: &S,
) {
    let first = sure(claimed(stores, at(0, 0)).await.ok_or("none"), "claim");
    let early = claimed(stores, at(44, 999_999)).await;
    let renewal = renewed(stores, at(10, 0), first.number).await;
    let after_the_renewal = claimed(stores, at(54, 999_999)).await;
    let of_none = renewed(stores, at(20, 0), past(first.number)).await;
    let second = sure(claimed(stores, at(55, 0)).await.ok_or("none"), "claim");
    let of_the_first = renewed(stores, at(56, 0), first.number).await;
    let in_time = renewed(stores, at(99, 999_999), second.number).await;
    let too_late = renewed(stores, at(144, 999_999), second.number).await;
    let third = sure(
        claimed(stores, at(144, 999_999)).await.ok_or("none"),
        "claim",
    );

    assert_eq!(first.until, at(45, 0));
    assert_eq!((early, after_the_renewal), (None, None));
    assert_eq!(renewal, Some(at(55, 0)));
    assert_eq!(of_none, None);
    assert!(second.number > first.number, "{second:?} after {first:?}");
    assert_eq!(second.until, at(100, 0));
    assert_eq!(of_the_first, None);
    assert_eq!(in_time, Some(at(144, 999_999)));
    assert_eq!(too_late, None);
    assert!(third.number > second.number, "{third:?} after {second:?}");
    assert_eq!(third.until, at(189, 999_999));
}

/// A lease's number is never given twice: a claim in a unit that is not kept gives its number to no one, and supersedes no one.
///
/// Scenario: a lease is claimed at 0 s, and runs out at 45 s. A unit at 50 s claims the lease, and is dropped. A unit at 51 s is fenced for the first lease. A lease is claimed at 52 s; then units at 53 s are fenced for the dropped claim's number, and for the last lease's.
///
/// Expected behavior:
/// - the dropped unit's claim gives a lease, of a number greater than the first's;
/// - the fence for the first lease at 51 s is given: it is still the last that a kept unit claimed;
/// - the claim at 52 s gives a lease of a number greater than the dropped claim's;
/// - the fence for the dropped claim's number is `Superseded`, and the fence for the last lease is given.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_leases_number_is_never_given_twice<S: Stores>(stores: &S) {
    let store = stores.store();
    let first = engine(stores, at(0, 0)).await;
    let unit = stores.begin(at(50, 0)).await;
    let (unit, dropped) = sure(store.claim(unit).await, "claim");
    drop(unit);
    let dropped = sure(dropped.ok_or("none"), "claim").number;
    let still = fenced(stores, at(51, 0), first).await;
    drop(still);
    let last = engine(stores, at(52, 0)).await;

    let unit = stores.begin(at(53, 0)).await;
    let reused = store.fence(unit, dropped).await.err();
    let unit = stores.begin(at(53, 0)).await;
    let given = store.fence(unit, last).await.err();

    assert!(dropped > first, "{dropped:?} after {first:?}");
    assert!(last > dropped, "{last:?} after {dropped:?}");
    assert_eq!(case(reused.as_ref()), Some("Superseded"));
    assert_eq!(given, None);
}

/// Of two units that claim a lease that ran out at once, the second waits for the first's lock, and then finds the lease claimed.
///
/// Scenario: two units, each at 0 s; the first claims the lease and keeps the fleet's lock; the second claims it while the first has the lock, and the first is kept once the second waits.
///
/// Expected behavior:
/// - the second unit's claim waits, which the store's tests see;
/// - the first gives a lease until 45 s, and the second none.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn of_two_claims_at_once_the_second_waits_and_finds_the_lease_claimed<S: Stores>(
    stores: &S,
) {
    let (store, other) = (stores.store(), stores.store());
    let unit = stores.begin(at(0, 0)).await;
    let (locking, first) = sure(store.claim(unit).await, "claim");
    let waiting = stores.begin(at(0, 0)).await;

    let (second, ()) = stores
        .both(other.claim(waiting), async {
            stores.waiting().await;
            stores.finish(locking).await;
        })
        .await;
    let (_, second) = sure(second, "claim");

    assert_eq!(first.map(|lease| lease.until), Some(at(45, 0)));
    assert_eq!(second, None);
}

/// A unit is fenced for the lease that a kept unit claimed last, whether or not it ran out since; a unit of an engine whose lease another claimed, or that has none, is `Superseded`, and keeps nothing.
///
/// Scenario: a unit at 0 s is fenced for the lease numbered 1, before any is claimed. A lease is claimed at 0 s; a unit at 1 s is fenced for it and makes the card 1 due at 1 s through the line 1; a unit at 50 s, after the lease ran out, is fenced for it and makes the card 2 due at 50 s through the line 2. A second lease is claimed at 50 s. Units at 51 s are then fenced for the first lease, and for a number one past the second; and a unit of the second lease reads the engine's place and the cards' due times.
///
/// Expected behavior:
/// - the fence before any lease is claimed is `Superseded`;
/// - the fences at 1 s and at 50 s are given, and their units kept;
/// - the fences at 51 s for the first lease and for the number past the second are `Superseded`;
/// - the engine's place is the line 2, the card 1 is due at 1 s and the card 2 at 50 s, as the units of the first lease kept them.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_unit_of_an_engine_whose_lease_another_claimed_keeps_nothing<S: Stores>(stores: &S) {
    let store = stores.store();
    let unit = stores.begin(at(0, 0)).await;
    let before_any = store.fence(unit, lease(1)).await.err();
    let first = engine(stores, at(0, 0)).await;
    let unit = fenced(stores, at(1, 0), first).await;
    let unit = sure(
        store.mark_due(unit, &[card(1)], at(1, 0), seq(1)).await,
        "mark_due",
    );
    stores.finish(unit).await;
    let unit = fenced(stores, at(50, 0), first).await;
    let unit = sure(
        store.mark_due(unit, &[card(2)], at(50, 0), seq(2)).await,
        "mark_due",
    );
    stores.finish(unit).await;
    let second = engine(stores, at(50, 0)).await;

    let unit = stores.begin(at(51, 0)).await;
    let superseded = store.fence(unit, first).await.err();
    let unit = stores.begin(at(51, 0)).await;
    let ahead = store.fence(unit, past(second)).await.err();
    let (place, due) = kept(stores, at(51, 0), second, &[card(1), card(2)]).await;

    assert_eq!(case(before_any.as_ref()), Some("Superseded"));
    assert_eq!(case(superseded.as_ref()), Some("Superseded"));
    assert_eq!(case(ahead.as_ref()), Some("Superseded"));
    assert_eq!(place, Some(seq(2)));
    assert_eq!(due, [Some(at(1, 0)), Some(at(50, 0))]);
}
