// SPDX-License-Identifier: Apache-2.0
//! A token ended before its time, on the board's side: the one unit of the board's store in which access's use case ends it, and the line of the log that says so.

use std::slice;

use access_application::{Asker, Ended, NotEnded, Tokens};
use board_ports::{Busy, Failure, Line, Store};
use wire::access::OrganisationId;
use wire::log::Event;

use crate::caller::{SignedIn, caller};
use crate::in_force::{access_failed, read_judging, still_in_force};

/// Ends the token of `organisation`, the organisation of both stores, whose id `named` is, for whoever `by` is under the policy in force, by access's use case of that name on `access`, in one unit of `board`'s, which it begins and finishes; and, where the unit ended it, appends the line that says so, `token.ended`, in that unit, by the caller's actor and through their door, on no card, under the policy that they were judged by. So no token is ended that the log does not say, and the log says none that was not. One that had ended already is answered as it stands, and writes no line.
///
/// # Errors
///
/// [`Failure::Busy`] of [`Busy::Overtaken`] where a policy was kept between the reading of the one in force and the unit: the same end may be asked again, and the policy kept last judges it. And either store's failure, as [`read_judging`] says, and each of its calls. Nothing is then kept, but where the connection was lost as the unit was finished, which leaves it unknown.
pub async fn end_token<S, A>(
    board: &S,
    access: &A,
    organisation: &OrganisationId,
    by: SignedIn,
    named: &str,
) -> Result<Result<Ended, NotEnded>, Failure>
where
    S: Store,
    A: Tokens<Unit = S::Unit>,
{
    let judging = read_judging(board, access).await?;
    let by = caller(by, &judging);
    let unit = board.begin().await?;
    let (unit, in_force) = still_in_force(board, unit, &judging).await?;
    if !in_force {
        return Err(Failure::Busy(Busy::Overtaken));
    }
    let asker = Asker {
        organisation,
        caller: &by,
        listed: &judging.listed,
        board: None,
    };
    let answer = access_application::end_token(access, unit, &asker, named).await;
    let (unit, ended) = match answer.map_err(access_failed)? {
        Ok(ended) => ended,
        Err(refused) => return Ok(Err(refused)),
    };
    if let Ended::Now { token: _, owed } = &ended {
        let (unit, _) = board.now(unit).await?;
        let line = Line {
            card: None,
            event: Event::TokenEnded(owed.clone()),
            actor: *by.actor(),
            via: by.via(),
            policy: judging.policy,
            cause: None,
        };
        let (unit, _) = board.append(unit, slice::from_ref(&line)).await?;
        board.finish(unit).await?;
    }
    Ok(Ok(ended))
}
