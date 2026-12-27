// SPDX-License-Identifier: Apache-2.0
//! The ranks of the flow's steps in a unit, which its transaction keeps in order beside the board's: the fleet's lock comes after the cards' and before the unit's time, where the board's port states its place.

use flow_ports::Failure;
use pg::Transaction;

/// The fleet's lock, taken by a claim, a renewal and a fence. It has no key.
pub(crate) const FLEET: u16 = 800;

/// The fence: the check that the lease is the caller's, which `fence` passes right after the fleet's lock, and which every other call of a unit but `make_place` needs. It has no key.
pub(crate) const FENCED: u16 = 801;

/// Answers whether `unit` is fenced, and [`Failure::Misused`] with `misused` where it is not.
pub(crate) fn fenced(unit: &Transaction, misused: &'static str) -> Result<(), Failure> {
    if unit.taken(FENCED, &[]) {
        return Ok(());
    }
    Err(Failure::Misused(misused))
}
