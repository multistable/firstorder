// SPDX-License-Identifier: Apache-2.0
//! Whether a database's history fits the board's migrations, read and never written.

use board_ports::Failure;
use firstorder_board_infrastructure::fits;
use pg::Fit;

use crate::fresh::Fresh;

/// Returns the names of the tables that `fresh` holds, in order, as a new transaction reads them.
async fn tables(fresh: &Fresh) -> Vec<String> {
    let mut reading = fresh.database().begin().await.unwrap();
    sqlx::query_scalar(
        "SELECT tablename::text FROM pg_tables WHERE schemaname = 'public' ORDER BY tablename",
    )
    .fetch_all(reading.connection())
    .await
    .unwrap()
}

/// A database that keeps no history of the board's is unkept, behind each of its migrations, and the reading makes no table.
///
/// Scenario: on an empty database, whether its history fits the board's migrations is read, and its tables are listed before and after.
///
/// Expected behavior:
/// - it is unkept, behind the migrations 1, 2 and 3;
/// - the database holds no table, before and after.
#[tokio::test]
async fn an_empty_database_is_behind_each_of_the_boards_migrations_and_nothing_is_made() {
    let fresh = Fresh::unshaped().await;

    let before = tables(&fresh).await;
    let fit = fits(fresh.database()).await;
    let after = tables(&fresh).await;
    fresh.remove().await;

    assert_eq!(
        fit,
        Ok(Fit::Unkept {
            versions: vec![1, 2, 3]
        })
    );
    assert_eq!((before, after), (Vec::new(), Vec::new()));
}

/// A database of the board's shape fits its migrations, and so does one whose history holds a later migration, which a newer release ran; one whose history lacks the last migration is behind it.
///
/// Scenario: on a database brought to the board's shape, whether its history fits the board's migrations is read; then a later migration, 4, is kept in the history by hand, and it is read again; then the history's row of the migration 3 is taken out by hand, and it is read once more.
///
/// Expected behavior:
/// - the first two readings fit;
/// - the third is behind the migration 3 alone.
#[tokio::test]
async fn a_database_of_the_boards_shape_fits_and_one_that_lacks_a_migration_is_behind_it() {
    let fresh = Fresh::create().await;

    let shaped = fits(fresh.database()).await;
    fresh
        .kept(
            "INSERT INTO board_migrations (version, description, success, checksum, execution_time)
            VALUES (4, 'later', true, '\\x04', 0)",
        )
        .await;
    let later = fits(fresh.database()).await;
    fresh
        .kept("DELETE FROM board_migrations WHERE version = 3")
        .await;
    let behind = fits(fresh.database()).await;
    fresh.remove().await;

    assert_eq!((shaped, later), (Ok(Fit::Fits), Ok(Fit::Fits)));
    assert_eq!(behind, Ok(Fit::Behind { versions: vec![3] }));
}

/// A history whose migration has changed since it ran is `Corrupt`, in the words in which a run of the migrations reads it.
///
/// Scenario: a database is brought to the board's shape; the checksum that its history keeps of the first migration is changed by hand, and whether the history fits the board's migrations is read.
///
/// Expected behavior:
/// - it is `Corrupt`, saying that the migration 1 has changed since it ran.
#[tokio::test]
async fn a_history_whose_migration_changed_is_corrupt_as_a_run_reads_it() {
    let fresh = Fresh::create().await;
    fresh
        .kept("UPDATE board_migrations SET checksum = '\\x00' WHERE version = 1")
        .await;

    let changed = fits(fresh.database()).await;
    fresh.remove().await;

    assert_eq!(
        changed,
        Err(Failure::Corrupt(
            "The board's history of migrations does not fit its migrations: migration 1 of the history `board_migrations` ran and has since changed.".to_owned()
        ))
    );
}
