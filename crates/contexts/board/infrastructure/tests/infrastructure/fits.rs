// SPDX-License-Identifier: Apache-2.0
//! Whether a database's history fits the board's migrations, read and never written.

use board_ports::Failure;
use firstorder_board_infrastructure::fits;
use firstorder_board_infrastructure::testing::Empty;
use pg::{Fit, TestDatabase};

/// A database that keeps no history of the board's is unkept, behind each of its migrations, and the reading makes no table.
///
/// Scenario: on an empty database, whether its history fits the board's migrations is read, and its tables are listed before and after.
///
/// Expected behavior:
/// - it is unkept, behind the migrations 1, 2, 3, 4, 5, 6, 7 and 8;
/// - the database holds no table, before and after.
#[tokio::test]
async fn an_empty_database_is_behind_each_of_the_boards_migrations_and_nothing_is_made() {
    let empty = Empty::unshaped(TestDatabase::TIMEOUTS).await.unwrap();

    let before = empty.tables().await.unwrap();
    let fit = fits(empty.database()).await;
    let after = empty.tables().await.unwrap();
    empty.remove().await.unwrap();

    assert_eq!(
        fit,
        Ok(Fit::Unkept {
            versions: vec![1, 2, 3, 4, 5, 6, 7, 8]
        })
    );
    assert_eq!((before, after), (Vec::new(), Vec::new()));
}

/// A database of the board's shape fits its migrations, and so does one whose history holds a later migration, which a newer release ran; one whose history lacks the last migration is behind it.
///
/// Scenario: on a database brought to the board's shape, whether its history fits the board's migrations is read; then a later migration, 9, is kept in the history by hand, and it is read again; then the history's row of the migration 8 is taken out by hand, and it is read once more.
///
/// Expected behavior:
/// - the first two readings fit;
/// - the third is behind the migration 8 alone.
#[tokio::test]
async fn a_database_of_the_boards_shape_fits_and_one_that_lacks_a_migration_is_behind_it() {
    let empty = Empty::create().await.unwrap();

    let shaped = fits(empty.database()).await;
    empty
        .kept(
            "INSERT INTO board_migrations (version, description, success, checksum, execution_time)
            VALUES (9, 'later', true, '\\x09', 0)",
        )
        .await
        .unwrap();
    let later = fits(empty.database()).await;
    empty
        .kept("DELETE FROM board_migrations WHERE version = 8")
        .await
        .unwrap();
    let behind = fits(empty.database()).await;
    empty.remove().await.unwrap();

    assert_eq!((shaped, later), (Ok(Fit::Fits), Ok(Fit::Fits)));
    assert_eq!(behind, Ok(Fit::Behind { versions: vec![8] }));
}

/// A history whose migration has changed since it ran is `Corrupt`, in the words in which a run of the migrations reads it.
///
/// Scenario: a database is brought to the board's shape; the checksum that its history keeps of the first migration is changed by hand, and whether the history fits the board's migrations is read.
///
/// Expected behavior:
/// - it is `Corrupt`, saying that the migration 1 has changed since it ran.
#[tokio::test]
async fn a_history_whose_migration_changed_is_corrupt_as_a_run_reads_it() {
    let empty = Empty::create().await.unwrap();
    empty
        .kept("UPDATE board_migrations SET checksum = '\\x00' WHERE version = 1")
        .await
        .unwrap();

    let changed = fits(empty.database()).await;
    empty.remove().await.unwrap();

    assert_eq!(
        changed,
        Err(Failure::Corrupt(
            "A history of migrations does not fit them: migration 1 of the history `board_migrations` ran and has since changed.".to_owned()
        ))
    );
}
