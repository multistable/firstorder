// SPDX-License-Identifier: Apache-2.0
//! The engine holds its lease: one call renews the engine's own where it still stands, or claims one where the last ran out.

use flow_domain::{Lease, LeaseNumber};
use flow_ports::Cell;

use crate::Failure;

/// Holds the engine's lease, by the cell's side of the flow's store: renews the lease numbered `mine` where it still stands, as the last claimed and not run out by the renewal's time; where it does not, or where the engine has none, claims one where the last ran out. The renewal and the claim are each a unit of its own, bound to no organisation.
///
/// Answers the lease that the engine now has, or none where another engine's lease stands.
///
/// # Errors
///
/// [`Failure::Flow`] where the flow's store fails to renew or to claim. The engine holds no more by that answer than it did before the call. Where the connection went while the unit finished, it is unknown whether the renewal or the claim was kept, as [`Cell::renew`] and [`Cell::claim`] say: a lease claimed so stands until it runs out, with no engine that knows its number.
pub async fn hold_lease<F: Cell>(
    flow: &F,
    mine: Option<LeaseNumber>,
) -> Result<Option<Lease>, Failure> {
    if let Some(number) = mine {
        let renewed = flow.renew(number).await.map_err(Failure::Flow)?;
        if let Some(until) = renewed {
            return Ok(Some(Lease { number, until }));
        }
    }
    flow.claim().await.map_err(Failure::Flow)
}
