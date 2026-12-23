// SPDX-License-Identifier: Apache-2.0
//! Whether a database's history fits a context's migrations, read and never written: the tests' two migrations, in the folder `history` beside this file, and their pair that runs both ways, in the folder `both_ways`.

use std::num::NonZeroU32;
use std::time::Duration;

use firstorder_pg::{Database, Failure, Fit, TestDatabase, Timeouts, Unmigrated, fits, migrate};
use sqlx::AssertSqlSafe;
use sqlx::migrate::Migrator;

use crate::{fresh, kept};

/// The history's table of the tests' migrations.
const HISTORY: &str = "tests_migrations";

/// Returns the tests' two migrations.
fn migrations() -> Migrator {
    sqlx::migrate!("tests/pg/history")
}

/// Makes an empty database of its own, whose connections wait 1 s for a lock and let a transaction sit idle for 10 s.
async fn empty() -> TestDatabase {
    fresh(Duration::from_secs(1), Duration::from_secs(10))
        .await
        .unwrap()
}

/// Returns the names of the tables that `database` holds, in order, as a new transaction reads them.
async fn tables(database: &Database) -> Vec<String> {
    let mut reading = database.begin().await.unwrap();
    sqlx::query_scalar(
        "SELECT tablename::text FROM pg_tables WHERE schemaname = 'public' ORDER BY tablename",
    )
    .fetch_all(reading.connection())
    .await
    .unwrap()
}

/// A database that keeps no history is unkept, behind every migration, and the reading makes no table.
///
/// Scenario: on an empty database, whether the history fits the tests' migrations is read, and the database's tables are listed before and after.
///
/// Expected behavior:
/// - it is unkept, behind the migrations 1 and 2;
/// - the database holds no table, before and after.
#[tokio::test]
async fn a_database_that_keeps_no_history_is_behind_every_migration_and_nothing_is_made() {
    let test = empty().await;
    let database = test.database();

    let before = tables(database).await;
    let fit = fits(database, HISTORY, migrations()).await;
    let after = tables(database).await;
    test.remove().await.unwrap();

    assert_eq!(
        fit,
        Ok(Fit::Unkept {
            versions: vec![1, 2]
        })
    );
    assert_eq!((before, after), (Vec::new(), Vec::new()));
}

/// A history that ran each migration as it is now fits them, and so does one that holds a later migration, which a newer release ran; the reading changes no table.
///
/// Scenario: the tests' migrations run on an empty database, and whether its history fits them is read; then a later migration, 3, is kept in the history by hand, with the table that it made, and it is read again. The tables are listed before and after each reading.
///
/// Expected behavior:
/// - each reading fits;
/// - the tables are the same before and after each reading.
#[tokio::test]
async fn a_history_that_ran_each_migration_fits_and_so_does_a_later_one() {
    let test = empty().await;
    let database = test.database();
    migrate(database, HISTORY, migrations()).await.unwrap();

    let ran = tables(database).await;
    let fit = fits(database, HISTORY, migrations()).await;
    let read = tables(database).await;
    kept(
        database,
        "CREATE TABLE third (n integer);
        INSERT INTO tests_migrations (version, description, success, checksum, execution_time)
        VALUES (3, 'third', true, '\\x03', 0)",
    )
    .await
    .unwrap();
    let later = tables(database).await;
    let later_fit = fits(database, HISTORY, migrations()).await;
    let later_read = tables(database).await;
    test.remove().await.unwrap();

    assert_eq!((fit, later_fit), (Ok(Fit::Fits), Ok(Fit::Fits)));
    assert_eq!(ran, read);
    assert_eq!(later, later_read);
}

