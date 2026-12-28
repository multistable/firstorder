// SPDX-License-Identifier: Apache-2.0
//! The order in which `migrate` runs the migrations of the contexts, bottom-up, as one context's tables may name another's below it.

use pg::TestDatabase;

use super::local::migrated;
use crate::serve::fresh;

/// `migrate` runs access's migrations before the board's, bottom-up, so that a table of the board may name one of access's.
///
/// Scenario: `migrate` is run on an empty test database, with no organisation to make.
///
/// Expected behavior:
/// - it exits 0;
/// - each history holds its migrations, and every migration of access's was installed before any of the board's.
#[tokio::test]
async fn migrate_runs_accesss_migrations_before_the_boards() {
    let test = fresh().await;
    migrated(&test);
    let (access, board) = (
        access_infrastructure::HISTORY,
        board_infrastructure::HISTORY,
    );

    let (last, first) = last_and_first(&test, access, board).await;
    test.remove().await.unwrap();

    assert!(last < first, "access's at {last}, the board's at {first}");
}

/// `migrate` runs the flow's migrations after the board's, bottom-up, since the flow's tables stand over the board's.
///
/// Scenario: `migrate` is run on an empty test database, with no organisation to make.
///
/// Expected behavior:
/// - it exits 0;
/// - each history holds its migrations, and every migration of the board's was installed before any of the flow's.
#[tokio::test]
async fn migrate_runs_the_flows_migrations_after_the_boards() {
    let test = fresh().await;
    migrated(&test);
    let (board, flow) = (board_infrastructure::HISTORY, flow_infrastructure::HISTORY);

    let (last, first) = last_and_first(&test, board, flow).await;
    test.remove().await.unwrap();

    assert!(last < first, "the board's at {last}, the flow's at {first}");
}

/// Returns when the last migration of the history `lower` was installed on `test`, and when the first of the history `upper` was, and fails the test where either holds none.
pub(crate) async fn last_and_first(test: &TestDatabase, lower: &str, upper: &str) -> (i64, i64) {
    let lower = test.installed(lower).await.unwrap();
    let upper = test.installed(upper).await.unwrap();
    let (Some(last), Some(first)) = (lower.iter().max(), upper.iter().min()) else {
        panic!("a history holds no migration: {lower:?}, {upper:?}");
    };
    (*last, *first)
}
