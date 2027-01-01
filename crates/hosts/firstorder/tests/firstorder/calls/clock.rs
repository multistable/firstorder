// SPDX-License-Identifier: Apache-2.0
//! The time by which the program judges what an issuer signed, for a test that has a stand-in sign.

use access_application::SignIns as _;
use board_ports::Store as _;
use jiff::Timestamp;
use pg::Bound;

/// Returns the time of the store that `bound` reaches, as a token writes it.
pub(crate) async fn now(bound: &Bound) -> i64 {
    let board = board_infrastructure::PostgresStore::new(bound.clone());
    let access = access_infrastructure::PostgresStore::new(bound.clone());
    let (_, now) = access.now(board.begin().await.unwrap()).await.unwrap();
    Timestamp::from(now).as_second()
}
