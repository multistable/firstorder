// SPDX-License-Identifier: Apache-2.0
//! The ranks of a unit's steps, which its transaction keeps in order: the order of locks that the port's `Store` states, with room left between the ranks for the locks of the other contexts that write in the unit, which come after the cards and before the time.

use wire::board::{ActorId, BoardId, CardId, CommandKey};

/// Keeping a policy, which comes before every lock. It has no key.
pub(crate) const POLICY: u16 = 0;
/// A command's key, the first of the locks: a step with no key, which only the first key of a unit takes, then the step of the key itself, its key as [`key`] writes it.
pub(crate) const KEY: u16 = 50;
/// A board's lock, its key the board's id.
pub(crate) const BOARD: u16 = 100;
/// A card's lock, its key the card's id as [`card`] writes it.
pub(crate) const CARD: u16 = 200;
/// Reading the unit's time, which comes after its locks. It has no key.
pub(crate) const TIME: u16 = 900;
/// The log's head, the last of the locks. It has no key.
pub(crate) const HEAD: u16 = 1000;
/// Keeping the receipt of the unit's key, which comes after every lock. It has no key.
pub(crate) const RECEIPT: u16 = 1100;

/// Returns the key of `board`'s lock: its id.
pub(crate) fn board(board: &BoardId) -> &[u8] {
    board.as_str().as_bytes()
}

/// Returns the key of `card`'s lock: its id, written as a UUID is, in lower-case hexadecimal at fixed places, so that two keys compare byte by byte as the two ids do.
pub(crate) fn card(card: CardId) -> Vec<u8> {
    card.to_string().into_bytes()
}

/// Returns the key of the step that a unit takes at a card's rank where it skipped `card`, whose lock another unit held: the card's own key and one byte more, so that it comes after the card's own step and before that of any card of a greater id, and the unit holds the card's own step only where it locked the card.
pub(crate) fn skipped(card: CardId) -> Vec<u8> {
    let mut key = self::card(card);
    key.push(0);
    key
}

/// Returns the key of the lock of `actor`'s `key` in the organisation `org`: the organisation's id, a space, the actor's id, a space and the key, none of which holds a space, so that two triples are never written alike, and one organisation's key never waits for another's of the same actor and key. The lock of the unit's own that Postgres keeps is named by its hash.
pub(crate) fn key(org: &str, actor: ActorId, key: &CommandKey) -> String {
    format!("{org} {actor} {key}")
}
