// SPDX-License-Identifier: Apache-2.0
//! The engine looks in an organisation for the offers (of an attempt) that no engine signed, and makes the card of each due, so that it signs the offer as it advances the card.
//!
//! An engine of a release before the signature leaves its offers so, each card due at no time, for as long as it has the lease, whatever the migrations wrote meanwhile. So an engine looks under each lease that it claims, and nothing else has to bring it to those cards.

use board_application::{Store, begin, finish, now};
use flow_domain::LeaseNumber;
use flow_ports::{Attempts, Failure as Flow};

use crate::Failure;

/// What a look for the offers (of an attempt) that no engine signed did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Looking {
    /// The card of each such offer of the organisation is due by now: none, where it has no such offer.
    Looked,
    /// The lease is no longer the engine's: a later one was claimed. Nothing of the unit was kept.
    Superseded,
}

/// Looks, for the engine whose lease is numbered `lease`, for the organisation's offers (of an attempt) that no pool claimed and that have no signature, and makes the card of each due at the unit's time, where it is due at no earlier time, in one unit fenced for that lease. The unit reads them before it is fenced, and one that finds none is not fenced at all: it keeps nothing, and waits for no engine.
///
/// One look under a lease finds every such offer that an engine of an earlier lease left: each unit that keeps an offer is fenced for its engine's lease, so it was kept before this one was claimed, or never is.
///
/// # Errors
///
/// [`Failure::Board`] where the board's store fails to begin or finish the unit or to read its time; [`Failure::Flow`] where the flow's store fails, but for a later lease, which answers [`Looking::Superseded`]. Nothing of the unit is kept then, but where the connection went while the unit finished, which leaves it unknown whether the unit was kept, as [`Store::finish`] says.
pub async fn make_unsigned_due<B, F, T>(
    board: &B,
    flow: &F,
    attempts: &T,
    lease: LeaseNumber,
) -> Result<Looking, Failure>
where
    B: Store,
    F: flow_ports::Store<Unit = B::Unit>,
    T: Attempts<Unit = B::Unit>,
{
    let unit = begin(board).await.map_err(Failure::Board)?;
    let (unit, cards) = attempts.unsigned(unit).await.map_err(Failure::Flow)?;
    if cards.is_empty() {
        finish(board, unit).await.map_err(Failure::Board)?;
        return Ok(Looking::Looked);
    }
    let unit = match flow.fence(unit, lease).await {
        Ok(unit) => unit,
        Err(Flow::Superseded) => return Ok(Looking::Superseded),
        Err(failure) => return Err(Failure::Flow(failure)),
    };
    let (unit, at) = now(board, unit).await.map_err(Failure::Board)?;
    let unit = flow.make_due(unit, &cards, at).await;
    let unit = unit.map_err(Failure::Flow)?;
    finish(board, unit).await.map_err(Failure::Board)?;
    Ok(Looking::Looked)
}
