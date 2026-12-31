// SPDX-License-Identifier: Apache-2.0
//! The cards that a door finds outside any unit: a card by its key, and the cards that hold a link to an address.

use board_ports::{Failure, Read, Store};
use wire::board::{CardId, CardKey};
use wire::policy::Board;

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
    let Some(board) = board(judging, key) else {
        return Ok(None);
    };
    store.read_numbered(&board.id, key.number()).await
}

/// Returns the board that `judging` states of the prefix of `key`, where it states one.
pub(crate) fn board<'a>(judging: &'a Judging, key: &CardKey) -> Option<&'a Board> {
    let mut boards = judging.boards.iter();
    boards.find(|board| &board.prefix == key.prefix())
}

/// Returns the cards that hold a link to the address `address`, each once, in the order of their ids, outside any unit. It reads only what a unit kept: a caller that writes on one of the cards locks it, and the lock's read is the truth; one that only brings a card's reading (of its pulls) forward, as the flow's engine does, locks that reading alone.
///
/// # Errors
///
/// The store's failure, as `Store::linked` says.
pub async fn linked<S: Store>(store: &S, address: &str) -> Result<Vec<CardId>, Failure> {
    store.linked(address).await
}
