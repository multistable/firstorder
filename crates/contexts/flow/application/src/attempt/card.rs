// SPDX-License-Identifier: Apache-2.0
//! A turn's read of its card, while its attempt is live. What a turn is told of its card is the board's to say, which knows a turn as a reader and no attempt of it; whether the attempt that asks is live is the flow's. The two meet here, and nowhere else.

use access_application::Store as Access;
use board_application::{Inbox, begin, turn_card};
use flow_domain::NotLive;
use flow_ports::TurnHosts;
use wire::Refusal;
use wire::board::TurnCard;

use super::caller::caller;
use super::calls::TurnParts;
use super::check::{Hold, check};
use crate::failure::Failure;
use crate::pool::AttemptBearer;

/// Why a turn is not told its card, or what its command wrote, where no store failed before the board was asked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Untold {
    /// The attempt that asks is not live, whatever its card says and whatever it sends.
    NotLive(NotLive),
    /// The board refused the read or the command, or a store failed as the board did it. Or the turn is of a kind that this program does not know, so that nobody here says what it reads and sends.
    Refused(Box<Refusal>),
}

/// Returns the card of the attempt that `bearer` is of, as [`TurnCalls::card`](super::TurnCalls::card) says.
///
/// # Errors
///
/// As it fails.
pub(super) async fn card<A, B, P, T, S>(
    parts: &TurnParts<A, B, P, T, S>,
    bearer: &AttemptBearer,
) -> Result<Result<TurnCard, Untold>, Failure>
where
    A: Access<Unit = B::Unit>,
    B: Inbox,
    T: TurnHosts<Unit = B::Unit>,
{
    // The card is read first, and the attempt asked for after it: what is told was read while the
    // attempt was live, and no unit is open while the board opens those that it reads by.
    let read = read(parts, bearer).await;
    let unit = begin(&parts.board).await.map_err(Failure::Board)?;
    // The unit wrote nothing, and is dropped.
    let (_, _, live) = check(&parts.hosts, unit, bearer, Hold::Shared).await?;
    match live {
        Err(why) => Ok(Err(Untold::NotLive(why))),
        Ok(()) => Ok(read?.map_err(Untold::Refused)),
    }
}

/// Returns what the board tells the turn of the attempt that `bearer` is of, under the policy in force, whether or not the attempt is live, which is known once the card was read; or the board's refusal.
///
/// # Errors
///
/// As [`caller`] fails.
async fn read<A, B, P, T, S>(
    parts: &TurnParts<A, B, P, T, S>,
    bearer: &AttemptBearer,
) -> Result<Result<TurnCard, Box<Refusal>>, Failure>
where
    A: Access<Unit = B::Unit>,
    B: Inbox,
{
    let (turn, judging) = match caller(parts, bearer).await? {
        Ok(caller) => caller,
        Err(refusal) => return Ok(Err(refusal)),
    };
    let (board, access) = (&parts.board, &parts.access);
    Ok(turn_card(board, access, &judging, &parts.organisation, turn).await)
}
