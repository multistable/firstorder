// SPDX-License-Identifier: Apache-2.0
//! The time that a claim, a renewal and a give-back read after the fleet's lock, and the lock of an organisation's place that a unit reads: what the suite cannot show, since its units' times are fixed when they begin, and the fleet's lock lets no second unit be fenced while one holds a place.

use firstorder_flow_infrastructure::PostgresCell;
use flow_domain::{LEASE_SECONDS, LeaseNumber};
use flow_ports::suite::{Stores, at, card};
use flow_ports::{Cell, Failure, Store};
use jiff::Timestamp;
use pg::Transaction;
use wire::Time;
use wire::board::Seq;

use crate::empty::{Empty, ours};

/// A claim and a renewal of the cell's side read their time after the fleet's lock, and so does a give-back: a call that waited for the lock has a lease that lasts from after its wait, or that ran out after it.
///
/// Scenario: the cell's side claims a lease at 0 s, which has run out long before the database's clock. A unit at 50 s is fenced for it, and keeps the fleet's lock; the cell's side on the database's clock claims the lease, and waits; while it waits, the database's clock is read, and the fenced unit is then kept. The same again with a renewal: a unit at 50 s is fenced for the lease that the waiting call claimed, and the cell's side on the database's clock renews that lease, and waits. The same a third time with a give-back of that lease; the cell's side then claims a lease at the time that the clock read during that wait, and again on the database's clock.
///
/// Expected behavior:
/// - the claim gives a lease that lasts until 45 s or more after the clock read during its wait;
/// - the renewal makes it last until 45 s or more after the clock read during its own wait;
/// - the lease given back still stood at the time read during that wait, so that the claim then gives none, and has run out since, so that the claim on the database's clock gives one.
#[tokio::test]
async fn a_claim_and_a_renewal_read_the_time_after_the_fleets_lock() {
    let empty = Empty::create().await.unwrap();
    let store = empty.store();
    let on_the_clock = PostgresCell::new(empty.served().clone());
    let first = claimed(&empty).await;

    let fencing = store
        .fence(empty.begin(at(50, 0)).await, first)
        .await
        .unwrap();
    let (claim, claim_read) = tokio::join!(on_the_clock.claim(), meanwhile(&empty, fencing));
    let lease = claim.unwrap().unwrap();

    let fencing = store
        .fence(empty.begin(at(50, 0)).await, lease.number)
        .await
        .unwrap();
    let (renewal, renewal_read) = tokio::join!(
        on_the_clock.renew(lease.number, 0),
        meanwhile(&empty, fencing)
    );
    let renewed = renewal.unwrap();

    let fencing = store
        .fence(empty.begin(at(50, 0)).await, lease.number)
        .await
        .unwrap();
    let (given_back, given_read) = tokio::join!(
        on_the_clock.give_back(lease.number),
        meanwhile(&empty, fencing)
    );
    given_back.unwrap();
    let waited = Time::from(Timestamp::from_microsecond(given_read).unwrap());
    let during = empty.cell(waited).claim().await.unwrap();
    let since = on_the_clock.claim().await.unwrap();
    empty.remove().await.unwrap();

    let lasts = i64::from(LEASE_SECONDS) * 1_000_000;
    assert!(
        micros(lease.until) >= claim_read + lasts,
        "{lease:?} after {claim_read}"
    );
    let renewed = renewed.unwrap();
    assert!(
        micros(renewed) >= renewal_read + lasts,
        "{renewed:?} after {renewal_read}"
    );
    assert_eq!(during, None, "the lease ran out by {given_read}");
    assert!(since.is_some(), "the lease still stands");
}

