// SPDX-License-Identifier: Apache-2.0
//! The engine takes what arrived for an attempt: the next arrival of an organisation's inbox, in one unit with the line that it owes the card's log.

use board_application::{
    Act, ArrivalKind, ArrivalNumber, Inbox, KeptArrival, TurnLine, access, act, begin, finish,
    lines, next_arrival, now, read_judging, still_in_force, take_arrival,
};
use flow_domain::{LeaseNumber, Run, claim_line, fold};
use flow_ports::{Failure as Flow, Taken};
use wire::Open;
use wire::board::{ActorId, CardId};
use wire::flow::{AttemptClaimed, ClaimedArrival};

use super::{Locked, free, locked, unwritten};
use crate::Failure;

/// What one taking did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Taking {
    /// The inbox holds no arrival that is not taken.
    Nothing,
    /// The arrival of this number was taken, and what it owes the card's log is written, or it owes nothing.
    Taken(Taken),
    /// The next arrival, of this number, is of a kind that this program does not take: one that it does not know, or an attempt that is gone or given back, whose lines nothing writes yet. It is not taken, and every later one of the organisation waits behind it.
    Unknown(Taken),
    /// Another unit holds the lock of the next arrival's card, for which the engine does not wait. Nothing was kept, and the arrival waits for a later look.
    PassedOver(CardId),
    /// The card of the next arrival, of this number, holds a line that a newer program wrote, so this program cannot read what the arrival owes it. It is not taken, and every later one of the organisation waits behind it, as behind one that is [`Taking::Unknown`].
    Newer(Taken),
    /// The lease is no longer the engine's: a later one was claimed. Nothing of the unit was kept.
    Superseded,
    /// A policy was kept after the taking read the one in force. Nothing was kept, and the arrival waits for a later look.
    Overtaken,
}

/// Takes the next arrival of the organisation's inbox, past the last that the engine took, for the engine whose lease is numbered `lease`, as the platform's actor `platform`. In one unit, fenced for that lease, it locks the arrival's card, writes the line that the arrival owes the card's log, where it owes one, marks the arrival taken, and moves on what the engine has taken: all of it is kept, or none. A claim writes its line once.
///
/// An arrival that is not taken, for whatever reason, is the next at the next look: none is skipped.
///
/// # Errors
///
/// [`Failure::Board`] where the board's store fails, or access's as the board's store words the same case, or where the arrival's body does not read; [`Failure::HeadBusy`] where another unit holds the head of the organisation's log for longer than the lock is waited for; [`Failure::Flow`] where the flow's store fails, but for a later lease, which answers [`Taking::Superseded`]; [`Failure::NoSuchCard`] where the board holds no card that the arrival names; and [`Failure::Refused`] where the policy in force states no board of the card's. Nothing of the unit is kept then, but where the connection went while the unit finished, which leaves it unknown whether the unit was kept.
pub async fn take_once<B, F, A>(
    board: &B,
    flow: &F,
    access: &A,
    platform: ActorId,
    lease: LeaseNumber,
) -> Result<Taking, Failure>
where
    B: Inbox,
    F: flow_ports::Store<Unit = B::Unit>,
    A: access::Store,
{
    let unit = begin(board).await.map_err(Failure::Board)?;
    let (unit, taken) = flow.taken(unit).await.map_err(Failure::Flow)?;
    let past = taken.map(numbered).transpose()?;
    let next = next_arrival(board, unit, past).await;
    let (unit, Some(next)) = next.map_err(Failure::Board)? else {
        return Ok(Taking::Nothing);
    };
    let (number, last) = (next.number, Taken::new(next.number.get()));
    let Some((card, claimed)) = read(&next)? else {
        return Ok(Taking::Unknown(last));
    };
    // The unit holds no lock yet, so the policy is read beside it, and held to be the last after.
    let judging = read_judging(board, access).await.map_err(Failure::Board)?;
    let in_force = still_in_force(board, unit, &judging).await;
    let (unit, true) = in_force.map_err(Failure::Board)? else {
        return Ok(Taking::Overtaken);
    };
    let Some((unit, held)) = free(board, unit, card).await.map_err(Failure::Board)? else {
        return Ok(Taking::PassedOver(card));
    };
    let held = match locked(held, card)? {
        Locked::Card(held) => held,
        Locked::Left(_) => return Ok(Taking::Newer(last)),
    };
    let unit = match flow.fence(unit, lease).await {
        Ok(unit) => unit,
        Err(Flow::Superseded) => return Ok(Taking::Superseded),
        Err(failure) => return Err(Failure::Flow(failure)),
    };
    let (unit, entries) = lines(board, unit, card).await.map_err(Failure::Board)?;
    let run = entries.iter().fold(Run::default(), fold);
    // An arrival is taken at the unit's time, and before the log's head is locked.
    let (unit, _) = now(board, unit).await.map_err(Failure::Board)?;
    let unit = take_arrival(board, unit, number).await;
    let mut unit = unit.map_err(Failure::Board)?;
    if let Some(line) = claim_line(&run.turn, claimed).map(TurnLine::Claimed) {
        let turn = Act::Turn {
            card: &held,
            lines: &[line],
            actor: platform,
        };
        let (written, acted) = act(board, unit, &judging, turn).await.map_err(unwritten)?;
        acted.map_err(Failure::Refused)?;
        unit = written;
    }
    let unit = flow.take_to(unit, last).await.map_err(Failure::Flow)?;
    finish(board, unit).await.map_err(Failure::Board)?;
    Ok(Taking::Taken(last))
}

/// Returns the last arrival taken as the board numbers it.
///
/// # Errors
///
/// [`Failure::Flow`] where the store keeps a number that no arrival has.
fn numbered(taken: Taken) -> Result<ArrivalNumber, Failure> {
    let number = taken.get();
    ArrivalNumber::new(number.get()).ok_or_else(|| {
        Failure::Flow(Flow::Corrupt(format!(
            "The last arrival taken, {number}, is past every arrival's number."
        )))
    })
}

/// Reads the claim that `arrival` tells, and its card, through the published language's shape of it. None where the arrival is of a kind that this program does not take, as [`Taking::Unknown`] says.
///
/// # Errors
///
/// [`Failure::Board`] where its body does not read, which the failure says by its number, and quotes nothing of.
fn read(arrival: &KeptArrival) -> Result<Option<(CardId, AttemptClaimed)>, Failure> {
    match &arrival.kind {
        Open::Known(ArrivalKind::Claimed) => {}
        Open::Known(ArrivalKind::Gone | ArrivalKind::Return) | Open::Unknown(_) => return Ok(None),
    }
    let ClaimedArrival {
        card,
        turn,
        attempt,
        pool,
        runner,
    } = serde_json::from_str(&arrival.body).map_err(|_| {
        Failure::Board(board_application::Failure::Corrupt(format!(
            "The body of the arrival {} does not read.",
            arrival.number.get()
        )))
    })?;
    let claimed = AttemptClaimed {
        turn,
        attempt,
        pool,
        runner,
    };
    Ok(Some((card, claimed)))
}
