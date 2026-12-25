// SPDX-License-Identifier: Apache-2.0
//! The lease's numbers across the database's sessions: a lease claimed later has a greater number, whichever session claims it, which only a sequence that gives one number at a time gives.

use firstorder_flow_infrastructure::PostgresStore;
use flow_domain::LeaseNumber;
use flow_ports::Store;
use flow_ports::suite::{Stores, at};
use jiff::Timestamp;
use pg::{Database, Transaction};
use wire::Time;

use crate::empty::{Empty, ours};

/// A lease claimed later has a greater number than every lease claimed before it, through whichever of the database's sessions it is claimed.
///
/// Scenario: a handle on the database of one connection of its own is opened. A unit of it at 0 s claims the lease, and is kept. A unit at 50 s of the database's other handle claims the lease, and is kept. A unit at 100 s of the handle of one connection then claims the lease, and is kept.
///
/// Expected behavior:
/// - the second claim runs on another session than the first, and the third on the first's;
/// - each claim gives a lease, and each number is greater than the one before.
#[tokio::test]
async fn a_lease_claimed_later_on_another_session_has_a_greater_number() {
    let empty = Empty::create().await.unwrap();
    let store = empty.store();
    let alone = empty.alone().await.unwrap();

    let mut unit = on(&alone, at(0, 0)).await;
    let first_session = session(&mut unit).await;
    let first = claimed(&store, unit).await;
    let mut unit = empty.begin(at(50, 0)).await;
    let second_session = session(&mut unit).await;
    let second = claimed(&store, unit).await;
    let mut unit = on(&alone, at(100, 0)).await;
    let third_session = session(&mut unit).await;
    let third = claimed(&store, unit).await;
    drop(alone);
    empty.remove().await.unwrap();

    assert_ne!(first_session, second_session);
    assert_eq!(third_session, first_session);
    assert!(second > first, "{second:?} after {first:?}");
    assert!(third > second, "{third:?} after {second:?}");
}

/// Claims the lease in `unit`, keeps it, and returns the lease's number.
async fn claimed(store: &PostgresStore, unit: Transaction) -> LeaseNumber {
    let (unit, lease) = store.claim(unit).await.unwrap();
    unit.finish().await.unwrap();
    lease.unwrap().number
}

/// Begins a unit of `database`, of the suite's organisation, whose time is `at`.
async fn on(database: &Database, at: Time) -> Transaction {
    let micros = Timestamp::from(at).as_microsecond();
    ours(database).fixed(micros).begin().await.unwrap()
}

/// Returns the database session that `unit` runs on.
async fn session(unit: &mut Transaction) -> i32 {
    sqlx::query_scalar("SELECT pg_backend_pid()")
        .fetch_one(unit.connection())
        .await
        .unwrap()
}
