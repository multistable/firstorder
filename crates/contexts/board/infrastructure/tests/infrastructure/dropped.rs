// SPDX-License-Identifier: Apache-2.0
//! What only Postgres shows of a database dropped since the store opened it: it reads as a connection gone.

use board_ports::suite::Stores;
use board_ports::{Failure, Store};

use crate::fresh::Fresh;

/// A database dropped since the store opened it reads as a connection gone.
///
/// Scenario: the store's database is dropped, and a unit then begins.
///
/// Expected behavior:
/// - the unit is `Lost`.
#[tokio::test]
async fn a_database_dropped_since_the_store_opened_is_lost() {
    let fresh = Fresh::create().await;
    let store = fresh.store();
    fresh.remove().await;

    let begun = store.begin().await.err();

    assert_eq!(begun, Some(Failure::Lost));
}
