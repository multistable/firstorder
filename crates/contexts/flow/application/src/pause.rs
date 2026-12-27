// SPDX-License-Identifier: Apache-2.0
//! An organisation paused, and resumed. Each writes in a unit of the board's store that its caller began, and gives it back open, as the use cases of a pool do; an answer with no unit has written nothing.

use board_application::{Store, now};
use flow_domain::Pause;
use flow_ports::Pools;
use wire::board::ActorId;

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

/// Pauses the organisation of `pools`, in `unit`, by the actor `by`, for the reason `why`, since the unit's time. The caller answers for the actor, and that they may pause it. It writes no line of the log.
///
/// # Errors
///
/// [`Failure::Flow`] where the flow's store fails; [`Failure::Board`] where the board's fails to read the unit's time. Nothing of the unit is kept then.
pub async fn pause<B: Store, P: Pools<Unit = B::Unit>>(
    board: &B,
    pools: &P,
    unit: B::Unit,
    by: ActorId,
    why: &str,
) -> Result<Pausing<B::Unit>, Failure> {
    let (unit, standing) = pools.lock_organisation(unit).await.map_err(Failure::Flow)?;
    if let Some(standing) = standing {
        return Ok(Pausing::Already(standing));
    }
    let (unit, since) = now(board, unit).await.map_err(Failure::Board)?;
    let pause = Pause {
        since,
        by,
        why: why.to_owned(),
    };
    let unit = pools
        .keep_pause(unit, Some(&pause))
        .await
        .map_err(Failure::Flow)?;
    Ok(Pausing::Paused(unit, pause))
}

/// Resumes the organisation of `pools`, in `unit`: its pause stands no more. The caller answers for who asks, and that they may resume it. It writes no line of the log.
///
/// # Errors
///
/// [`Failure::Flow`] where the flow's store fails; nothing of the unit is kept then.
pub async fn resume<P: Pools>(pools: &P, unit: P::Unit) -> Result<Resuming<P::Unit>, Failure> {
    let (unit, standing) = pools.lock_organisation(unit).await.map_err(Failure::Flow)?;
    let Some(standing) = standing else {
        return Ok(Resuming::NotPaused);
    };
    let unit = pools.keep_pause(unit, None).await.map_err(Failure::Flow)?;
    Ok(Resuming::Resumed(unit, standing))
}
