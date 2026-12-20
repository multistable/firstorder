// SPDX-License-Identifier: Apache-2.0
//! A transaction's writes, kept together or lost together.

use std::time::Duration;

use crate::{fresh, kept};

/// A transaction's writes are kept by `finish`, and lost when it is dropped.
///
/// Scenario: one transaction writes the row 1 and is finished; another writes the row 2 and is dropped unfinished; a third reads the table.
///
/// Expected behavior:
/// - the table holds the row 1 alone.
#[tokio::test]
async fn a_transactions_writes_are_kept_by_finish_and_lost_when_it_is_dropped() {
    let wait = Duration::from_secs(1);
    let test = fresh(wait, wait).await.unwrap();
    let database = test.database();
    kept(database, "CREATE TABLE marks (n integer)")
        .await
        .unwrap();

    let mut finished = database.begin().await.unwrap();
    sqlx::query("INSERT INTO marks VALUES (1)")
        .execute(finished.connection())
        .await
        .unwrap();
    finished.finish().await.unwrap();
    let mut dropped = database.begin().await.unwrap();
    sqlx::query("INSERT INTO marks VALUES (2)")
        .execute(dropped.connection())
        .await
        .unwrap();
    drop(dropped);
    let mut reading = database.begin().await.unwrap();
    let rows: Vec<i32> = sqlx::query_scalar("SELECT n FROM marks ORDER BY n")
        .fetch_all(reading.connection())
        .await
        .unwrap();
    drop(reading);
    test.remove().await.unwrap();

    assert_eq!(rows, [1]);
}
