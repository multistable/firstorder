// SPDX-License-Identifier: Apache-2.0
//! The engine holds its lease: one call renews the engine's own where it still stands, or claims one where the last ran out.

use board_application::{Store, begin, finish};
use flow_domain::{Lease, LeaseNumber};

use crate::Failure;

/// Holds the engine's lease, in a unit of its own: renews the lease numbered `mine` where it still stands, as the last claimed and not run out by the unit's time; where it does not, or where the engine has none, claims one where the last ran out. The unit is kept either way.
///
/// Answers the lease that the engine now has, or none where another engine's lease stands.
///
/// # Errors
///
/// [`Failure::Board`] where the board's store fails to begin or finish the unit, and [`Failure::Flow`] where the flow's store fails to renew or claim; nothing of the unit is kept then, and a lease claimed in it is never given again.
pub async fn hold_lease<B, F>(
    board: &B,
    flow: &F,
    mine: Option<LeaseNumber>,
) -> Result<Option<Lease>, Failure>
where
    B: Store,
    F: flow_ports::Store<Unit = B::Unit>,
{
    let unit = begin(board).await.map_err(Failure::Board)?;
    let (unit, renewed) = match mine {
        Some(number) => {
            let (unit, until) = flow.renew(unit, number).await.map_err(Failure::Flow)?;
            (unit, until.map(|until| Lease { number, until }))
        }
        None => (unit, None),
    };
    let (unit, lease) = match renewed {
        Some(lease) => (unit, Some(lease)),
        None => flow.claim(unit).await.map_err(Failure::Flow)?,
    };
    finish(board, unit).await.map_err(Failure::Board)?;
    Ok(lease)
}
