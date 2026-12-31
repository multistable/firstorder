// SPDX-License-Identifier: Apache-2.0
//! The engine holds its lease: one call renews the engine's own where it still stands, or claims one where the last ran out; one renews it alone, for a beat that runs long; and one gives it back, for an engine that stops.

use flow_domain::{Lease, LeaseNumber};
use flow_ports::Cell;

use crate::Failure;

/// Holds the engine's lease, by the cell's side of the flow's store: renews `mine`, the number of the engine's lease with how many of its beats have failed, one after another, where the lease still stands, as the last claimed and not run out by the renewal's time; where it does not, or where the engine has none, claims one where the last ran out. The renewal keeps the count of the failed beats as it is given, and the claim begins it at 0. The renewal and the claim are each a unit of its own, bound to no organisation, and a renewal that is kept is followed by one more, which writes since when the oldest work of the cell is due, as [`Cell::renew`] says.
///
/// Answers the lease that the engine now has, or none where another engine's lease stands.
///
/// # Errors
///
/// [`Failure::Flow`] where the flow's store fails to renew or to claim. The engine holds no more by that answer than it did before the call. The renewal may have been kept all the same, as [`Cell::renew`] says, so that an engine that keeps its number renews the same lease at its next try. Where the connection went while the claim finished, it is unknown whether it was kept, as [`Cell::claim`] says: a lease claimed so stands until it runs out, with no engine that knows its number.
pub async fn hold_lease<F: Cell>(
    flow: &F,
    mine: Option<(LeaseNumber, u32)>,
) -> Result<Option<Lease>, Failure> {
    if let Some((number, failed_beats)) = mine
        && let Some(lease) = renew_lease(flow, number, failed_beats).await?
    {
        return Ok(Some(lease));
    }
    flow.claim().await.map_err(Failure::Flow)
}

/// Renews the engine's lease numbered `number`, by the cell's side of the flow's store, in a unit of its own bound to no organisation, and one more after it as [`hold_lease`] says, keeps beside it `failed_beats`, how many of the engine's beats have failed, one after another, and claims none where it no longer stands: a beat that runs long renews by it, since what it took up it took up for the lease that it has.
///
/// Answers the lease as renewed, or none where it ran out by the renewal's time, or where another engine claimed a later one; the count is then kept nowhere.
///
/// # Errors
///
/// [`Failure::Flow`] where the flow's store fails to renew. The engine holds no more by that answer than it did before the call. The renewal may have been kept all the same, as [`Cell::renew`] says.
pub async fn renew_lease<F: Cell>(
    flow: &F,
    number: LeaseNumber,
    failed_beats: u32,
) -> Result<Option<Lease>, Failure> {
    let renewed = flow.renew(number, failed_beats).await;
    let renewed = renewed.map_err(Failure::Flow)?;
    Ok(renewed.map(|until| Lease { number, until }))
}

/// Gives back the engine's lease numbered `number`, by the cell's side of the flow's store, in a unit of its own bound to no organisation, so that another engine claims one without waiting for its end: an engine that stops gives its lease back so, and acts no more by it. It changes nothing where the lease ran out by the unit's time, or where another engine claimed a later one.
///
/// # Errors
///
/// [`Failure::Flow`] where the flow's store fails to give it back. The lease then stands until it runs out; where the connection went while the unit finished, it is unknown whether it was given back, as [`Cell::give_back`] says.
pub async fn give_back_lease<F: Cell>(flow: &F, number: LeaseNumber) -> Result<(), Failure> {
    flow.give_back(number).await.map_err(Failure::Flow)
}
