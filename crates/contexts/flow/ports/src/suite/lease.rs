// SPDX-License-Identifier: Apache-2.0
//! The clauses of the lease, which the cell's side claims, renews and gives back: one engine has it at a time, it is claimed only once the last has run out, or was given back, and renewed only before it does, its number is never given twice, and a unit of an engine whose lease another claimed keeps nothing.

use crate::suite::Stores;
use crate::suite::given::{
    at, card, case, claimed, engine, fenced, given_back, kept, lease, past, renewed, seq, sure,
};
use crate::{Cell, Store};

/// A lease is claimed only once the last has run out, numbered past every number given before, until 45 seconds after the claim's time; it is renewed in the same way only by its engine, and only before it runs out.
///
/// Scenario: calls of the cell's side, each at its own time, counted from 20 December 2026, 10:00:00 UTC: a claim at 0 s; a claim at 44.999999 s; the first lease renewed at 10 s; a claim at 54.999999 s; a lease numbered one past the first renewed at 20 s; a claim at 55 s; the first lease renewed at 56 s; the second renewed at 99.999999 s, and again at 144.999999 s; a claim at 144.999999 s.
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

/// A lease given back runs out at the time of the unit that gives it back, so that another engine claims one at once, under a greater number.
///
/// Scenario: the cell's side claims a lease at 0 s, and gives it back at 10 s. It then claims a lease at 9.999999 s; a unit at 10 s is fenced for the lease given back, which is renewed at 10 s; and the cell's side claims a lease at 10 s.
///
/// Expected behavior:
/// - the claim at 9.999999 s gives none, since the lease stood until 10 s;
/// - the fence is given, since the lease given back keeps its number and is still the last that was claimed;
/// - the lease given back is renewed by none;
/// - the claim at 10 s gives a lease of a greater number than the first, until 55 s.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_lease_given_back_is_claimed_at_once_under_a_greater_number<S: Stores>(stores: &S) {
    let first = engine(stores, at(0, 0)).await;
    given_back(stores, at(10, 0), first).await;

    let before = claimed(stores, at(9, 999_999)).await;
    let unit = stores.begin(at(10, 0)).await;
    let fence = stores.store().fence(unit, first).await.err();
    let renewal = renewed(stores, at(10, 0), first).await;
    let second = sure(claimed(stores, at(10, 0)).await.ok_or("none"), "claim");

    assert_eq!(before, None);
    assert_eq!(fence, None);
    assert_eq!(renewal, None);
    assert!(second.number > first, "{second:?} after {first:?}");
    assert_eq!(second.until, at(55, 0));
}

/// Giving back a lease changes nothing where another engine claimed one since, or where it ran out: the other's stands as it did, and one that ran out did so when it did.
///
/// Scenario: the cell's side claims a lease at 0 s, which runs out at 45 s, and a second at 45 s, until 90 s. The first is given back at 50 s, and the cell's side claims a lease at 50 s. The second is given back at 100 s, once it has run out, and the cell's side claims a lease at 95 s.
///
/// Expected behavior:
/// - the claim at 50 s gives none: the second lease still stands;
/// - the claim at 95 s gives a lease of a greater number than the second: the second ran out at 90 s, and not at 100 s.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn giving_back_a_lease_that_another_claimed_since_or_that_ran_out_changes_nothing<
    S: Stores,
>(
    stores: &S,
) {
    let first = engine(stores, at(0, 0)).await;
    let second = engine(stores, at(45, 0)).await;

    given_back(stores, at(50, 0), first).await;
    let beside = claimed(stores, at(50, 0)).await;
    given_back(stores, at(100, 0), second).await;
    let third = claimed(stores, at(95, 0)).await;

    assert_eq!(beside, None);
    let third = third.map(|lease| lease.number);
    assert!(third > Some(second), "{third:?} after {second:?}");
}

/// A lease's number is never given twice: a claim that is not kept gives its number to no one, and supersedes no one.
///
/// Scenario: the cell's side claims a lease at 0 s, which runs out at 45 s. A transaction of the test's own claims the lease at 50 s, and is dropped. A unit at 51 s is fenced for the first lease. The cell's side claims a lease at 52 s; then units at 53 s are fenced for the dropped claim's number, and for the last lease's.
///
/// Expected behavior:
/// - the dropped claim draws a number greater than the first's;
/// - the fence for the first lease at 51 s is given: it is still the last that was claimed and kept;
/// - the claim at 52 s gives a lease of a number greater than the dropped claim's;
/// - the fence for the dropped claim's number is `Superseded`, and the fence for the last lease is given.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_leases_number_is_never_given_twice<S: Stores>(stores: &S) {
    let store = stores.store();
    let first = engine(stores, at(0, 0)).await;
    let (claiming, dropped) = stores.claiming(at(50, 0)).await;
    drop(claiming);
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

/// Of two claims at once of a lease that ran out, the second waits for the first's lock, and then finds the lease claimed.
///
/// Scenario: a transaction of the test's own claims the lease at 0 s and keeps the fleet's lock; the cell's side claims it at 0 s while the transaction has the lock, and the transaction is kept once the cell's claim waits. The cell's side then renews the lease that the transaction claimed, at 1 s.
///
/// Expected behavior:
/// - the cell's claim waits, which the store's tests see;
/// - the cell's claim gives none; the transaction's lease stands, and is renewed until 46 s.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn of_two_claims_at_once_the_second_waits_and_finds_the_lease_claimed<S: Stores>(
    stores: &S,
) {
    let (locking, first) = stores.claiming(at(0, 0)).await;
    let cell = stores.cell(at(0, 0));

    let (second, ()) = stores
        .both(cell.claim(), async {
            stores.waiting().await;
            stores.finish(locking).await;
        })
        .await;
    let second = sure(second, "claim");
    let standing = renewed(stores, at(1, 0), first).await;

    assert_eq!(second, None);
    assert_eq!(standing, Some(at(46, 0)));
}

/// A unit is fenced for the lease that was claimed last and kept, whether or not it ran out since; a unit of an engine whose lease another claimed, or that has none, is `Superseded`, and keeps nothing.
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
