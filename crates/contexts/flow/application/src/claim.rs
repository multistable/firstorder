// SPDX-License-Identifier: Apache-2.0
//! What a runner (of a pool) asks of its pool's attempts: a `claim`, which hands the pool the attempts that it is to run and says which it is to remove, and a `return`, which says that one is gone. Each writes in a unit of the board's store that its caller began, and gives it back open, so that the caller keeps in the inbox, with it or not at all, what the answer says that the log is to have; an answer with no unit has written nothing.

use board_application::{Store, now};
use flow_domain::{Afterwards, GoneAttempt, Runner, claim_order, free_slots, judge_claim};
use flow_ports::{ClaimedOrder, Pools};
use wire::Time;
use wire::flow::{AttemptRef, ReturnedLoss, RunnerId};
use wire::object::Id;

use crate::Failure;

/// What [`claim`] did, with its unit, `U`, where it wrote in it.
#[derive(Debug)]
pub enum Claiming<U> {
    /// The call was judged, and this is its answer, once the unit is kept.
    Judged(U, Judged),
    /// The runner (of a pool) is not its pool's active one: it is to retire, and every attempt stays as it was.
    NotActive,
    /// The organisation keeps no pool of that id.
    NoSuchPool,
}

/// The answer to a `claim`, with what its caller is to keep in the inbox.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Judged {
    /// The attempts that the pool claimed by this call: its caller keeps that each was claimed, by the pool and the runner (of a pool), and hands it.
    pub claimed: Vec<Handed>,
    /// The attempts that the pool claimed before, whose claims never reached it: its caller hands each again, and keeps nothing of it.
    pub again: Vec<Handed>,
    /// The attempts that the pool is to remove, since each was stopped, or is none that it holds a claim of.
    pub stopped: Vec<AttemptRef>,
    /// The attempts that the pool is to remove, since each one's claim lapsed.
    pub lapsed: Vec<AttemptRef>,
    /// The attempts that the call showed to be gone: its caller keeps each. An attempt is among them at each such call until the store removes it, so that what its caller keeps of one twice is to count once.
    pub gone: Vec<GoneAttempt>,
}

/// An attempt that a `claim` hands its pool. Its attempt token is its caller's to have signed, once the unit is kept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Handed {
    /// The attempt.
    pub attempt: AttemptRef,
    /// Its work order, as it was offered and as its engine signed it.
    pub order: ClaimedOrder,
    /// The time of the unit that handed it, by the store's clock, which its attempt token lasts from.
    pub at: Time,
}

/// What [`return_attempt`] did, with its unit, `U`, where it wrote in it. The first two are answered alike, that the call was taken.
#[derive(Debug)]
pub enum Returning<U> {
    /// The attempt is gone, once the unit is kept: its caller keeps that. It is so at each return of it until the store removes it.
    Gone(U, GoneAttempt),
    /// The pool has not claimed the attempt, or the store keeps it no longer: nothing is to be kept of it.
    NotClaimed,
    /// The runner (of a pool) is not its pool's active one: it is to retire, and the attempt stays as it was.
    NotActive,
    /// The organisation keeps no pool of that id.
    NoSuchPool,
}

