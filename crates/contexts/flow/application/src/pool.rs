// SPDX-License-Identifier: Apache-2.0
//! A pool made, and its runner (of a pool) registered. Each writes in a unit of the board's store that its caller began, and gives it back open, so that what its caller writes beside it is kept or lost with it; an answer with no unit has written nothing.

use board_application::{Store, now};
use flow_domain::{KeptPool, Pool, Runner};
use flow_ports::Pools;
use wire::object::Id;

use crate::Failure;

/// What [`make_pool`] did, with its unit, `U`, where it wrote in it.
#[derive(Debug)]
pub enum Making<U> {
    /// The pool was made, as it is kept once the unit is.
    Made(U, KeptPool),
    /// The organisation keeps a pool of that id already, which stays as it was.
    Kept,
}

/// What [`register`] did, with its unit, `U`, where it wrote in it.
#[derive(Debug)]
pub enum Registering<U> {
    /// The runner (of a pool) is its pool's active one, once the unit is kept.
    Active(U),
    /// The organisation keeps no pool of that id.
    NoSuchPool,
}

/// Makes `pool` in the organisation of `pools`, in `unit`, with the organisation's row where there is none. The caller answers for who asks, and that they may make a pool. It writes no line of the log, and answers what it made.
///
/// # Errors
///
/// [`Failure::Flow`] where the flow's store fails; nothing of the unit is kept then.
pub async fn make_pool<P: Pools>(
    pools: &P,
    unit: P::Unit,
    pool: &Pool,
) -> Result<Making<P::Unit>, Failure> {
    let made = pools.keep_pool(unit, pool).await.map_err(Failure::Flow)?;
    let Some(unit) = made else {
        return Ok(Making::Kept);
    };
    let made = KeptPool {
        pool: pool.clone(),
        active: None,
    };
    Ok(Making::Made(unit, made))
}

/// Registers `runner` with the pool `id`, in `unit`: it is the pool's active one from then on, whichever was before it, with the unit's time as when it was last heard. A runner (of a pool) that registers again, as one that started again or runs another build, is active again. The caller answers for the runner (of a pool) being the pool's own.
///
/// # Errors
///
/// [`Failure::Flow`] where the flow's store fails; [`Failure::Board`] where the board's fails to read the unit's time. Nothing of the unit is kept then.
pub async fn register<B: Store, P: Pools<Unit = B::Unit>>(
    board: &B,
    pools: &P,
    unit: B::Unit,
    id: &Id,
    runner: &Runner,
) -> Result<Registering<B::Unit>, Failure> {
    let (unit, pool) = pools.lock_pool(unit, id).await.map_err(Failure::Flow)?;
    if pool.is_none() {
        return Ok(Registering::NoSuchPool);
    }
    let (unit, at) = now(board, unit).await.map_err(Failure::Board)?;
    let unit = pools
        .keep_active(unit, id, runner, at)
        .await
        .map_err(Failure::Flow)?;
    Ok(Registering::Active(unit))
}
