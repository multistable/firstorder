// SPDX-License-Identifier: Apache-2.0
//! The engine keeps that it failed to take an organisation's next arrival, and sets aside one that keeps failing, so that the later ones wait for it no longer.

use board_application::{ArrivalNumber, Inbox, access, begin, finish, read_judging};
use flow_domain::LeaseNumber;
use flow_ports::{Failure as Flow, Taken};

use super::taking::next;
use crate::Failure;

/// How often the engine fails to take one arrival before it sets it aside: at the failure of this number.
const FAILURES: u32 = 3;

/// Keeps, for the engine whose lease is numbered `lease`, that the taking of the organisation's next arrival failed for what no later try mends by itself, as [`Failure::may_pass`] tells, in one unit of its own fenced for that lease; and sets the arrival aside at its third such failure: moves what the engine has taken past it, so that the next look takes the one after it. It returns the arrival that it set aside, or none. The inbox keeps an arrival that is set aside, with its body, as one that was not taken.
///
/// Nothing is counted where the policy in force does not read, since what is told of an attempt then fails for the policy and not for itself; where nothing is left to take; and where a later lease was claimed. The first holds of a delivery (of the forge) too, which reads no policy: one whose arrival's own body does not read is counted only once a policy that reads is in force, and those behind it wait until then. Nor is anything counted where the read of that policy fails for a store that is busy or lost, which is answered as none too, and not as a failure: the arrival is still the next, so the count is a beat late, and nothing is lost.
///
/// # Errors
///
/// [`Failure::Board`] or [`Failure::Flow`] where a store fails once the policy was read. Nothing of the unit is kept then, but where the connection went while the unit finished, which leaves it unknown whether the unit was kept.
pub async fn keep_untaken<B, F, A>(
    board: &B,
    flow: &F,
    access: &A,
    lease: LeaseNumber,
) -> Result<Option<ArrivalNumber>, Failure>
where
    B: Inbox,
    F: flow_ports::Store<Unit = B::Unit>,
    A: access::Store,
{
    if read_judging(board, access).await.is_err() {
        return Ok(None);
    }
    let unit = begin(board).await.map_err(Failure::Board)?;
    let (unit, Some(next)) = next(board, flow, unit).await? else {
        return Ok(None);
    };
    let number = next.number.get();
    let unit = match flow.fence(unit, lease).await {
        Ok(unit) => unit,
        Err(Flow::Superseded) => return Ok(None),
        Err(failure) => return Err(Failure::Flow(failure)),
    };
    let counted = flow.count_failure(unit, number).await;
    let (unit, failures) = counted.map_err(Failure::Flow)?;
    let (unit, aside) = if failures < FAILURES {
        (unit, None)
    } else {
        let past = flow.take_to(unit, Taken::new(number)).await;
        (past.map_err(Failure::Flow)?, Some(next.number))
    };
    finish(board, unit).await.map_err(Failure::Board)?;
    Ok(aside)
}
