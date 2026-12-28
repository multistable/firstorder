// SPDX-License-Identifier: Apache-2.0
//! The ranks of a unit's steps, which its transaction keeps in order: the order of locks that the port's `Store` states, with room left between the ranks for the locks of the other contexts that write in the unit, which come after the cards and before the time.

use board_ports::ArrivalNumber;
use wire::board::{ActorId, BoardId, CardId, CommandKey};

/// The lock of the organisation's policy, the first of the locks, under which a unit keeps a policy and what is kept of its objects. It has no key.
pub(crate) const POLICY: u16 = 0;
/// A command's key, which comes after the policy's lock and before the locks below: a step with no key, which only the first key of a unit takes, then the step of the key itself, its key as [`key`] writes it.
pub(crate) const KEY: u16 = 50;
/// A board's lock, its key the board's id.
pub(crate) const BOARD: u16 = 100;
/// A card's lock, its key the card's id as [`card`] writes it.
pub(crate) const CARD: u16 = 200;
/// Reading the unit's time, which comes after the locks above and before those below. It has no key.
pub(crate) const TIME: u16 = 900;
/// The organisation's newest arrival, which a unit that keeps arrivals locks. It has no key.
pub(crate) const ARRIVALS: u16 = 950;
/// An arrival that the unit takes, its key the arrival's number as [`arrival`] writes it: a unit that keeps an arrival of the same key waits for it, holding the newest arrival's lock, so it comes after that one.
pub(crate) const TAKEN: u16 = 960;
/// The log's head, the last of the locks. It has no key.
pub(crate) const HEAD: u16 = 1000;
/// Keeping the receipt of the unit's key, which comes after every lock. It has no key.
pub(crate) const RECEIPT: u16 = 1100;

/// Returns the name of the lock of the policy of the organisation `org`: the organisation's id and the word `policy`, which no name of a command's key is, since an actor's id stands there in one. The lock of the unit's own that Postgres keeps is named by its hash.
pub(crate) fn policy(org: &str) -> String {
    format!("{org} policy")
}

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

/// Returns the key of the step that takes the arrival numbered `number`: the number's eight bytes, the greatest first, so that two keys compare as the two numbers do.
pub(crate) fn arrival(number: ArrivalNumber) -> [u8; 8] {
    number.get().get().to_be_bytes()
}

/// Returns the key of the lock of `actor`'s `key` in the organisation `org`: the organisation's id, a space, the actor's id, a space and the key, none of which holds a space, so that two triples are never written alike, and one organisation's key never waits for another's of the same actor and key. The lock of the unit's own that Postgres keeps is named by its hash.
pub(crate) fn key(org: &str, actor: ActorId, key: &CommandKey) -> String {
    format!("{org} {actor} {key}")
}
