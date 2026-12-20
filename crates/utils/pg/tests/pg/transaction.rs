// SPDX-License-Identifier: Apache-2.0
//! A transaction's writes, kept together or lost together.

use std::time::Duration;

use firstorder_pg::Failure;

use crate::{fresh, kept, marks};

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

/// A transaction in which Postgres failed a statement keeps nothing, and `finish` fails.
///
/// Scenario: a table whose one column is unique holds the row 1; one transaction writes the row 2, then the row 1 again, and is finished; a new transaction reads the table.
///
/// Expected behavior:
/// - the second write fails as `Failure::Unique`, under `marks_n_key`;
/// - `finish` fails as `Failure::Reported`, with Postgres's code for a transaction that met a failure, `25P02`, and its words;
/// - the table holds the row 1 alone.
#[tokio::test]
async fn a_transaction_in_which_a_statement_failed_keeps_nothing_and_finish_fails() {
    let wait = Duration::from_secs(1);
    let test = fresh(wait, wait).await.unwrap();
    let database = test.database();
    kept(
        database,
        "CREATE TABLE marks (n integer UNIQUE); INSERT INTO marks VALUES (1)",
    )
    .await
    .unwrap();

    let mut failing = database.begin().await.unwrap();
    sqlx::query("INSERT INTO marks VALUES (2)")
        .execute(failing.connection())
        .await
        .unwrap();
    let again = sqlx::query("INSERT INTO marks VALUES (1)")
        .execute(failing.connection())
        .await
        .err()
        .map(|error| Failure::of(&error));
    let finished = failing.finish().await;
    let rows = marks(database).await.unwrap();
    test.remove().await.unwrap();

    assert_eq!(
        again,
        Some(Failure::Unique {
            constraint: Some("marks_n_key".to_owned())
        })
    );
    assert_eq!(
        finished,
        Err(Failure::Reported {
            code: Some("25P02".to_owned()),
            words:
                "current transaction is aborted, commands ignored until end of transaction block"
                    .to_owned(),
        })
    );
    assert_eq!(rows, [1]);
}

/// A failure with no code, the driver's own, leaves the transaction standing, and `finish` keeps what it wrote.
///
/// Scenario: a table holds the row 1; one transaction writes the row 2, then asks for one row of the table where it holds none, which the driver answers with no code of Postgres, and is finished; a new transaction reads the table.
///
/// Expected behavior:
/// - the read fails as `Failure::Reported`, with no code and the driver's words for no row;
/// - `finish` answers `Ok`;
/// - the table holds the rows 1 and 2.
#[tokio::test]
async fn a_failure_with_no_code_leaves_the_transaction_standing_and_finish_keeps_its_writes() {
    let wait = Duration::from_secs(1);
    let test = fresh(wait, wait).await.unwrap();
    let database = test.database();
    kept(
        database,
        "CREATE TABLE marks (n integer); INSERT INTO marks VALUES (1)",
    )
    .await
    .unwrap();

    let mut standing = database.begin().await.unwrap();
    sqlx::query("INSERT INTO marks VALUES (2)")
        .execute(standing.connection())
        .await
        .unwrap();
    let none: Result<i32, Failure> = sqlx::query_scalar("SELECT n FROM marks WHERE n = 3")
        .fetch_one(standing.connection())
        .await
        .map_err(|error| Failure::of(&error));
    let finished = standing.finish().await;
    let rows = marks(database).await.unwrap();
    test.remove().await.unwrap();

    assert_eq!(
        none,
        Err(Failure::Reported {
            code: None,
            words: "no rows returned by a query that expected to return at least one row"
                .to_owned(),
        })
    );
    assert_eq!(finished, Ok(()));
    assert_eq!(rows, [1, 2]);
}

/// A commit that itself fails keeps nothing, and `finish` answers its failure.
///
/// Scenario: a table whose one column is a unique key checked at commit holds the row 1; one transaction writes the row 2, then the row 1 again, and is finished; a new transaction reads the table.
///
/// Expected behavior:
/// - both writes succeed, since the key is checked at commit;
/// - `finish` fails as `Failure::Unique`, under `marks_n_key`;
/// - the table holds the row 1 alone.
#[tokio::test]
async fn a_commit_that_itself_fails_keeps_nothing_and_finish_answers_its_failure() {
    let wait = Duration::from_secs(1);
    let test = fresh(wait, wait).await.unwrap();
    let database = test.database();
    kept(
        database,
        "CREATE TABLE marks (n integer UNIQUE DEFERRABLE INITIALLY DEFERRED); INSERT INTO marks VALUES (1)",
    )
    .await
    .unwrap();

    let mut deferring = database.begin().await.unwrap();
    let writes = sqlx::raw_sql("INSERT INTO marks VALUES (2); INSERT INTO marks VALUES (1)")
        .execute(deferring.connection())
        .await
        .map(|_| ())
        .map_err(|error| Failure::of(&error));
    let finished = deferring.finish().await;
    let rows = marks(database).await.unwrap();
    test.remove().await.unwrap();

    assert_eq!(writes, Ok(()));
    assert_eq!(
        finished,
        Err(Failure::Unique {
            constraint: Some("marks_n_key".to_owned())
        })
    );
    assert_eq!(rows, [1]);
}
