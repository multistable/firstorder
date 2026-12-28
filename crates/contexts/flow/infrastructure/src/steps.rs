// SPDX-License-Identifier: Apache-2.0
//! The ranks of the flow's steps in a unit, which its transaction keeps in order beside the board's: the lock of a pool's row, that of a card's attempts, that of the organisation's row and the fleet's come after the cards' and before the unit's time, where the board's port states their places.

use flow_ports::Failure;
use pg::Transaction;

/// The lock of a pool's row, whose key is the pool's id.
pub(crate) const POOL: u16 = 720;

/// The lock of a card's attempts, whose key is the card's id.
pub(crate) const ATTEMPTS: u16 = 740;

/// The lock of the organisation's row. It has no key: the unit's organisation names it.
pub(crate) const ORGANISATION: u16 = 760;

/// The fleet's lock, taken by a claim, a renewal, a give-back and a fence. It has no key.
pub(crate) const FLEET: u16 = 800;

/// The fence: the check that the lease is the caller's, which `fence` passes right after the fleet's lock, and which every other call of a unit needs, but `make_place`, `lock_attempts` and the pools' side's. It has no key.
pub(crate) const FENCED: u16 = 801;

/// Answers whether `unit` is fenced, and [`Failure::Misused`] with `misused` where it is not.
pub(crate) fn fenced(unit: &Transaction, misused: &'static str) -> Result<(), Failure> {
    if unit.taken(FENCED, &[]) {
        return Ok(());
    }
    Err(Failure::Misused(misused))
}
