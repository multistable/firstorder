// SPDX-License-Identifier: Apache-2.0
//! A turn's read of its card, while its attempt is live. What a turn is told of its card is the board's to say, which knows a turn as a reader and no attempt of it; whether the attempt that asks is live is the flow's. The two meet here, and nowhere else.

use access_application::Store as Access;
use board_application::{Inbox, begin, read_judging, turn_card};
use flow_domain::NotLive;
use flow_ports::TurnHosts;
use wire::access::Turn;
use wire::board::{ActorId, TurnCard};
use wire::{Code, Open, Refusal};

use super::calls::TurnParts;
use super::check::{Hold, check};
use crate::failure::Failure;
use crate::pool::AttemptBearer;

/// The actor that a turn reads its card as: nobody's, since no actor is made for an agent, so that no card, comment or ask names it.
const NOBODY: ActorId = ActorId::of_bytes([0; 16]);

/// Why a turn is not told its card, where no store failed as the attempt was asked for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Untold {
    /// The attempt that asks is not live, whatever its card says.
    NotLive(NotLive),
    /// The board refused the read, or a store failed as the board read: the card holds what a newer program wrote, or does not read, or is not there. Or the turn is of a kind that this program does not know, so that nobody here says what it reads.
    Refused(Box<Refusal>),
}

/// Returns the card of the attempt that `bearer` is of, as [`TurnCalls::card`](super::TurnCalls::card) says.
///
/// # Errors
///
/// As it fails.
pub(super) async fn card<A, B, T, S>(
    parts: &TurnParts<A, B, T, S>,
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

/// Returns what the board tells the turn of the attempt that `bearer` is of, under the policy in force, whether or not the attempt is live; or the board's refusal.
///
/// # Errors
///
/// [`Failure::Board`] where the policy in force was not read.
async fn read<A, B, T, S>(
    parts: &TurnParts<A, B, T, S>,
    bearer: &AttemptBearer,
) -> Result<Result<TurnCard, Box<Refusal>>, Failure>
where
    A: Access<Unit = B::Unit>,
    B: Inbox,
{
    let (board, access) = (&parts.board, &parts.access);
    let kind = match &bearer.kind {
        Open::Known(kind) => *kind,
        Open::Unknown(_) => {
            let message = format!(
                "The turn is of the kind `{}`, which a newer program started, and this one does not know what a turn of it reads.",
                bearer.kind
            );
            return Ok(Err(Box::new(Refusal::new(Code::NewerCard, &message))));
        }
    };
    let judging = read_judging(board, access).await.map_err(Failure::Board)?;
    let turn = Turn {
        actor: NOBODY,
        kind,
        card: bearer.attempt.card,
        number: bearer.attempt.turn,
        // Said before it is known, since what is read is told only where the attempt is live.
        live: true,
    };
    Ok(turn_card(board, access, &judging, &parts.organisation, turn).await)
}
