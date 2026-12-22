// SPDX-License-Identifier: Apache-2.0
//! What only Postgres shows of a database dropped since the store opened it: it reads as a connection gone.

use std::num::NonZeroU16;

use flow_ports::suite::{Stores, at};
use flow_ports::{Failure, Store};

use crate::fresh::Fresh;

/// A database dropped since the store opened it reads as a connection gone, as the board's store and access's read it.
///
/// Scenario: the store's database is dropped, and the cards due are then read, outside any unit.
///
/// Expected behavior:
/// - the read is `Lost`.
#[tokio::test]
async fn a_database_dropped_since_the_flows_store_opened_is_lost() {
    let fresh = Fresh::create().await;
    let store = fresh.store();
    fresh.remove().await;

    let read = store.due(at(0, 0), NonZeroU16::MIN).await.err();

    assert_eq!(read, Some(Failure::Lost));
}
