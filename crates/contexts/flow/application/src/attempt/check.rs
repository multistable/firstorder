// SPDX-License-Identifier: Apache-2.0
//! The check that every request of a turn host passes once its token was judged: whether the attempt that the token is of is live still. A token lasts to its end whatever becomes of its attempt, so that only the store tells: of a report and an end in the unit that keeps them; of the read of a card after the card was read, in a unit that does nothing else, so that what is told was read while the attempt was live; and of a command that a turn sends in such a unit too, before the board reads anything for it.

use flow_domain::{KeptAttempt, NotLive, live};
use flow_ports::TurnHosts;

use crate::Failure;
use crate::pool::AttemptBearer;

/// How a unit holds the attempt that a request is for, from the check until it ends.
#[derive(Clone, Copy, Debug)]
pub(super) enum Hold {
    /// Shared with other units that only read it: for a unit that writes nothing.
    Shared,
    /// Alone, from the check on: for a unit that writes. Two units that shared it first, and then wrote on it, would each wait for the other.
    Alone,
}

/// Returns whether the attempt that `bearer` is of is live, as `unit` reads it, which holds it so, as `hold` says, until it ends: what the caller does next in the unit is done for an attempt that nothing has asked to go meanwhile. With it comes the attempt as the store keeps it, where it keeps one of its number. Whether the one that is not live is refused, and how, is each caller's to say.
///
/// # Errors
///
/// [`Failure::Flow`] where the flow's store fails; nothing of the unit is kept then.
pub(super) async fn check<T: TurnHosts>(
    hosts: &T,
    unit: T::Unit,
    bearer: &AttemptBearer,
    hold: Hold,
) -> Result<(T::Unit, Option<KeptAttempt>, Result<(), NotLive>), Failure> {
    let read = match hold {
        Hold::Shared => hosts.share_attempt(unit, bearer.attempt).await,
        Hold::Alone => hosts.lock_attempt(unit, bearer.attempt).await,
    };
    let (unit, kept) = read.map_err(Failure::Flow)?;
    let live = live(kept.as_ref());
    Ok((unit, kept, live))
}