/// An organisation's place that the engine has moved stays locked from a unit's read until the unit ends: no other transaction moves it meanwhile. (One that stands at none holds no lock: the suite's `a_place_at_none_holds_no_lock_and_a_later_move_goes_only_past_another_writers`.)
///
/// Scenario: a lease is claimed at 0 s, and a unit of the suite's organisation at 1 s makes the card 1 due through the line 1, which makes its place. A unit at 2 s, fenced for the lease, reads the place, and holds it; a transaction of the test's own, bound to that organisation as the platform's database role, moves its place by hand, and waits; while it waits, the reading unit is kept.
///
/// Expected behavior:
/// - the place read is the line 1;
/// - the test's transaction waits for the reading unit, and then moves the place, so that the lock was the place's row's.
#[tokio::test]
async fn a_place_that_a_unit_reads_stays_locked_until_the_unit_ends() {
    let empty = Empty::create().await.unwrap();
    let store = empty.store();
    let number = claimed(&empty).await;
    let unit = store
        .fence(empty.begin(at(1, 0)).await, number)
        .await
        .unwrap();
    let unit = store
        .mark_due(unit, &[card(1)], at(1, 0), Seq::new(1).unwrap())
        .await
        .unwrap();
    empty.finish(unit).await;

    let unit = store
        .fence(empty.begin(at(2, 0)).await, number)
        .await
        .unwrap();
    let (reading, place) = store.place(unit).await.unwrap();
    let mut moving = ours(empty.served()).begin().await.unwrap();
    let (moved, ()) = tokio::join!(
        sqlx::query("UPDATE places SET followed = 2 WHERE org = 'acme'")
            .execute(moving.connection()),
        async {
            empty.waiting().await;
            empty.finish(reading).await;
        }
    );
    let moved = moved.unwrap().rows_affected();
    drop(moving);
    empty.remove().await.unwrap();

    assert_eq!(place, Seq::new(1));
    assert_eq!(moved, 1);
}

/// A move of a place that stands at none, while another transaction makes it and is not yet kept, waits for that one, and then moves the place only past where it left it.
///
/// Scenario: a lease is claimed at 0 s. A unit at 1 s, fenced for it, reads the suite's organisation's place; a transaction of the test's own, bound to that organisation as the platform's database role, then makes that place at the line 4, and is not yet kept; the unit makes the card 1 due at 1 s through the line 3, and waits; while it waits, the test's transaction is kept. A unit at 2 s, fenced for the lease, reads the place and when the card 1 is due.
///
/// Expected behavior:
/// - the place read first is none;
/// - the move waits, which the store's tests see, and is then `Misused`, the line 3 being behind the line 4;
/// - the place is the line 4, and the card 1 due at no time.
#[tokio::test]
async fn a_move_of_a_place_at_none_waits_for_another_that_makes_it() {
    let empty = Empty::create().await.unwrap();
    let store = empty.store();
    let number = claimed(&empty).await;
    let unit = store
        .fence(empty.begin(at(1, 0)).await, number)
        .await
        .unwrap();
    let (unit, read) = store.place(unit).await.unwrap();
    let mut making = ours(empty.served()).begin().await.unwrap();
    sqlx::query("INSERT INTO places (org, followed) VALUES ('acme', 4)")
        .execute(making.connection())
        .await
        .unwrap();
    let cards = [card(1)];
    let (behind, ()) = tokio::join!(
        store.mark_due(unit, &cards, at(1, 0), Seq::new(3).unwrap()),
        async {
            empty.waiting().await;
            empty.finish(making).await;
        }
    );
    let behind = behind.err();
    let unit = store
        .fence(empty.begin(at(2, 0)).await, number)
        .await
        .unwrap();
    let (unit, place) = store.place(unit).await.unwrap();
    let (_, due) = store.due_at(unit, card(1)).await.unwrap();
    empty.remove().await.unwrap();

    assert_eq!(read, None);
    assert_eq!(
        behind,
        Some(Failure::Misused(
            "`mark_due` would leave the engine's place where it is, or move it back."
        ))
    );
    assert_eq!((place, due), (Seq::new(4), None));
}

/// Claims the lease by the cell's side at 0 s, and returns the lease's number.
async fn claimed(empty: &Empty) -> LeaseNumber {
    empty.cell(at(0, 0)).claim().await.unwrap().unwrap().number
}

/// Waits until a unit waits for a lock, reads the database's clock, keeps `fencing`, and returns what the clock read, in microseconds since the Unix epoch.
async fn meanwhile(empty: &Empty, fencing: Transaction) -> i64 {
    empty.waiting().await;
    let mut clock = empty.database().begin().await.unwrap();
    let read = clock.time().await.unwrap();
    drop(clock);
    empty.finish(fencing).await;
    read
}

/// Returns `time` in microseconds since the Unix epoch.
fn micros(time: Time) -> i64 {
    Timestamp::from(time).as_microsecond()
}
