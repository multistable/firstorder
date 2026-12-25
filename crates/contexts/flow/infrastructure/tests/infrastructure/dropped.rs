// SPDX-License-Identifier: Apache-2.0
//! What only Postgres shows of a database dropped since the store opened it: it reads as a connection gone.

use std::num::NonZeroU16;

use flow_ports::suite::{Stores, at};
use flow_ports::{Failure, Store};

use crate::empty::Empty;

/// A database dropped since the store opened it reads as a connection gone, as the board's store and access's read it.
///
/// Scenario: the store's database is dropped, and the cards due are then read, outside any unit.
///
/// Expected behavior:
/// - the read is `Lost`.
#[tokio::test]
async fn a_database_dropped_since_the_flows_store_opened_is_lost() {
    let empty = Empty::create().await.unwrap();
    let store = empty.store();
    empty.remove().await.unwrap();

    let read = store.due(at(0, 0), NonZeroU16::MIN).await.err();

    assert_eq!(read, Some(Failure::Lost));
}
