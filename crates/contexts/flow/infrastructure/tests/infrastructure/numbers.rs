// SPDX-License-Identifier: Apache-2.0
//! The lease's numbers across the database's sessions: a lease claimed later has a greater number, whichever session claims it, which only a sequence that gives one number at a time gives.

use firstorder_flow_infrastructure::PostgresCell;
use flow_domain::LeaseNumber;
use flow_ports::Cell;
use flow_ports::suite::at;
use jiff::Timestamp;
use pg::Database;
use wire::Time;

use crate::empty::Empty;

/// A lease claimed later has a greater number than every lease claimed before it, through whichever of the database's sessions it is claimed.
///
/// Scenario: a handle on the database of one connection of its own is opened, so that every call of it runs on one session. The cell's side on it claims the lease at 0 s; on the database's other handle, at 50 s; and on the handle of one connection again, at 100 s. The session of each handle is read, the first's before its first claim and after its second.
///
/// Expected behavior:
/// - the other handle runs on another session than the first, whose session is the same throughout;
/// - each claim gives a lease, and each number is greater than the one before.
#[tokio::test]
async fn a_lease_claimed_later_on_another_session_has_a_greater_number() {
    let empty = Empty::create().await.unwrap();
    let alone = empty.alone().await.unwrap();

    let first_session = session(&alone).await;
    let first = claimed(&alone, at(0, 0)).await;
    let second_session = session(empty.served()).await;
    let second = claimed(empty.served(), at(50, 0)).await;
    let third = claimed(&alone, at(100, 0)).await;
    let third_session = session(&alone).await;
    drop(alone);
    empty.remove().await.unwrap();

    assert_ne!(first_session, second_session);
    assert_eq!(third_session, first_session);
    assert!(second > first, "{second:?} after {first:?}");
    assert!(third > second, "{third:?} after {second:?}");
}

/// Claims the lease at `at` by the cell's side on `database`, and returns the lease's number.
async fn claimed(database: &Database, at: Time) -> LeaseNumber {
    let micros = Timestamp::from(at).as_microsecond();
    let cell = PostgresCell::new(database.fixed(micros));
    cell.claim().await.unwrap().unwrap().number
}

/// Returns the database session that a unit of `database` runs on.
async fn session(database: &Database) -> i32 {
    let mut reading = database.begin().await.unwrap();
    sqlx::query_scalar("SELECT pg_backend_pid()")
        .fetch_one(reading.connection())
        .await
        .unwrap()
}
