// SPDX-License-Identifier: Apache-2.0
//! A turn's attempt offered (of an attempt), and stopped. Each writes in a unit of the board's store that its caller began, in which the caller locked the card, then the card's attempts, and then fenced the unit for the engine's lease, and gives it back open, so that what its caller writes beside it is kept or lost with it. What a turn host asks for the attempt that it runs, answered whole, is in `calls`, over the read of the turn's card, in `card`, a command that the turn sends, in `acting`, the turn as a caller, by whom both are judged, in `caller`, what is done with a report, in `report`, and with the attempt's end, in `end`; whether the attempt is live still, which a report and an end ask in the unit that keeps them, the read of the card once the card was read, and a command before the board is sent it, in `check`; and an answer as it is written, with no hidden text, in `unhidden`.

mod acting;
mod caller;
mod calls;
mod card;
mod check;
mod end;
mod report;
mod unhidden;

use board_application::{Store, now};
use flow_domain::{Afterwards, KeptAttempt, Queued};
use flow_ports::Attempts;
use wire::Time;
use wire::flow::WorkOrder;

use crate::Failure;

pub use acting::Acting;
pub use calls::{TurnCalls, TurnParts};
pub use card::Untold;
pub use unhidden::Unhidden;

/// What [`offer`] did, with its unit, `U`, where it wrote in it: with no unit, nothing of the unit is kept, what its caller wrote in it among it.
#[derive(Debug)]
pub enum Offering<U> {
    /// The attempt is offered, once the unit is kept.
    Offered(U),
    /// An attempt of that turn stands, offered, claimed or leaving, which stays as it was: the next is offered only once it is there no more.
    Stands,
}

/// What [`stop`] made of an attempt, with its unit, `U`.
#[derive(Debug)]
pub enum AfterStop<U> {
    /// No pool had claimed the attempt: it is withdrawn (of an offer), once the unit is kept, and nothing of it is left. Nothing ran, so the caller ends its turn from this answer: no call of a pool will say that it is gone.
    Withdrawn(U),
    /// A pool claimed the attempt, which is asked to go since this time, once the unit is kept, and stands until it is known to be gone.
    Leaving(U, Time),
}

/// Offers the attempt that `order` names, with `order` as what its claim is to hand and `queued` as what it is ordered by until then, in `unit`, at the unit's time. It writes no line of the log.
///
/// # Errors
///
/// [`Failure::Flow`] where the flow's store fails, as where the unit has not locked the card's attempts or is not fenced; [`Failure::Board`] where the board's fails to read the unit's time. Nothing of the unit is kept then.
pub async fn offer<B: Store, A: Attempts<Unit = B::Unit>>(
    board: &B,
    attempts: &A,
    unit: B::Unit,
    order: &WorkOrder,
    queued: Queued,
) -> Result<Offering<B::Unit>, Failure> {
    let (unit, at) = now(board, unit).await.map_err(Failure::Board)?;
    let offered = attempts
        .keep_offer(unit, order, at, queued)
        .await
        .map_err(Failure::Flow)?;
    Ok(offered.map_or(Offering::Stands, Offering::Offered))
}

/// Stops `kept`, an attempt that `unit` locked and read, in that unit: an offer (of an attempt) that no pool claimed is withdrawn, and a claimed attempt is asked to go since the unit's time. One stopped before stays stopped since then. It writes no line of the log.
///
/// # Errors
///
/// [`Failure::Flow`] where the flow's store fails, as where the unit has not locked the card's attempts or is not fenced; [`Failure::Board`] where the board's fails to read the unit's time. Nothing of the unit is kept then.
pub async fn stop<B: Store, A: Attempts<Unit = B::Unit>>(
    board: &B,
    attempts: &A,
    unit: B::Unit,
    kept: &KeptAttempt,
) -> Result<AfterStop<B::Unit>, Failure> {
    let (card, turn) = (kept.attempt.card, kept.attempt.turn);
    if kept.is.stopped() == Afterwards::Withdrawn {
        let unit = attempts
            .remove_offer(unit, card, turn)
            .await
            .map_err(Failure::Flow)?;
        return Ok(AfterStop::Withdrawn(unit));
    }
    if let Some(since) = kept.stopped {
        return Ok(AfterStop::Leaving(unit, since));
    }
    let (unit, since) = now(board, unit).await.map_err(Failure::Board)?;
    let unit = attempts
        .keep_stopped(unit, card, turn, since)
        .await
        .map_err(Failure::Flow)?;
    Ok(AfterStop::Leaving(unit, since))
}
