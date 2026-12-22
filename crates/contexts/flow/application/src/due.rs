// SPDX-License-Identifier: Apache-2.0
//! The cards that are due now, by the store's time.

use std::num::NonZeroU16;

use board_application::{Store, begin, finish, now};
use wire::board::CardId;

use crate::Failure;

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
    let unit = begin(board).await.map_err(Failure::Board)?;
    let (unit, at) = now(board, unit).await.map_err(Failure::Board)?;
    finish(board, unit).await.map_err(Failure::Board)?;
    flow.due(at, limit).await.map_err(Failure::Flow)
}