/// A history that lacks a migration is behind it.
///
/// Scenario: the tests' migrations run on an empty database; then the history's row of the migration 2 is taken out by hand, and whether the history fits the migrations is read.
///
/// Expected behavior:
/// - it is behind the migration 2 alone.
#[tokio::test]
async fn a_history_that_lacks_a_migration_is_behind_it() {
    let test = empty().await;
    let database = test.database();
    migrate(database, HISTORY, migrations()).await.unwrap();
    kept(database, "DELETE FROM tests_migrations WHERE version = 2")
        .await
        .unwrap();

    let fit = fits(database, HISTORY, migrations()).await;
    test.remove().await.unwrap();

    assert_eq!(fit, Ok(Fit::Behind { versions: vec![2] }));
}

/// A history whose migration has changed since it ran, or failed partway, does not fit, in the driver's words, as a run of the migrations finds it.
///
/// Scenario: the tests' migrations run on two empty databases. On the first, the checksum that the history keeps of the migration 1 is changed by hand; on the second, the history's row of the migration 2 is marked as failed. Whether each history fits the migrations is read, and the migrations are run on the first again.
///
/// Expected behavior:
/// - the first is `Unfit`, saying that the migration 1 has changed since it ran, as the run says;
/// - the second is `Unfit`, saying that the migration 2 is applied partway.
#[tokio::test]
async fn a_history_whose_migration_changed_or_failed_partway_is_unfit() {
    let (changed, failed) = (empty().await, empty().await);
    migrate(changed.database(), HISTORY, migrations())
        .await
        .unwrap();
    migrate(failed.database(), HISTORY, migrations())
        .await
        .unwrap();
    kept(
        changed.database(),
        "UPDATE tests_migrations SET checksum = '\\x00' WHERE version = 1",
    )
    .await
    .unwrap();
    kept(
        failed.database(),
        "UPDATE tests_migrations SET success = false WHERE version = 2",
    )
    .await
    .unwrap();

    let changed_fit = fits(changed.database(), HISTORY, migrations()).await;
    let run = migrate(changed.database(), HISTORY, migrations()).await;
    let failed_fit = fits(failed.database(), HISTORY, migrations()).await;
    changed.remove().await.unwrap();
    failed.remove().await.unwrap();

    let words = "migration 1 was previously applied but has been modified".to_owned();
    assert_eq!(changed_fit, Err(Unmigrated::Unfit(words.clone())));
    assert_eq!(run, Err(Unmigrated::Unfit(words)));
    assert_eq!(
        failed_fit,
        Err(Unmigrated::Unfit(
            "migration 2 is partially applied; fix and remove row from `_sqlx_migrations` table"
                .to_owned()
        ))
    );
}

/// A failure of Postgres inside the reading is `Failed`, with Postgres's code, as a run of the migrations reads one: a relation of the history's name that is no history, a sequence, has no column of a history.
///
/// Scenario: an empty database keeps a sequence named as the tests' history; whether the history fits the tests' migrations is read.
///
/// Expected behavior:
/// - it is `Failed`, with the code of a column that does not exist, `42703`.
#[tokio::test]
async fn a_relation_of_the_historys_name_that_is_no_history_is_failed_with_its_code() {
    let test = empty().await;
    kept(test.database(), "CREATE SEQUENCE tests_migrations")
        .await
        .unwrap();

    let fit = fits(test.database(), HISTORY, migrations()).await;
    test.remove().await.unwrap();

    assert_eq!(reported(fit), Some("42703".to_owned()));
}

/// Returns the code that Postgres reported, where `fit` is `Failed` with one; none otherwise.
fn reported(fit: Result<Fit, Unmigrated>) -> Option<String> {
    match fit {
        Err(Unmigrated::Failed(Failure::Reported { code, words: _ })) => code,
        Err(
            Unmigrated::Failed(
                Failure::Busy
                | Failure::Lost
                | Failure::Unique { constraint: _ }
                | Failure::OutOfOrder,
            )
            | Unmigrated::Unfit(_),
        )
        | Ok(_) => None,
    }
}

