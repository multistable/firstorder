// SPDX-License-Identifier: Apache-2.0
//! An organisation paused, and resumed, each with its line (of the log). Each writes in a unit of the board's store that its caller began, and gives it back open, as the use cases of a pool do; an answer with no unit has written nothing.

use board_application::{Judging, OrganisationLine, Store, now, tell_of_organisation};
use flow_domain::Pause;
use flow_ports::Pools;
use wire::access::Caller;
use wire::flow::{OrgPaused, OrgResumed};

use crate::Failure;

/// What [`pause`] did, with its unit, `U`, where it wrote in it.
#[derive(Debug)]
pub enum Pausing<U> {
    /// The organisation is paused, once the unit is kept.
    Paused(U, Pause),
    /// It was paused already, and that pause stands as it was.
    Already(Pause),
}

/// What [`resume`] did, with its unit, `U`, where it wrote in it.
#[derive(Debug)]
pub enum Resuming<U> {
    /// The organisation is paused no more, once the unit is kept: this pause stood until then.
    Resumed(U, Pause),
    /// It was not paused.
    NotPaused,
}

/// Pauses the organisation of `pools`, in `unit`, as the act of `caller`, for the reason `why` where they gave one, since the unit's time: its line of the log, `org.paused`, under the policy of `judging`, and the pause, which names that line, are kept together or not at all. That `caller` may pause it is for whoever calls this to have asked.
///
/// The organisation's row is locked first, alone and until the unit ends, so that of two pauses at once the second waits, and then finds the first; and a claim or a report that comes at once with a pause is kept before it, or waits and reads it.
///
/// # Errors
///
/// [`Failure::Flow`] where the flow's store fails; [`Failure::Board`] where the board's does. Nothing of the unit is kept then.
pub async fn pause<B: Store, P: Pools<Unit = B::Unit>>(
    board: &B,
    pools: &P,
    unit: B::Unit,
    judging: &Judging,
    caller: &Caller,
    why: Option<String>,
) -> Result<Pausing<B::Unit>, Failure> {
    let (unit, standing) = pools.lock_organisation(unit).await.map_err(Failure::Flow)?;
    if let Some(standing) = standing {
        return Ok(Pausing::Already(standing));
    }
    let (unit, since) = now(board, unit).await.map_err(Failure::Board)?;
    let line = OrganisationLine::Paused(OrgPaused {
        reason: why.clone(),
    });
    let told = tell_of_organisation(board, unit, judging, caller, line).await;
    let (unit, line) = told.map_err(Failure::Board)?;
    let pause = Pause {
        since,
        by: *caller.actor(),
        why,
        line,
    };
    let unit = pools
        .keep_pause(unit, Some(&pause))
        .await
        .map_err(Failure::Flow)?;
    Ok(Pausing::Paused(unit, pause))
}

/// Resumes the organisation of `pools`, in `unit`, as the act of `caller`, for the reason `why` where they gave one: its line of the log, `org.resumed`, under the policy of `judging`, is kept, and its pause stands no more, together or not at all. The row is locked first, as [`pause`] locks it. That `caller` may resume it is for whoever calls this to have asked.
///
/// # Errors
///
/// As [`pause`] fails.
pub async fn resume<B: Store, P: Pools<Unit = B::Unit>>(
    board: &B,
    pools: &P,
    unit: B::Unit,
    judging: &Judging,
    caller: &Caller,
    why: Option<String>,
) -> Result<Resuming<B::Unit>, Failure> {
    let (unit, standing) = pools.lock_organisation(unit).await.map_err(Failure::Flow)?;
    let Some(standing) = standing else {
        return Ok(Resuming::NotPaused);
    };
    let line = OrganisationLine::Resumed(OrgResumed { reason: why });
    let told = tell_of_organisation(board, unit, judging, caller, line).await;
    let (unit, _) = told.map_err(Failure::Board)?;
    let unit = pools.keep_pause(unit, None).await.map_err(Failure::Flow)?;
    Ok(Resuming::Resumed(unit, standing))
}
