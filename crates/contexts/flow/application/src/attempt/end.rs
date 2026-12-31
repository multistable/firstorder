// SPDX-License-Identifier: Apache-2.0
//! The end of an attempt, as its turn host says it: kept in the organisation's inbox, once, for the engine to take. The engine holds what is kept here against its card's turn and against nothing else, so what it believes of it is held here: the attempt is the token's own, a pool claimed it, its spend is no less than what it reported, and it names no line past what the program gave the attempt.

use board_application::{Arrival, Inbox, Read, Store, begin, finish, keep_arrivals, lines, lock};
use flow_domain::{NotLive, Run, Turn, fold};
use flow_ports::TurnHosts;
use wire::Open;
use wire::board::Seq;
use wire::flow::{Acknowledged, AttemptArrival, AttemptRef, EndCall, EndedArrival};

use super::calls::TurnParts;
use super::check::{Hold, check};
use super::report::grown;
use crate::failure::Failure;
use crate::pool::AttemptBearer;

/// Takes `call`, the end of the attempt that `bearer` is of, as [`TurnCalls::end`](super::TurnCalls::end) says.
///
/// # Errors
///
/// As it fails.
pub(super) async fn end<B, T, S>(
    parts: &TurnParts<B, T, S>,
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
    // A card's lock comes before its attempt's, and is taken only where a line is to be held against the card's.
    let (unit, read_through) = match call.read_through {
        Some(told) => {
            let (unit, given) = given(board, unit, bearer.attempt).await?;
            (unit, given.map(|given| told.min(given)))
        }
        None => (unit, None),
    };
    let (unit, kept, live) = check(&parts.hosts, unit, bearer, Hold::Alone).await?;
    let Some(kept) = kept.filter(|_| live != Err(NotLive::Gone)) else {
        // An end that is sent again finds its attempt so once the engine took the first.
        return Ok(Acknowledged::default());
    };
    let told = AttemptArrival::Ended(EndedArrival {
        card,
        turn,
        attempt,
        how: Open::Known(call.how.into()),
        spend: grown(kept.spent.as_ref(), &call.spend),
        read_through,
    });
    let unit = keep_arrivals(board, unit, &[Arrival::of_attempt(told, None)]).await;
    let unit = unit.map_err(Failure::Board)?;
    finish(board, unit).await.map_err(Failure::Board)?;
    Ok(Acknowledged::default())
}

/// Returns the last line (of the log) that the program gave `attempt`, whose card `unit` locks: the start of its turn, which was begun on the lines before it, since no endpoint gives a turn host a line yet. None where the card holds a line that a newer program wrote, so that this program cannot read which line that is, or where the turn runs no more, whose end owes the log no line.
///
/// # Errors
///
/// [`Failure::Board`] where the board's store fails; nothing of the unit is kept then.
async fn given<B: Store>(
    board: &B,
    unit: B::Unit,
    attempt: AttemptRef,
) -> Result<(B::Unit, Option<Seq>), Failure> {
    let (unit, card) = lock(board, unit, attempt.card)
        .await
        .map_err(Failure::Board)?;
    match card {
        Some(Read::Card(_)) => {}
        Some(Read::Newer {
            board: _,
            kind: _,
            v: _,
        })
        | None => return Ok((unit, None)),
    }
    let (unit, entries) = lines(board, unit, attempt.card)
        .await
        .map_err(Failure::Board)?;
    let run = entries.iter().fold(Run::default(), fold);
    let given = match &run.turn {
        Turn::Running(running) if running.turn == attempt.turn => {
            let session = run.sessions.get(&running.session);
            session.map(|session| session.last_start)
        }
        Turn::Running(_) | Turn::Settled(_) => None,
    };
    Ok((unit, given))
}