/// Judges a `claim` of the pool `id` by `runner`, in `unit`, where `runner` is the pool's active one: `named` is every attempt that the pool holds, or none where `runner` could not read them all. It claims for the pool each offer (of an attempt) that waits for it, those that go first before the others as [`claim_order`] says, up to its free slots and unless the organisation is paused, and keeps when `runner`, each claim that the call names and each that it hands was heard, by the unit's time. The caller answers for the runner (of a pool) being the pool's own.
///
/// It locks the pool, what the pool claimed and the offers (of an attempt) that it finds, and shares the organisation's row, so that a pause waits for it, and it for a pause.
///
/// # Errors
///
/// [`Failure::Flow`] where the flow's store fails; [`Failure::Board`] where the board's fails to read the unit's time. Nothing of the unit is kept then.
pub async fn claim<B: Store, P: Pools<Unit = B::Unit>>(
    board: &B,
    pools: &P,
    unit: B::Unit,
    id: &Id,
    runner: &Runner,
    named: Option<&[AttemptRef]>,
) -> Result<Claiming<B::Unit>, Failure> {
    let (unit, pool) = pools.lock_pool(unit, id).await.map_err(Failure::Flow)?;
    let Some(pool) = pool else {
        return Ok(Claiming::NoSuchPool);
    };
    if !pool.is_active(&runner.id) {
        return Ok(Claiming::NotActive);
    }
    let (unit, held) = pools.lock_claims(unit, id).await.map_err(Failure::Flow)?;
    let free = free_slots(pool.pool.slots, &held, named);
    let (unit, queue) = pools.queue(unit, id).await.map_err(Failure::Flow)?;
    let order = claim_order(queue.offers, queue.at);
    let (unit, offered) = pools
        .lock_offers(unit, id, free, &order)
        .await
        .map_err(Failure::Flow)?;
    let (unit, pause) = pools
        .share_organisation(unit)
        .await
        .map_err(Failure::Flow)?;
    let judged = judge_claim(&held, offered, named, pause.as_ref());
    let (unit, at) = now(board, unit).await.map_err(Failure::Board)?;
    let unit = pools
        .keep_heard(unit, id, runner, at)
        .await
        .map_err(Failure::Flow)?;
    let mut unit = pools
        .keep_listed(unit, id, &judged.listed, at)
        .await
        .map_err(Failure::Flow)?;
    let mut answer = Judged {
        stopped: judged.stopped,
        lapsed: judged.lapsed,
        gone: judged.gone,
        ..Judged::default()
    };
    for (attempts, handed) in [
        (judged.claimed, &mut answer.claimed),
        (judged.again, &mut answer.again),
    ] {
        for attempt in attempts {
            let order;
            (unit, order) = pools
                .keep_claim(unit, id, attempt, &runner.id, at)
                .await
                .map_err(Failure::Flow)?;
            handed.push(Handed { attempt, order, at });
        }
    }
    Ok(Claiming::Judged(unit, answer))
}

/// Takes the `return` of `attempt` by `runner` of the pool `id`, gone as `how` says, in `unit`, where `runner` is the pool's active one and the pool claimed the attempt. It keeps the attempt as listed, since the claim reached the pool, so that no later call is handed it again. The caller answers for the runner (of a pool) being the pool's own.
///
/// # Errors
///
/// [`Failure::Flow`] where the flow's store fails; [`Failure::Board`] where the board's fails to read the unit's time. Nothing of the unit is kept then.
pub async fn return_attempt<B: Store, P: Pools<Unit = B::Unit>>(
    board: &B,
    pools: &P,
    unit: B::Unit,
    id: &Id,
    runner: &RunnerId,
    attempt: AttemptRef,
    how: ReturnedLoss,
) -> Result<Returning<B::Unit>, Failure> {
    let (unit, pool) = pools.lock_pool(unit, id).await.map_err(Failure::Flow)?;
    let Some(pool) = pool else {
        return Ok(Returning::NoSuchPool);
    };
    if !pool.is_active(runner) {
        return Ok(Returning::NotActive);
    }
    let (unit, held) = pools.lock_claims(unit, id).await.map_err(Failure::Flow)?;
    let Some(one) = held.iter().find(|one| one.kept.attempt == attempt) else {
        return Ok(Returning::NotClaimed);
    };
    let how = match one.kept.is.returned(how) {
        Afterwards::Gone(how) => Some(how),
        Afterwards::Stopped => None,
        Afterwards::Is(_) | Afterwards::HandedAgain | Afterwards::Withdrawn => {
            return Ok(Returning::NotClaimed);
        }
    };
    let (unit, at) = now(board, unit).await.map_err(Failure::Board)?;
    let unit = pools
        .keep_listed(unit, id, &[attempt], at)
        .await
        .map_err(Failure::Flow)?;
    Ok(Returning::Gone(unit, GoneAttempt { attempt, how }))
}
