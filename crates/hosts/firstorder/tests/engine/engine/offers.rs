// SPDX-License-Identifier: Apache-2.0
//! The work orders that the engine's tests offer, and an attempt's offer and its stop, each in a unit of its own, as the engine is to make one.

use board_ports::Store as _;
use flow_application::{AfterStop, Attempts, LeaseNumber, Offering, Store as _, offer, stop};
use flow_domain::LAPSES_AFTER_MINUTES;
use pg::Transaction;
use wire::access::Kind;
use wire::flow::WorkOrder;
use wire::{Sample, Time};

use super::{Both, card};

/// The pool that every order of [`order`] is for.
pub(super) const POOL: &str = "main";

/// How long after a claim was last heard of it lapses, in seconds.
pub(super) const LAPSES_AFTER: u32 = LAPSES_AFTER_MINUTES * 60;

/// Returns the work order of the attempt `a` of the turn 1 of the card `n`, in the organisation of `both`, a build for the pool [`POOL`].
pub(super) fn order(both: &Both, n: u32, a: u32) -> WorkOrder {
    let mut order = WorkOrder::samples().swap_remove(0);
    order.org = both.organisation.clone();
    order.card = card(n);
    order.kind = Kind::Build.into();
    order.pool = POOL.parse().unwrap();
    for _ in 1..a {
        order.attempt = order.attempt.next();
    }
    order
}

/// Offers `order`'s attempt by the store `attempts`, in a unit at `seconds`, as the engine is to, keeps the unit where it is offered, and returns whether it was.
pub(super) async fn offered(
    both: &Both,
    attempts: &impl Attempts<Unit = Transaction>,
    seconds: u32,
    lease: LeaseNumber,
    order: &WorkOrder,
) -> bool {
    let board = both.board(seconds);
    let unit = both.locked(seconds, &[order.card]).await;
    let (unit, _) = attempts.lock_attempts(unit, order.card).await.unwrap();
    let unit = both.flow().fence(unit, lease).await.unwrap();
    match offer(&board, attempts, unit, order).await.unwrap() {
        Offering::Offered(unit) => {
            board.finish(unit).await.unwrap();
            true
        }
        Offering::Stands => false,
    }
}

/// Stops the one attempt of the card `n` in a unit at `seconds`, as the engine is to, keeps the unit, and returns since when the attempt is leaving, or none where it was withdrawn (of an offer).
pub(super) async fn stopped(both: &Both, seconds: u32, lease: LeaseNumber, n: u32) -> Option<Time> {
    let (board, attempts) = (both.board(seconds), both.attempts());
    let unit = both.locked(seconds, &[card(n)]).await;
    let (unit, kept) = attempts.lock_attempts(unit, card(n)).await.unwrap();
    let unit = both.flow().fence(unit, lease).await.unwrap();
    let (unit, since) = match stop(&board, &attempts, unit, &kept[0]).await.unwrap() {
        AfterStop::Withdrawn(unit) => (unit, None),
        AfterStop::Leaving(unit, since) => (unit, Some(since)),
    };
    board.finish(unit).await.unwrap();
    since
}
