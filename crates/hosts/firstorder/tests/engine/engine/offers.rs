// SPDX-License-Identifier: Apache-2.0
//! The work orders that the engine's tests offer; an attempt's offer and its stop, each in a unit of its own, as the engine makes one, and its claim by hand; and the organisation's pause.

use board_application::read_judging;
use board_ports::Store as _;
use flow_application::{
    AfterStop, Attempts, LeaseNumber, Pause, Pausing, Resuming, Store as _, pause, resume, stop,
};
use pg::Transaction;
use wire::access::{Caller, Kind, Role, Surface};
use wire::board::ActorId;
use wire::flow::WorkOrder;
use wire::{Sample, Time};

use super::{Both, card, micros};
use crate::by_hand;

/// The pool that every order of [`order`] is for.
pub(super) const POOL: &str = "main";

/// How long after a claim was last heard of it lapses, in seconds: fifteen minutes, as the flow page (`docs/spec/flow.md`) states. The tests write it out, and read it from no constant of the program, so that they hold the program to it.
pub(super) const LAPSES_AFTER: u32 = 900;

/// Claims every attempt that is offered, as the runner (of a pool) `one`, at the time of its offer.
const CLAIM: &str =
    "UPDATE attempts SET runner = 'one', heard_at = offered_at WHERE runner IS NULL";

impl Both {
    /// Claims by hand every attempt that is offered, as [`CLAIM`] says, and tells the inbox nothing.
    pub(super) async fn claimed_by_hand(&self) {
        self.empty.kept(CLAIM).await.unwrap();
    }

    /// Pauses the organisation for `caller`, who says `why`, in a unit at `seconds`, and returns what that did, with the unit open where it is paused by it: the unit holds the organisation's row until it is finished.
    pub(super) async fn pausing(
        &self,
        seconds: u32,
        caller: &Caller,
        why: Option<&str>,
    ) -> Pausing<Transaction> {
        let (board, pools) = (self.board(seconds), self.pools());
        let judging = read_judging(&board, &self.access()).await.unwrap();
        let unit = board.begin().await.unwrap();
        let why = why.map(ToOwned::to_owned);
        let pausing = pause(&board, &pools, unit, &judging, caller, why).await;
        pausing.unwrap()
    }

    /// Pauses the organisation as [`Both::pausing`] does, keeps the unit where it is paused by it, and returns whether it is, with the pause that stands.
    pub(super) async fn pauses(
        &self,
        seconds: u32,
        caller: &Caller,
        why: Option<&str>,
    ) -> (bool, Pause) {
        match self.pausing(seconds, caller, why).await {
            Pausing::Paused(unit, pause) => {
                self.board(seconds).finish(unit).await.unwrap();
                (true, pause)
            }
            Pausing::Already(pause) => (false, pause),
        }
    }

    /// Resumes the organisation for `caller`, who says `why`, in a unit at `seconds`, keeps the unit where it is resumed by it, and returns the pause that stood until then, or none where none did.
    pub(super) async fn resumes(
        &self,
        seconds: u32,
        caller: &Caller,
        why: Option<&str>,
    ) -> Option<Pause> {
        let (board, pools) = (self.board(seconds), self.pools());
        let judging = read_judging(&board, &self.access()).await.unwrap();
        let unit = board.begin().await.unwrap();
        let why = why.map(ToOwned::to_owned);
        match resume(&board, &pools, unit, &judging, caller, why)
            .await
            .unwrap()
        {
            Resuming::Resumed(unit, pause) => {
                board.finish(unit).await.unwrap();
                Some(pause)
            }
            Resuming::NotPaused => None,
        }
    }

    /// Pauses the organisation by the person 1, for a bill, in a unit at `seconds`, and returns the pause; fails the test where it was paused already.
    pub(super) async fn paused(&self, seconds: u32) -> Pause {
        let (now, pause) = self.pauses(seconds, &person(1), Some("A bill.")).await;
        assert!(now, "the organisation was paused already: {pause:?}");
        pause
    }

    /// Pauses the organisation as [`Both::paused`] does, and returns the unit open, with the pause.
    pub(super) async fn paused_open(&self, seconds: u32) -> (Transaction, Pause) {
        match self.pausing(seconds, &person(1), Some("A bill.")).await {
            Pausing::Paused(unit, pause) => (unit, pause),
            Pausing::Already(pause) => panic!("the organisation was paused already: {pause:?}"),
        }
    }

    /// Resumes the organisation by the person 1, who says nothing, in a unit at `seconds`; fails the test where it was not paused.
    pub(super) async fn resumed(&self, seconds: u32) {
        let stood = self.resumes(seconds, &person(1), None).await;
        assert!(stood.is_some(), "the organisation was not paused");
    }
}

/// Returns the person `id`, an owner, signed in as themselves at the command line.
pub(super) fn person(id: u128) -> Caller {
    Caller::Person {
        actor: ActorId::numbered(id),
        role: Role::Owner,
        surface: Surface::CommandLine,
    }
}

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

/// Offers `order`'s attempt by the store `attempts`, in a unit at `seconds`, as the engine does, keeps the unit where it is offered, and returns whether it was. A refusal is returned once the refused unit has let go of the card and of its attempts.
pub(super) async fn offered(
    both: &Both,
    attempts: &impl Attempts<Unit = Transaction>,
    seconds: u32,
    lease: LeaseNumber,
    order: &WorkOrder,
) -> bool {
    let bound = both.bound().fixed(micros(seconds));
    let offered = by_hand::offered(&bound, attempts, lease, order).await;
    if !offered {
        // The refused unit was dropped, and may hold the attempt that the next claim is for.
        both.until_free().await;
    }
    offered
}

/// Stops the one attempt of the card `n` as [`stopping`] does, keeps the unit, and returns since when the attempt is leaving, or none where it was withdrawn (of an offer).
pub(super) async fn stopped(both: &Both, seconds: u32, lease: LeaseNumber, n: u32) -> Option<Time> {
    let (unit, since) = stopping(both, seconds, lease, n).await;
    both.board(seconds).finish(unit).await.unwrap();
    since
}

/// Stops the one attempt of the card `n` in a unit at `seconds`, as the engine does, and returns the unit, which holds the card and the attempt until it is finished, beside since when the attempt is leaving, or none where it was withdrawn (of an offer).
pub(super) async fn stopping(
    both: &Both,
    seconds: u32,
    lease: LeaseNumber,
    n: u32,
) -> (Transaction, Option<Time>) {
    let (board, attempts) = (both.board(seconds), both.attempts());
    let unit = both.locked(seconds, &[card(n)]).await;
    let (unit, kept) = attempts.lock_attempts(unit, card(n)).await.unwrap();
    let unit = both.flow().fence(unit, lease).await.unwrap();
    match stop(&board, &attempts, unit, &kept[0]).await.unwrap() {
        AfterStop::Withdrawn(unit) => (unit, None),
        AfterStop::Leaving(unit, since) => (unit, Some(since)),
    }
}