/// The reading only reads: a history's name that names a view whose reading would write is refused, and nothing moves, though a write of a sequence is one that no ending of a transaction takes back.
///
/// Scenario: an empty database keeps a sequence `moved`, and a view named as the tests' history whose every reading takes the sequence's next value; whether the history fits the tests' migrations is read, and then whether the sequence has given a value.
///
/// Expected behavior:
/// - it is `Failed`, with the code of a statement that a transaction that only reads refuses, `25006`;
/// - the sequence has given no value.
#[tokio::test]
async fn a_history_whose_reading_would_write_is_refused_and_nothing_moves() {
    let test = empty().await;
    kept(
        test.database(),
        "CREATE SEQUENCE moved;
        CREATE VIEW tests_migrations AS
        SELECT 1::bigint AS version, true AS success, '\\x00'::bytea AS checksum
        WHERE nextval('moved') > 0",
    )
    .await
    .unwrap();

    let fit = fits(test.database(), HISTORY, migrations()).await;
    let mut reading = test.database().begin().await.unwrap();
    let moved: bool = sqlx::query_scalar("SELECT is_called FROM moved")
        .fetch_one(reading.connection())
        .await
        .unwrap();
    drop(reading);
    test.remove().await.unwrap();

    assert_eq!(reported(fit), Some("25006".to_owned()));
    assert!(!moved);
}

/// A pair of migrations that runs both ways is read by its migration up alone, as a run of the migrations reads it: the migration down is never run forward.
///
/// Scenario: the tests' pair that runs both ways, in the folder `both_ways` beside this file, under a history of its own; whether the history fits it is read on an empty database, then the pair runs, and it is read again.
///
/// Expected behavior:
/// - the empty database is unkept, behind the version 1, once;
/// - once the pair has run, the history fits it.
#[tokio::test]
async fn a_pair_that_runs_both_ways_is_read_by_its_migration_up_alone() {
    const BOTH_WAYS: &str = "both_ways_migrations";
    let test = empty().await;
    let database = test.database();

    let empty_fit = fits(database, BOTH_WAYS, sqlx::migrate!("tests/pg/both_ways")).await;
    migrate(database, BOTH_WAYS, sqlx::migrate!("tests/pg/both_ways"))
        .await
        .unwrap();
    let ran_fit = fits(database, BOTH_WAYS, sqlx::migrate!("tests/pg/both_ways")).await;
    test.remove().await.unwrap();

    assert_eq!(
        (empty_fit, ran_fit),
        (Ok(Fit::Unkept { versions: vec![1] }), Ok(Fit::Fits))
    );
}

/// The reading needs no write: it answers on a database whose every transaction only reads, where making a table would fail.
///
/// Scenario: the tests' migrations run on one empty database, and none on another; each database is then set so that every transaction of a new session only reads, and whether each history fits the migrations is read through new sessions.
///
/// Expected behavior:
/// - the migrated database fits;
/// - the empty one is unkept, behind the migrations 1 and 2.
#[tokio::test]
async fn the_reading_answers_where_every_transaction_only_reads() {
    let (migrated, empty_one) = (empty().await, empty().await);
    migrate(migrated.database(), HISTORY, migrations())
        .await
        .unwrap();
    let mut fit = Vec::new();
    for test in [&migrated, &empty_one] {
        let mut setting = test.database().begin().await.unwrap();
        sqlx::raw_sql(AssertSqlSafe(format!(
            "ALTER DATABASE {} SET default_transaction_read_only = on",
            test.name()
        )))
        .execute(setting.connection())
        .await
        .unwrap();
        setting.finish().await.unwrap();
        let timeouts = Timeouts {
            lock: Duration::from_secs(1),
            idle: Duration::from_secs(10),
        };
        let reading = test.connected(NonZeroU32::MIN, timeouts).await.unwrap();
        fit.push(fits(&reading, HISTORY, migrations()).await);
    }
    migrated.remove().await.unwrap();
    empty_one.remove().await.unwrap();

    assert_eq!(
        fit,
        [
            Ok(Fit::Fits),
            Ok(Fit::Unkept {
                versions: vec![1, 2]
            })
        ]
    );
}
