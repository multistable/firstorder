// SPDX-License-Identifier: Apache-2.0
//! The end of an attempt, as its turn host says it: kept in the organisation's inbox, once and as it is told, for the engine to take. What is held here is that the attempt is the token's own and that a pool claimed it. What it had spent and the line that its session read through the engine holds as it takes it, where the card is locked, which nothing here waits for.

use board_application::{Arrival, Inbox, begin, finish, keep_arrivals};
use flow_domain::NotLive;
use flow_ports::TurnHosts;
use wire::Open;
use wire::flow::{Acknowledged, AttemptArrival, AttemptRef, EndCall, EndedArrival};

use super::calls::TurnParts;
use super::check::{Hold, check};
use crate::failure::Failure;
use crate::pool::AttemptBearer;

/// Takes `call`, the end of the attempt that `bearer` is of, as [`TurnCalls::end`](super::TurnCalls::end) says.
///
/// # Errors
///
/// As it fails.
pub(super) async fn end<A, B, P, T, S>(
    parts: &TurnParts<A, B, P, T, S>,
    bearer: &AttemptBearer,
    call: &EndCall,
) -> Result<Acknowledged, Failure>
where
    B: Inbox,
    T: TurnHosts<Unit = B::Unit>,
{
    let board = &parts.board;
    let AttemptRef {
        card,
        turn,
        attempt,
    } = bearer.attempt;
    let unit = begin(board).await.map_err(Failure::Board)?;
    let (unit, _, live) = check(&parts.hosts, unit, bearer, Hold::Alone).await?;
    if live == Err(NotLive::Gone) {
        // An end that is sent again finds its attempt so once the engine took the first.
        return Ok(Acknowledged::default());
    }
    let told = AttemptArrival::Ended(EndedArrival {
        card,
        turn,
        attempt,
        how: Open::Known(call.how.into()),
        spend: call.spend.clone(),
        read_through: call.read_through,
    });
    let unit = keep_arrivals(board, unit, &[Arrival::of_attempt(told, None)]).await;
    let unit = unit.map_err(Failure::Board)?;
    finish(board, unit).await.map_err(Failure::Board)?;
    Ok(Acknowledged::default())
}
