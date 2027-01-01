// SPDX-License-Identifier: Apache-2.0
//! A pool made, and its runner (of a pool) registered and retired. Each of the three writes in a unit of the board's store that its caller began, and gives it back open, so that what its caller writes beside it is kept or lost with it; an answer with no unit has written nothing. A pool that a caller asks for, answered whole over the first, is in `making`; the four calls of a pool, answered whole over them, in `calls`; whose token a call shows in `bearer`; whether one that shows a token of the pool's issuer is the pool's own in `proven`; and the token of an attempt in `attempt_token`.

mod attempt_token;
mod bearer;
mod calls;
mod making;
mod proven;

use board_application::{Store, now};
use flow_domain::{KeptPool, Pool, Runner};
use flow_ports::Pools;
use wire::flow::RunnerId;
use wire::object::Id;

use crate::Failure;

pub(crate) use attempt_token::renewed;
pub use attempt_token::{
    ATTEMPT_TOKEN_SECONDS, AttemptBearer, NoAttempt, SignedAttempt, attempt_of,
};
pub use bearer::pool_token_at;
pub use calls::{LONGEST_WAIT_SECONDS, Means, PoolCalls, PoolParts, Waited};
pub use making::{MakingAsked, PoolMaker, laptop_token_at};
pub use proven::Proving;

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

/// What [`retire`] did, with its unit, `U`, where it wrote in it. The first two are answered alike, that the call was taken, since the runner (of a pool) is not its pool's active one after either.
#[derive(Debug)]
pub enum Retiring<U> {
    /// The runner (of a pool) was its pool's active one, and the pool has none, once the unit is kept.
    Retired(U),
    /// The runner (of a pool) is not its pool's active one, since another registered after it, it retired already, or it never registered: the pool stays as it was.
    NotActive,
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

/// Retires `runner` of the pool `id`, in `unit`: where it is the pool's active one, the pool has none from then on, until another registers, or it registers again. What the store keeps of the runner (of a pool) stays as it registered. The caller answers for the runner (of a pool) being the pool's own.
///
/// # Errors
///
/// [`Failure::Flow`] where the flow's store fails; nothing of the unit is kept then.
pub async fn retire<P: Pools>(
    pools: &P,
    unit: P::Unit,
    id: &Id,
    runner: &RunnerId,
) -> Result<Retiring<P::Unit>, Failure> {
    let (unit, pool) = pools.lock_pool(unit, id).await.map_err(Failure::Flow)?;
    let Some(pool) = pool else {
        return Ok(Retiring::NoSuchPool);
    };
    if !pool.is_active(runner) {
        return Ok(Retiring::NotActive);
    }
    let unit = pools
        .keep_none_active(unit, id)
        .await
        .map_err(Failure::Flow)?;
    Ok(Retiring::Retired(unit))
}
