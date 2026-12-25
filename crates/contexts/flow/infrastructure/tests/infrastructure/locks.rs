// SPDX-License-Identifier: Apache-2.0
//! The fleet's place in the order of a unit's locks, beside the board's steps, the time that a claim and a renewal read after its lock, and the lock of an organisation's place that a unit reads: what the suite cannot show, since its units take no step of the board's, their times are fixed when they begin, and the fleet's lock lets no second unit be fenced while one holds a place.

use firstorder_flow_infrastructure::PostgresStore;
use flow_domain::{LEASE_SECONDS, LeaseNumber};
use flow_ports::suite::{Stores, at, card};
use flow_ports::{Failure, Store};
use jiff::Timestamp;
use pg::Transaction;
use wire::Time;
use wire::board::Seq;

use crate::empty::{Empty, ours};

/// The rank of a card's lock in the board's store.
const CARD: u16 = 200;
/// The rank of the board's time in its store.
const TIME: u16 = 900;
/// The rank of the log's head in the board's store.
const HEAD: u16 = 1000;

/// The fleet's lock comes after a card's lock and before the board's time and its head: a claim, a renewal and a fence are given after a card's step, and each is `Misused` after the time's or the head's.
///
/// Scenario: a lease is claimed at 0 s. A unit at 1 s takes a card's step, then claims the lease, renews it and is fenced for it. Fresh units at 1 s each take the board's step of the time, or of the head, and then claim the lease, renew it, or are fenced for it.
///
/// Expected behavior:
/// - after the card's step, the claim gives none, the lease standing, and the renewal and the fence are given;
/// - after the time's step and after the head's, the claim, the renewal and the fence are each `Misused`.
#[tokio::test]
async fn the_fleets_lock_comes_after_a_cards_and_before_the_boards_time_and_head() {
    let empty = Empty::create().await.unwrap();
    let store = empty.store();
    let number = claimed(&store, empty.begin(at(0, 0)).await).await;
    let unit = after(&empty, CARD).await;
    let (unit, none) = store.claim(unit).await.unwrap();
    let (unit, until) = store.renew(unit, number).await.unwrap();
    let fenced = store.fence(unit, number).await.map(drop);

    let mut met = Vec::new();
    for rank in [TIME, HEAD] {
        let unit = after(&empty, rank).await;
        met.push(store.claim(unit).await.err());
        let unit = after(&empty, rank).await;
        met.push(store.renew(unit, number).await.err());
        let unit = after(&empty, rank).await;
        met.push(store.fence(unit, number).await.err());
    }
    empty.remove().await.unwrap();

    assert_eq!((none, until, fenced), (None, Some(at(46, 0)), Ok(())));
    for each in met {
        assert!(matches!(each, Some(Failure::Misused(_))), "{each:?}");
    }
}

/// A claim and a renewal read the unit's time after the fleet's lock: a unit that waited for the lock has a lease that lasts from after its wait.
///
/// Scenario: a lease is claimed at 0 s, and has run out long before the database's clock. A unit at 50 s is fenced for it, and keeps the fleet's lock; a unit on the database's clock claims the lease, and waits; while it waits, the database's clock is read, and the fenced unit is then kept. The same again with a renewal: a unit at 50 s is fenced for the lease that the waiting unit claimed, and a unit on the database's clock renews that lease, and waits.
///
/// Expected behavior:
/// - the claim gives a lease that lasts until 45 s or more after the clock read during its wait;
/// - the renewal makes it last until 45 s or more after the clock read during its own wait.
#[tokio::test]
async fn a_claim_and_a_renewal_read_the_time_after_the_fleets_lock() {
    let empty = Empty::create().await.unwrap();
    let (store, other) = (empty.store(), empty.store());
    let first = claimed(&store, empty.begin(at(0, 0)).await).await;

    let fencing = store
        .fence(empty.begin(at(50, 0)).await, first)
        .await
        .unwrap();
    let waiting = ours(empty.served()).begin().await.unwrap();
    let (claim, claim_read) = tokio::join!(other.claim(waiting), meanwhile(&empty, fencing));
    let (unit, lease) = claim.unwrap();
    empty.finish(unit).await;
    let lease = lease.unwrap();

    let fencing = store
        .fence(empty.begin(at(50, 0)).await, lease.number)
        .await
        .unwrap();
    let waiting = ours(empty.served()).begin().await.unwrap();
    let (renewal, renewal_read) = tokio::join!(
        other.renew(waiting, lease.number),
        meanwhile(&empty, fencing)
    );
    let (unit, renewed) = renewal.unwrap();
    empty.finish(unit).await;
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
    let number = claimed(&store, empty.begin(at(0, 0)).await).await;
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
    let number = claimed(&store, empty.begin(at(0, 0)).await).await;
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

/// Claims the lease in `unit`, keeps it, and returns the lease's number.
async fn claimed(store: &PostgresStore, unit: Transaction) -> LeaseNumber {
    let (unit, lease) = store.claim(unit).await.unwrap();
    unit.finish().await.unwrap();
    lease.unwrap().number
}

/// Begins a unit at 1 s, and takes the board's step of `rank` in it.
async fn after(empty: &Empty, rank: u16) -> Transaction {
    let mut unit = empty.begin(at(1, 0)).await;
    unit.take(rank, b"a").unwrap();
    unit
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
