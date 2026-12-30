// SPDX-License-Identifier: Apache-2.0
//! The cards, and the effects, that are due now, by the store's time.

use std::num::NonZeroU16;

use board_application::{Store, begin, finish, now};
use flow_domain::KeptEffect;
use flow_ports::Effects;
use wire::Time;
use wire::board::CardId;

use crate::{EngineParts, Failure};

/// Returns at most `limit` of the cards that are due by the store's time now, the earliest due first: the time is read in a unit of its own, which keeps nothing, and the cards outside any unit.
///
/// # Errors
///
/// [`Failure::Board`] where the board's store fails to begin or finish the unit or to read its time, and [`Failure::Flow`] where the flow's store fails to read the cards.
pub async fn cards_due<B, F>(board: &B, flow: &F, limit: NonZeroU16) -> Result<Vec<CardId>, Failure>
where
    B: Store,
    F: flow_ports::Store<Unit = B::Unit>,
{
    let at = time(board).await?;
    flow.due(at, limit).await.map_err(Failure::Flow)
}

/// Returns at most `limit` of the effects of the organisation of `parts` whose next try may begin by the store's time now, the earliest first, or none where the forge rests until `rest` and that is after now, since every effect asks it. The time is read as [`cards_due`] reads it, and the effects outside any unit.
///
/// # Errors
///
/// [`Failure::Board`] where the board's store fails to begin or finish the unit or to read its time, and [`Failure::Flow`] where the flow's store fails to read the effects.
pub async fn effects_due<B, F, T, E, A, S>(
    parts: &EngineParts<B, F, T, E, A, S>,
    limit: NonZeroU16,
    rest: Option<Time>,
) -> Result<Vec<KeptEffect>, Failure>
where
    B: Store,
    E: Effects<Unit = B::Unit>,
{
    let at = time(&parts.board).await?;
    if rest.is_some_and(|ends| at < ends) {
        return Ok(Vec::new());
    }
    let due = parts.effects.due_effects(at, limit).await;
    due.map_err(Failure::Flow)
}

/// Returns the store's time now, read in a unit of its own, which keeps nothing.
///
/// # Errors
///
/// [`Failure::Board`] where the store fails.
async fn time<B: Store>(board: &B) -> Result<Time, Failure> {
    let unit = begin(board).await.map_err(Failure::Board)?;
    let (unit, at) = now(board, unit).await.map_err(Failure::Board)?;
    finish(board, unit).await.map_err(Failure::Board)?;
    Ok(at)
}
