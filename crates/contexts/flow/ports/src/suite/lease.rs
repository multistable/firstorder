// SPDX-License-Identifier: Apache-2.0
//! The clauses of the lease, which the cell's side claims and renews: one engine has it at a time, it is claimed only once the last has run out and renewed only before it does, its number is never given twice, a unit of an engine whose lease another claimed keeps nothing, and an organisation's store claims and renews it as the cell's side does.

use flow_domain::{Lease, LeaseNumber};
use wire::Time;

use crate::suite::Stores;
use crate::suite::given::{
    at, card, case, claimed, engine, fenced, kept, lease, past, renewed, seq, sure,
};
use crate::{Cell, Store};

/// A lease is claimed only once the last has run out, numbered past every number given before, until 45 seconds after the unit's time; it is renewed in the same way only by its engine, and only before it runs out.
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

/// A lease's number is never given twice: a claim in a unit that is not kept gives its number to no one, and supersedes no one.
///
/// Scenario: the cell's side claims a lease at 0 s, which runs out at 45 s. A unit of the suite's organisation at 50 s claims the lease, and is dropped. A unit at 51 s is fenced for the first lease. The cell's side claims a lease at 52 s; then units at 53 s are fenced for the dropped claim's number, and for the last lease's.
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
/// Scenario: a unit of the suite's organisation at 0 s claims the lease and keeps the fleet's lock; the cell's side claims it at 0 s while the unit has the lock, and the unit is kept once the cell's claim waits.
///
/// Expected behavior:
/// - the cell's claim waits, which the store's tests see;
/// - the unit's claim gives a lease until 45 s, and the cell's none.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn of_two_claims_at_once_the_second_waits_and_finds_the_lease_claimed<S: Stores>(
    stores: &S,
) {
    let store = stores.store();
    let unit = stores.begin(at(0, 0)).await;
    let (locking, first) = sure(store.claim(unit).await, "claim");
    let cell = stores.cell(at(0, 0));

    let (second, ()) = stores
        .both(cell.claim(), async {
            stores.waiting().await;
            stores.finish(locking).await;
        })
        .await;
    let second = sure(second, "claim");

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

/// An organisation's store claims and renews the one lease that the cell's side claims and renews, alike: each renews and finds standing what the other claimed and renewed.
///
/// Scenario: the cell's side claims a lease at 0 s. A unit of the suite's organisation renews it at 10 s, and the cell's side at 20 s; each claims at 30 s. A unit claims at 70 s, once the lease ran out; the cell's side renews that lease and the first at 80 s, and claims at 90 s and at 130 s, once the unit's lease ran out. Last, units at 140 s renew the unit's lease and the cell's last. Each unit is kept.
///
/// Expected behavior:
/// - the unit's renewal makes the cell's lease last until 55 s, and the cell's own until 65 s;
/// - neither claims a lease at 30 s;
/// - the unit claims a lease of a greater number at 70 s, until 115 s, which the cell's side renews at 80 s until 125 s, where it renews the first no more, and claims none at 90 s;
/// - the cell's side claims a lease of a greater number again at 130 s, until 175 s, which the unit renews at 140 s until 185 s, where it renews its own no more.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn an_organisations_store_claims_and_renews_the_cells_lease_alike<S: Stores>(stores: &S) {
    let first = sure(claimed(stores, at(0, 0)).await.ok_or("none"), "claim");
    let by_the_unit = unit_renewed(stores, 10, first.number).await;
    let by_the_cell = renewed(stores, at(20, 0), first.number).await;
    let unit_early = unit_claimed(stores, 30).await;
    let cell_early = claimed(stores, at(30, 0)).await;
    let second = sure(unit_claimed(stores, 70).await.ok_or("none"), "claim");
    let second_renewed = renewed(stores, at(80, 0), second.number).await;
    let first_again = renewed(stores, at(80, 0), first.number).await;
    let standing = claimed(stores, at(90, 0)).await;
    let third = sure(claimed(stores, at(130, 0)).await.ok_or("none"), "claim");
    let second_late = unit_renewed(stores, 140, second.number).await;
    let third_renewed = unit_renewed(stores, 140, third.number).await;

    assert_eq!(
        (by_the_unit, by_the_cell),
        (Some(at(55, 0)), Some(at(65, 0)))
    );
    assert_eq!((unit_early, cell_early), (None, None));
    assert!(second.number > first.number, "{second:?} after {first:?}");
    assert_eq!(second.until, at(115, 0));
    assert_eq!((second_renewed, first_again), (Some(at(125, 0)), None));
    assert_eq!(standing, None);
    assert!(third.number > second.number, "{third:?} after {second:?}");
    assert_eq!(third.until, at(175, 0));
    assert_eq!((second_late, third_renewed), (None, Some(at(185, 0))));
}

/// Claims the lease in a unit of the suite's organisation at `seconds`, keeps the unit, and returns what the organisation's store's `claim` answered.
async fn unit_claimed<S: Stores>(stores: &S, seconds: i64) -> Option<Lease> {
    let unit = stores.begin(at(seconds, 0)).await;
    let (unit, lease) = sure(stores.store().claim(unit).await, "claim");
    stores.finish(unit).await;
    lease
}

/// Renews the lease numbered `number` in a unit of the suite's organisation at `seconds`, keeps the unit, and returns what the organisation's store's `renew` answered.
async fn unit_renewed<S: Stores>(stores: &S, seconds: i64, number: LeaseNumber) -> Option<Time> {
    let unit = stores.begin(at(seconds, 0)).await;
    let (unit, until) = sure(stores.store().renew(unit, number).await, "renew");
    stores.finish(unit).await;
    until
}
