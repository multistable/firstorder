// SPDX-License-Identifier: Apache-2.0
//! The lease's numbers across the database's sessions: a lease claimed later has a greater number, whichever session claims it, which only a sequence that gives one number at a time gives.

use firstorder_flow_infrastructure::PostgresStore;
use flow_domain::LeaseNumber;
use flow_ports::Store;
use flow_ports::suite::{Stores, at};
use pg::Transaction;
use wire::Time;

use crate::fresh::Fresh;

/// How many units [`on`] begins at most to find a session; the store's connections are fewer.
const TRIES: usize = 16;

/// A lease claimed later has a greater number than every lease claimed before it, through whichever of the database's sessions it is claimed.
///
/// Scenario: a unit at 0 s claims the lease on one session of the database, and is kept. While a unit holds that session, a unit at 50 s claims the lease on a second session, and is kept. A unit at 100 s then claims the lease on the first session again, and is kept.
///
/// Expected behavior:
/// - the second claim runs on another session than the first, and the third on the first's;
/// - each claim gives a lease, and each number is greater than the one before.
#[tokio::test]
async fn a_lease_claimed_later_on_another_session_has_a_greater_number() {
    let fresh = Fresh::create().await;
    let store = fresh.store();

    let mut unit = fresh.begin(at(0, 0)).await;
    let first_session = session(&mut unit).await;
    let first = claimed(&store, unit).await;
    let holding = on(&fresh, first_session, at(0, 0)).await;
    let mut unit = fresh.begin(at(50, 0)).await;
    let second_session = session(&mut unit).await;
    let second = claimed(&store, unit).await;
    drop(holding);
    let third = claimed(&store, on(&fresh, first_session, at(100, 0)).await).await;
    fresh.remove().await;

    assert_ne!(first_session, second_session);
    assert!(second > first, "{second:?} after {first:?}");
    assert!(third > second, "{third:?} after {second:?}");
}

/// Claims the lease in `unit`, keeps it, and returns the lease's number.
async fn claimed(store: &PostgresStore, unit: Transaction) -> LeaseNumber {
    let (unit, lease) = store.claim(unit).await.unwrap();
    unit.finish().await.unwrap();
    lease.unwrap().number
}

/// Returns a unit whose time is `at` on the session `wanted`, holding each unit on another session that it begins meanwhile, until it finds it.
async fn on(fresh: &Fresh, wanted: i32, at: Time) -> Transaction {
    let mut others = Vec::new();
    for _ in 0..TRIES {
        let mut unit = fresh.begin(at).await;
        if session(&mut unit).await == wanted {
            return unit;
        }
        others.push(unit);
    }
    panic!("No unit came on the session {wanted} within {TRIES} units.");
}

/// Returns the database session that `unit` runs on.
async fn session(unit: &mut Transaction) -> i32 {
    sqlx::query_scalar("SELECT pg_backend_pid()")
        .fetch_one(unit.connection())
        .await
        .unwrap()
}
