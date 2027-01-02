// SPDX-License-Identifier: Apache-2.0
//! A transaction's writes, kept together or lost together.

use std::time::Duration;

use firstorder_pg::Failure;

use crate::{fresh, marks};

mod span;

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
    test.kept("CREATE TABLE marks (n integer)").await.unwrap();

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
    test.kept("CREATE TABLE marks (n integer UNIQUE); INSERT INTO marks VALUES (1)")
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
    test.kept("CREATE TABLE marks (n integer); INSERT INTO marks VALUES (1)")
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
    test.kept("CREATE TABLE marks (n integer UNIQUE DEFERRABLE INITIALLY DEFERRED); INSERT INTO marks VALUES (1)",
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

/// A step back is refused, and changes nothing: ranks rise, and within one rank keys rise.
///
/// Scenario: a transaction takes the step of key `b` at rank 2; then asks for the step of key `z` at rank 1 and of key `a` at rank 2; then takes the step of key `c` at rank 2 and of key `a` at rank 3.
///
/// Expected behavior:
/// - both asks fail as `Failure::OutOfOrder`, and neither step is taken;
/// - the steps of `c` at rank 2 and of `a` at rank 3 are taken, since each comes after the last one taken;
/// - the key `a`, taken at rank 3 alone, is not taken at rank 2.
#[tokio::test]
async fn a_step_back_is_refused_and_changes_nothing() {
    let wait = Duration::from_secs(1);
    let test = fresh(wait, wait).await.unwrap();
    let mut transaction = test.database().begin().await.unwrap();

    let first = transaction.take(2, b"b");
    let back = [transaction.take(1, b"z"), transaction.take(2, b"a")];
    let refused_taken = [transaction.taken(1, b"z"), transaction.taken(2, b"a")];
    let forward = [transaction.take(2, b"c"), transaction.take(3, b"a")];
    let ranked = [transaction.taken(3, b"a"), transaction.taken(2, b"a")];
    drop(transaction);
    test.remove().await.unwrap();

    assert_eq!(first, Ok(()));
    assert_eq!(back, [Err(Failure::OutOfOrder), Err(Failure::OutOfOrder)]);
    assert_eq!(refused_taken, [false, false]);
    assert_eq!(forward, [Ok(()), Ok(())]);
    assert_eq!(ranked, [true, false]);
}

/// The last step taken, taken again, is no step back; an earlier one taken again is.
///
/// Scenario: a transaction takes the step of key `a` at rank 1 twice, then the step of key `b` at rank 1, then the step of key `a` at rank 1 once more.
///
/// Expected behavior:
/// - the first three are taken;
/// - the last fails as `Failure::OutOfOrder`, though that step was taken before, since `b` was taken after it;
/// - the steps of `a` and of `b` at rank 1 are each taken.
#[tokio::test]
async fn the_same_step_twice_is_taken_and_an_earlier_one_again_is_refused() {
    let wait = Duration::from_secs(1);
    let test = fresh(wait, wait).await.unwrap();
    let mut transaction = test.database().begin().await.unwrap();

    let taken = [
        transaction.take(1, b"a"),
        transaction.take(1, b"a"),
        transaction.take(1, b"b"),
    ];
    let again = transaction.take(1, b"a");
    let kept = [transaction.taken(1, b"a"), transaction.taken(1, b"b")];
    drop(transaction);
    test.remove().await.unwrap();

    assert_eq!(taken, [Ok(()), Ok(()), Ok(())]);
    assert_eq!(again, Err(Failure::OutOfOrder));
    assert_eq!(kept, [true, true]);
}

/// A row that a caller noted as locked is held at the rank that it was noted at alone, in whatever order rows are noted, and is no step.
///
/// Scenario: a transaction takes the step of key `a` at rank 1, and notes the row `z` and then the row `b` as locked at rank 1; it is asked for each at rank 1, for the row `z` at rank 2 and for the row `a` at rank 1, and then takes the step of key `c` at rank 1.
///
/// Expected behavior:
/// - it holds `z` and `b` at rank 1, and neither `z` at rank 2 nor `a`, which is a step and no row;
/// - the step of `c` is taken, though `z` was noted before it, and `z` is no step taken.
#[tokio::test]
async fn a_row_noted_as_locked_is_held_at_its_rank_and_is_no_step() {
    let wait = Duration::from_secs(1);
    let test = fresh(wait, wait).await.unwrap();
    let mut transaction = test.database().begin().await.unwrap();

    let first = transaction.take(1, b"a");
    transaction.hold(1, b"z");
    transaction.hold(1, b"b");
    let held = [(1, b"z"), (1, b"b"), (2, b"z"), (1, b"a")]
        .map(|(rank, key)| transaction.holds(rank, key));
    let next = transaction.take(1, b"c");
    let taken = transaction.taken(1, b"z");
    drop(transaction);
    test.remove().await.unwrap();

    assert_eq!([first, next], [Ok(()), Ok(())]);
    assert_eq!(held, [true, true, false, false]);
    assert!(!taken);
}

/// A transaction's time is read from the server's clock when it is first asked, never when the transaction began, and is the same however often it is asked.
///
/// Scenario: a transaction reads the server's time at its start, waits 20 ms on the server, asks its time three times, and reads the server's clock again.
///
/// Expected behavior:
/// - the three answers are one value;
/// - it is at least 20 ms after the transaction's start, and no later than the server's clock read after it.
#[tokio::test]
async fn a_transactions_time_is_read_once_from_the_servers_clock() {
    let wait = Duration::from_secs(1);
    let test = fresh(wait, wait).await.unwrap();
    let mut transaction = test.database().begin().await.unwrap();
    let started: i64 = sqlx::query_scalar("SELECT (extract(epoch FROM now()) * 1000000)::bigint")
        .fetch_one(transaction.connection())
        .await
        .unwrap();
    sqlx::query("SELECT pg_sleep(0.02)")
        .execute(transaction.connection())
        .await
        .unwrap();

    let asked = [
        transaction.time().await.unwrap(),
        transaction.time().await.unwrap(),
        transaction.time().await.unwrap(),
    ];
    let later: i64 =
        sqlx::query_scalar("SELECT (extract(epoch FROM clock_timestamp()) * 1000000)::bigint")
            .fetch_one(transaction.connection())
            .await
            .unwrap();
    drop(transaction);
    test.remove().await.unwrap();

    assert_eq!(asked, [asked[0]; 3]);
    assert!(asked[0] - started >= 20_000, "{asked:?} {started}");
    assert!(asked[0] <= later, "{asked:?} {later}");
}

/// A transaction's clock is read anew until its time is, and is its time from then on; where its handle fixed a time, it is that one.
///
/// Scenario: a transaction reads its clock, waits 20 ms on the server, reads its time, and reads its clock again; one of a handle that is fixed at 1 January 2000, 00:00:00.000001 UTC reads its clock.
///
/// Expected behavior:
/// - the time is at least 20 ms after the clock that was read first, and the clock read after it is the time;
/// - the fixed handle's answers that time, 946,684,800,000,001 µs since 1970.
#[tokio::test]
async fn a_transactions_clock_leaves_its_time_unread() {
    let wait = Duration::from_secs(1);
    let test = fresh(wait, wait).await.unwrap();
    let mut transaction = test.database().begin().await.unwrap();

    let before = transaction.clock().await.unwrap();
    sqlx::query("SELECT pg_sleep(0.02)")
        .execute(transaction.connection())
        .await
        .unwrap();
    let time = transaction.time().await.unwrap();
    let after = transaction.clock().await;
    let mut fixed = test
        .database()
        .fixed(946_684_800_000_001)
        .begin()
        .await
        .unwrap();
    let told = fixed.clock().await;
    drop((transaction, fixed));
    test.remove().await.unwrap();

    assert!(time - before >= 20_000, "{before} {time}");
    assert_eq!(after, Ok(time));
    assert_eq!(told, Ok(946_684_800_000_001));
}

/// A handle whose clock is fixed gives each of its transactions that time, asked or not of the server, and the handle that it came from still reads the server's clock.
///
/// Scenario: a handle is fixed at 1 January 2000, 00:00:00.000001 UTC; two of its transactions each ask their time twice, the second after a statement that divides by zero; a transaction of the first handle asks its time.
///
/// Expected behavior:
/// - each of the fixed handle's four answers is that time, 946,684,800,000,001 µs since 1970, the one after the failed statement too;
/// - the first handle's transaction answers a time later than 1 January 2026, as the server's clock reads.
#[tokio::test]
async fn a_handle_whose_clock_is_fixed_gives_each_transaction_that_time() {
    let wait = Duration::from_secs(1);
    let test = fresh(wait, wait).await.unwrap();
    let fixed = test.database().fixed(946_684_800_000_001);

    let mut first = fixed.begin().await.unwrap();
    let mut second = fixed.begin().await.unwrap();
    let mut answers = vec![first.time().await, first.time().await, second.time().await];
    sqlx::query("SELECT 1 / 0")
        .execute(second.connection())
        .await
        .unwrap_err();
    answers.push(second.time().await);
    drop((first, second));
    let mut server = test.database().begin().await.unwrap();
    let read = server.time().await.unwrap();
    drop(server);
    test.remove().await.unwrap();

    assert_eq!(answers, vec![Ok(946_684_800_000_001); 4]);
    assert!(read > 1_767_225_600_000_000, "{read}");
}

/// A transaction in which Postgres failed a statement keeps its steps and its time in the program, and only the server refuses.
///
/// Scenario: one transaction takes the step of key `a` at rank 1 and reads its time; a statement divides by zero; then it asks its time again, whether that step was taken, for the step of key `z` at rank 0 and of key `b` at rank 2, and is finished. Another transaction divides by zero before it first asks its time.
///
/// Expected behavior:
/// - the first transaction answers the same time, the step taken, `Failure::OutOfOrder` for the step back and the step forward taken;
/// - its `finish` fails as `Failure::Reported` with `25P02`;
/// - the other transaction's time fails as `Failure::Reported` with `25P02`, since its first ask goes to the server.
#[tokio::test]
async fn a_failed_transaction_keeps_its_steps_and_time_and_the_server_refuses() {
    let wait = Duration::from_secs(1);
    let test = fresh(wait, wait).await.unwrap();
    let database = test.database();
    let divide = "SELECT 1 / 0";

    let mut failed = database.begin().await.unwrap();
    failed.take(1, b"a").unwrap();
    let time = failed.time().await.unwrap();
    sqlx::query(divide)
        .execute(failed.connection())
        .await
        .unwrap_err();
    let after = (
        failed.time().await,
        failed.taken(1, b"a"),
        failed.take(0, b"z"),
        failed.take(2, b"b"),
    );
    let finished = failed.finish().await;
    let mut unread = database.begin().await.unwrap();
    sqlx::query(divide)
        .execute(unread.connection())
        .await
        .unwrap_err();
    let unread_time = unread.time().await;
    drop(unread);
    test.remove().await.unwrap();

    let aborted = Failure::Reported {
        code: Some("25P02".to_owned()),
        words: "current transaction is aborted, commands ignored until end of transaction block"
            .to_owned(),
    };
    assert_eq!(after, (Ok(time), true, Err(Failure::OutOfOrder), Ok(())));
    assert_eq!(finished, Err(aborted.clone()));
    assert_eq!(unread_time, Err(aborted));
}
