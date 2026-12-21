// SPDX-License-Identifier: Apache-2.0
//! The ranks of the flow's steps in a unit, which its transaction keeps in order beside the board's: the fleet's lock comes after the cards', at 200 in the board's store, and before the time, at 900, as the board's port leaves room for the contexts above.

use flow_ports::Failure;
use pg::Transaction;

/// The fleet's lock, taken by a take, a renewal and a hold. It has no key.
pub(crate) const FLEET: u16 = 800;

/// The check that the lease is the caller's, which a hold passes right after the fleet's lock, and which every other call of a unit needs. It has no key.
pub(crate) const HELD: u16 = 801;

/// Answers whether `unit` holds the lease, and [`Failure::Misused`] with `misused` where it does not.
pub(crate) fn held(unit: &Transaction, misused: &'static str) -> Result<(), Failure> {
    if unit.taken(HELD, &[]) {
        return Ok(());
    }
    Err(Failure::Misused(misused))
}
