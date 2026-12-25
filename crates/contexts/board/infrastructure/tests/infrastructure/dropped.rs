// SPDX-License-Identifier: Apache-2.0
//! What only Postgres shows of a database dropped since the store opened it: it reads as a connection gone.

use board_ports::{Failure, Store};
use firstorder_board_infrastructure::testing::Empty;

/// A database dropped since the store opened it reads as a connection gone.
///
/// Scenario: the store's database is dropped, and a unit then begins.
///
/// Expected behavior:
/// - the unit is `Lost`.
#[tokio::test]
async fn a_database_dropped_since_the_store_opened_is_lost() {
    let empty = Empty::create().await.unwrap();
    let store = empty.store();
    empty.remove().await.unwrap();

    let begun = store.begin().await.err();

    assert_eq!(begun, Some(Failure::Lost));
}
