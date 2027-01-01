// SPDX-License-Identifier: Apache-2.0
//! The ranks of the flow's steps in a unit, which its transaction keeps in order beside the board's: the lock of an effect, that of a pool's row, that of the attempts that a pool claimed, that of a card's attempts, or of one of them shared or alone, that of the organisation's row and the fleet's come after the cards' and before the unit's time, where the board's port states their places.

use flow_ports::Failure;
use pg::Transaction;

/// The lock of an effect (an act owed outside), whose key is the id of who owes it, a card or a consent, and then its kind's number.
pub(crate) const EFFECTS: u16 = 710;

/// The lock of a pool's row, whose key is the pool's id.
pub(crate) const POOL: u16 = 720;

/// The lock of the attempts that a pool claimed, and of the offers (of an attempt) that it is to claim, whose key is the pool's id.
pub(crate) const CLAIMS: u16 = 730;

/// The lock of a card's attempts, whose key is the card's id; and that of one attempt, whose key is the card's id, then the turn and the attempt's number, and says whether the unit takes the attempt alone, by a last byte, or shares it.
pub(crate) const ATTEMPTS: u16 = 740;

/// The lock of the organisation's row, which the unit's organisation names. Its key says whether the unit takes it alone, by none, or shares it.
pub(crate) const ORGANISATION: u16 = 760;

/// The fleet's lock, taken by a claim, a renewal, a give-back and a fence. It has no key.
pub(crate) const FLEET: u16 = 800;

/// The fence: the check that the lease is the caller's, which `fence` passes right after the fleet's lock, and which every other call of a unit needs, but `make_place`, `taken`, `lock_attempts`, `offer_to`, `offer_of`, `unsigned`, `pause_line`, the pools' side's, the turn hosts' side's and the effects' side's. It has no key.
pub(crate) const FENCED: u16 = 801;

/// Answers whether `unit` is fenced, and [`Failure::Misused`] with `misused` where it is not.
pub(crate) fn fenced(unit: &Transaction, misused: &'static str) -> Result<(), Failure> {
    if unit.taken(FENCED, &[]) {
        return Ok(());
    }
    Err(Failure::Misused(misused))
}
