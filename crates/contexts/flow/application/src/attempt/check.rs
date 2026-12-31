// SPDX-License-Identifier: Apache-2.0
//! The check that every request of a turn host passes once its token was judged: whether the attempt that the token is of is live still. A token lasts to its end whatever becomes of its attempt, so that only the store tells, and only in the unit that acts.

use flow_domain::{NotLive, live};
use flow_ports::TurnHosts;

use crate::Failure;
use crate::pool::AttemptBearer;

/// Returns whether the attempt that `bearer` is of is live, as `unit` reads it, which holds it so until it ends: what the caller does next in the unit is done for an attempt that nothing has asked to go meanwhile. Whether the one that is not is refused, and how, is each caller's to say.
///
/// # Errors
///
/// [`Failure::Flow`] where the flow's store fails; nothing of the unit is kept then.
pub(super) async fn check<T: TurnHosts>(
    hosts: &T,
    unit: T::Unit,
    bearer: &AttemptBearer,
) -> Result<(T::Unit, Result<(), NotLive>), Failure> {
    let (unit, kept) = hosts
        .share_attempt(unit, bearer.attempt)
        .await
        .map_err(Failure::Flow)?;
    Ok((unit, live(kept.as_ref())))
}
