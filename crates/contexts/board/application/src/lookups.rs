// SPDX-License-Identifier: Apache-2.0
//! The cards that a door finds outside any unit: a card by its key.

use board_ports::{Failure, Read, Store};
use wire::board::CardKey;

use crate::judging::Judging;

/// Returns the card that `key` names: its board by the key's prefix under `judging`, then that board's card of the key's number, folded from its lines, outside any unit. None where the policy states no board of that prefix, or the board holds no card of that number. It reads only what a unit kept: a caller that acts on the card locks it, and the lock's read is the truth.
///
/// # Errors
///
/// The store's failure, as `Store::read_numbered` says.
pub async fn card<S: Store>(
    store: &S,
    judging: &Judging,
    key: &CardKey,
) -> Result<Option<Read>, Failure> {
    let Some(board) = judging
        .boards
        .iter()
        .find(|board| &board.prefix == key.prefix())
    else {
        return Ok(None);
    };
    store.read_numbered(&board.id, key.number()).await
}
