// SPDX-License-Identifier: Apache-2.0
//! What a test puts on an organisation's database by hand, as what makes a pool and the engine do, and reads back as the engine does: a pool, an attempt offered to one, and what the organisation's inbox was told. The host's own unit tests, its program's and its engine's take it, so that each offers an attempt in the one order in which a unit locks and fences.

use board_infrastructure::PostgresStore;
use board_ports::{ArrivalKind, Inbox as _, Store as _};
use flow_application::{
    Attempts, KeptPool, LeaseNumber, Making, Offering, Pool, Proof, Slots, Store as _, make_pool,
    offer,
};
use flow_domain::Queued;
use flow_infrastructure::PostgresPools;
use pg::{Bound, Transaction};
use serde_json::Value;
use wire::Open;
use wire::board::Priority;
use wire::flow::{SignedOrder, WorkOrder};

/// Returns the pool `id`, with `build` slots of a build and one of an investigation, which a pool token proves.
pub(crate) fn pool(id: &str, build: u16) -> Pool {
    Pool {
        id: id.parse().unwrap(),
        slots: Slots {
            build,
            investigate: 1,
        },
        proof: Proof::PoolToken,
    }
}

/// Makes `pool` in the organisation that `bound` is bound to, in a unit of its own, and returns what was made; none where the organisation has a pool of its id.
pub(crate) async fn made(bound: &Bound, pool: &Pool) -> Option<KeptPool> {
    let board = PostgresStore::new(bound.clone());
    let unit = board.begin().await.unwrap();
    let pools = PostgresPools::new(bound.clone());
    match make_pool(&pools, unit, pool).await.unwrap() {
        Making::Made(unit, made) => {
            board.finish(unit).await.unwrap();
            Some(made)
        }
        Making::Kept => None,
    }
}

/// Offers `order`'s attempt in the organisation that `bound` is bound to, by the store `attempts`, in a unit fenced for the lease numbered `lease`, as the engine does, of a card of which nobody said a priority and of a turn that asked at the unit's time, and keeps in the same unit what `signs` makes of the text that the store keeps of the order, without which no claim finds the offer. Returns the order as it was signed; none where an attempt of its turn stands, since nothing is offered then.
pub(crate) async fn offered(
    bound: &Bound,
    attempts: &impl Attempts<Unit = Transaction>,
    lease: LeaseNumber,
    order: &WorkOrder,
    signs: impl AsyncFnOnce(String) -> SignedOrder,
) -> Option<SignedOrder> {
    let board = PostgresStore::new(bound.clone());
    let flow = flow_infrastructure::PostgresStore::new(bound.clone());
    let unit = board.begin().await.unwrap();
    let (unit, _) = board.lock(unit, order.card).await.unwrap();
    let (unit, _) = attempts.lock_attempts(unit, order.card).await.unwrap();
    let unit = flow.fence(unit, lease).await.unwrap();
    let (unit, asked) = board.now(unit).await.unwrap();
    let priority = Priority::try_from(0).unwrap();
    let queued = Queued { priority, asked };
    match offer(&board, attempts, unit, order, queued).await.unwrap() {
        Offering::Offered(unit) => {
            let (unit, kept) = attempts.offer_of(unit, order.card).await.unwrap();
            let signed = signs(kept.unwrap().text).await;
            let unit = attempts.keep_signature(unit, order.attempt_ref(), &signed);
            board.finish(unit.await.unwrap()).await.unwrap();
            Some(signed)
        }
        Offering::Stands => None,
    }
}

/// Returns each arrival that the inbox of the organisation that `bound` is bound to holds and no engine took, in order, by its kind and its body.
pub(crate) async fn told(bound: &Bound) -> Vec<(Open<ArrivalKind>, Value)> {
    let board = PostgresStore::new(bound.clone());
    let (mut unit, mut past, mut held) = (board.begin().await.unwrap(), None, Vec::new());
    loop {
        let (after, arrival) = board.next_arrival(unit, past).await.unwrap();
        let Some(arrival) = arrival else {
            return held;
        };
        (unit, past) = (after, Some(arrival.number));
        held.push((arrival.kind, serde_json::from_str(&arrival.body).unwrap()));
    }
}
