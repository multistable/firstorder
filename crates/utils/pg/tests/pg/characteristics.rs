// SPDX-License-Identifier: Apache-2.0
//! A transaction's characteristics, which its own methods set: how much it sees of what others keep, and whether it writes.

use std::time::Duration;

use firstorder_pg::{Failure, Isolation, TestDatabase};

use crate::{fresh, marks};

/// Returns the rows of the table `marks`, in order, as `transaction` reads them.
async fn read(transaction: &mut firstorder_pg::Transaction) -> Vec<i32> {
    sqlx::query_scalar("SELECT n FROM marks ORDER BY n")
        .fetch_all(transaction.connection())
        .await
        .unwrap()
}

/// A bound transaction isolated at repeatable read sees one snapshot from its first read on, and a level asked after a read is refused.
///
/// Scenario: the table `marks` holds the row 1. A transaction of the test database bound to its key is isolated at repeatable read, then reads the table; another transaction writes the row 2 and is finished; the first reads the table again. Then a transaction of the database bound to none reads the table, and is isolated after it.
///
/// Expected behavior:
/// - the bound transaction holds the tests' key, `test`, and reads the row 1 alone both times;
/// - the late level is refused as `Failure::Reported`, with Postgres's code `25001`.
#[tokio::test]
async fn an_isolated_transaction_sees_one_snapshot_and_a_late_level_is_refused() {
    let wait = Duration::from_secs(1);
    let test = fresh(wait, wait).await.unwrap();
    test.kept("CREATE TABLE marks (n integer); INSERT INTO marks VALUES (1)")
        .await
        .unwrap();

    let mut reading = test.bound().begin().await.unwrap();
    reading.isolate(Isolation::RepeatableRead).await.unwrap();
    let key = reading.key().cloned();
    let before = read(&mut reading).await;
    let mut writing = test.database().begin().await.unwrap();
    sqlx::query("INSERT INTO marks VALUES (2)")
        .execute(writing.connection())
        .await
        .unwrap();
    writing.finish().await.unwrap();
    let after = read(&mut reading).await;
    drop(reading);
    let mut late = test.database().begin().await.unwrap();
    read(&mut late).await;
    let refused = late.isolate(Isolation::RepeatableRead).await;
    drop(late);
    test.remove().await.unwrap();

    assert_eq!(key, Some(TestDatabase::key()));
    assert_eq!(TestDatabase::key().as_str(), "test");
    assert_eq!((before, after), (vec![1], vec![1]));
    assert!(
        matches!(&refused, Err(Failure::Reported { code: Some(code), words: _ }) if code == "25001"),
        "{refused:?}"
    );
}

/// A read-only transaction refuses a write, and keeps nothing.
///
/// Scenario: the table `marks` holds the row 1. A transaction of the test database bound to its key is made read only, then writes the row 2; a new transaction reads the table.
///
/// Expected behavior:
/// - the write is refused as `Failure::Reported`, with Postgres's code `25006`;
/// - the table holds the row 1 alone.
#[tokio::test]
async fn a_read_only_transaction_refuses_a_write() {
    let wait = Duration::from_secs(1);
    let test = fresh(wait, wait).await.unwrap();
    test.kept("CREATE TABLE marks (n integer); INSERT INTO marks VALUES (1)")
        .await
        .unwrap();

    let mut reading = test.bound().begin().await.unwrap();
    reading.read_only().await.unwrap();
    let written = sqlx::query("INSERT INTO marks VALUES (2)")
        .execute(reading.connection())
        .await
        .map_err(|error| Failure::of(&error));
    drop(reading);
    let rows = marks(test.database()).await.unwrap();
    test.remove().await.unwrap();

    assert!(
        matches!(&written, Err(Failure::Reported { code: Some(code), words: _ }) if code == "25006"),
        "{written:?}"
    );
    assert_eq!(rows, [1]);
}
