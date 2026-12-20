// SPDX-License-Identifier: Apache-2.0
//! The ranks of a unit's steps, which its transaction keeps in order: the order of locks that the port's `Store` states, with room left between the ranks for the locks of the contexts above, which come after the cards and before the time.

use wire::board::{BoardId, CardId};

/// Keeping a policy, which comes before every lock. It has no key.
pub(crate) const POLICY: u16 = 0;
/// A board's lock, its key the board's id.
pub(crate) const BOARD: u16 = 100;
/// A card's lock, its key the card's id as [`card`] writes it.
pub(crate) const CARD: u16 = 200;
/// Reading the unit's time, which comes after its locks. It has no key.
pub(crate) const TIME: u16 = 900;
/// The log's head, the last of the locks. It has no key.
pub(crate) const HEAD: u16 = 1000;

/// Returns the key of `board`'s lock: its id.
pub(crate) fn board(board: &BoardId) -> &[u8] {
    board.as_str().as_bytes()
}

/// Returns the key of `card`'s lock: its id, written as a UUID is, in lower-case hexadecimal at fixed places, so that two keys compare byte by byte as the two ids do.
pub(crate) fn card(card: CardId) -> Vec<u8> {
    card.to_string().into_bytes()
}
