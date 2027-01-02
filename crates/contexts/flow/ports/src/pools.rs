// SPDX-License-Identifier: Apache-2.0
//! The pools' side of the store: an organisation's pools, each with its active runner (of a pool), the organisation's row, which keeps its pause, and the attempts that wait for a pool or that a pool claimed, in a unit of the board's store; and, in none, whether a pool could claim, and how one proves itself.

use std::future::Future;

use flow_domain::{ClaimedAttempt, KeptPool, Pause, Pool, Proof, Queued, Runner, Slots};
use wire::Time;
use wire::flow::{AttemptRef, HandedOrder, RunnerId, SignedOrder};
use wire::object::Id;

use crate::Failure;

/// The sentence of the [`Failure::Misused`] that every store gives for a unit of the pools' side that is not bound to its organisation, bound to another or to none, whatever the call: so that a caller, and the suite, tell it from a call out of order.
pub const NOT_THE_POOLS_ORGANISATIONS: &str = "A unit came that is not bound to the store's organisation: a unit keeps and reads the pools, their runners and attempts and the pause of its own organisation alone.";

/// The work order of an attempt that a claim is handed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClaimedOrder {
    /// The order, as it was offered.
    pub order: HandedOrder,
    /// The order as its engine signed it, its text byte for byte as it was kept. None for an attempt that a pool claimed before its engine signed any.
    pub signed: Option<SignedOrder>,
}

/// The queue (of offers) of a pool, as a claim reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Queue {
    /// Each offer (of an attempt) that waits for the pool and that its engine signed, with what it is ordered by.
    pub offers: Vec<(AttemptRef, Queued)>,
    /// What the clock said as they were read, by which their order is judged.
    pub at: Time,
}

/// The flow's store of one organisation's pools: what keeps its pools, the runners (of a pool) that registered with each, which attempts each claimed, and the organisation's row, which holds its pause. It keeps and reads no other organisation's: one pool's id may name a pool in each of two organisations.
///
/// Its caller writes in a unit of the board's store of the same organisation, which this store names as its own [`Pools::Unit`], as [`Store`](crate::Store) does. A call of a unit that is not bound to the store's organisation, bound to another or to none, fails with [`Failure::Misused`] of [`NOT_THE_POOLS_ORGANISATIONS`], whatever the call and before anything else is asked of the unit, and writes nothing.
///
/// A unit takes its locks in the order that the board's store states: a pool's row, each by ascending id; the attempts that a pool claimed and the offers (of an attempt) that wait for it; and then the organisation's row, all before the fleet's lock and the board's time. A call out of that order fails with [`Failure::Misused`]. No call here needs the fence, since none acts for the engine.
///
/// Each call of a unit takes it and gives it back only where it succeeds, so that a unit that met a failure is dropped and never finished. A time is kept as [`Store`](crate::Store) keeps one, and of the calls of a unit [`Pools::keep_pool`] alone reads the unit's own time. Two calls, [`Pools::could_claim`] and [`Pools::proof`], take no unit: each reads in one of its own, which it ends.
pub trait Pools: Send + Sync {
    /// A unit of the store, which is the board's store's own: dropped before it is finished, it writes nothing.
    type Unit: Send;

    /// Keeps `pool`, with no active runner (of a pool), and makes the organisation's row where there is none, so that whoever locks that row finds it once a pool is kept. Once the unit is kept, the organisation's cards that wait for a pool, as [`Store::await_pool`](crate::Store::await_pool) keeps them, are due. Where the pool is the organisation's first, it keeps the unit's time as when that one was made, since when those cards are due at the earliest, as [`Cell::renew`](crate::Cell::renew) says. It takes both locks, and reads that time after them. The unit, or none where the store keeps a pool of that id already, which stays as it was: the unit then wrote nothing, and is dropped. Of two units that make a pool of one id at once, the second waits for the first.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] after the lock of a pool of a greater id, or after any lock or time that comes after the pools', or where the unit's time is before the least that the store keeps; [`Failure::Corrupt`] where the organisation's row does not read, or the clock reads past what a time holds; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn keep_pool(
        &self,
        unit: Self::Unit,
        pool: &Pool,
    ) -> impl Future<Output = Result<Option<Self::Unit>, Failure>> + Send;

    /// Answers whether the organisation has a pool, as the kept units and this one left it. It takes no lock, so that another unit may make one after it: whoever acts on the answer holds a lock that every maker of a pool takes.
    ///
    /// # Errors
    ///
    /// [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn has_pool(
        &self,
        unit: Self::Unit,
    ) -> impl Future<Output = Result<(Self::Unit, bool), Failure>> + Send;

    /// Locks the pool `id` until the unit ends, and returns it as kept, read after the lock. None where the store keeps no pool of that id, and then nothing is locked.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] as [`Pools::keep_pool`]; [`Failure::Corrupt`] where the row does not read; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn lock_pool(
        &self,
        unit: Self::Unit,
        id: &Id,
    ) -> impl Future<Output = Result<(Self::Unit, Option<KeptPool>), Failure>> + Send;

    /// Keeps `runner` as the active runner (of a pool) of the pool `id`, in place of any other, with the release and the build that it runs and `at` as when it was last heard.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where the unit has not locked that pool, where the store keeps no such pool, or where `at` is before the least time that the store keeps; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn keep_active(
        &self,
        unit: Self::Unit,
        id: &Id,
        runner: &Runner,
        at: Time,
    ) -> impl Future<Output = Result<Self::Unit, Failure>> + Send;

    /// Keeps the pool `id` with no active runner (of a pool), whichever was before, as a pool that was just made. What the store keeps of each runner (of a pool) that registered with it stays as it was.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where the unit has not locked that pool, or where the store keeps no such pool; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn keep_none_active(
        &self,
        unit: Self::Unit,
        id: &Id,
    ) -> impl Future<Output = Result<Self::Unit, Failure>> + Send;

    /// Locks the organisation's row until the unit ends, made where there is none, and returns the pause that stands. None where the organisation is not paused.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] after any lock or time that comes after the organisation's row's; [`Failure::Corrupt`] where the row does not read; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn lock_organisation(
        &self,
        unit: Self::Unit,
    ) -> impl Future<Output = Result<(Self::Unit, Option<Pause>), Failure>> + Send;

    /// Keeps the organisation's pause as it stands until the unit ends, and returns it, beside every other unit that does the same: it locks the organisation's row, made where there is none, shared, so that [`Pools::lock_organisation`] of another unit waits. Where the row stands, another call of this one does not wait; where two units make it at once, the second waits for the first. An organisation that has a pool has the row, since [`Pools::keep_pool`] makes it. None where the organisation is not paused.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`], [`Failure::Corrupt`], [`Failure::Busy`] and [`Failure::Lost`] as [`Pools::lock_organisation`].
    fn share_organisation(
        &self,
        unit: Self::Unit,
    ) -> impl Future<Output = Result<(Self::Unit, Option<Pause>), Failure>> + Send;

    /// Keeps that `runner` of the pool `id`, which registered with it, was heard at `at`, and the release and the build that it runs. Which runner (of a pool) is active stays as it was.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where the unit has not locked that pool, where no runner (of a pool) of that id registered with it, or where `at` is before the least time that the store keeps; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn keep_heard(
        &self,
        unit: Self::Unit,
        id: &Id,
        runner: &Runner,
        at: Time,
    ) -> impl Future<Output = Result<Self::Unit, Failure>> + Send;

    /// Locks each attempt that the pool `id` claimed until the unit ends, and returns them, by their card and then their turn, read after the lock: a leaving one, and one that is gone and that nothing removed yet, among them.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where the unit has not locked that pool, or after any lock or time that comes after the pools'; [`Failure::Corrupt`] where a row does not read; [`Failure::Busy`] where another unit that locked a card's attempts twice waits for this one, and as anywhere; [`Failure::Lost`] as anywhere.
    fn lock_claims(
        &self,
        unit: Self::Unit,
        id: &Id,
    ) -> impl Future<Output = Result<(Self::Unit, Vec<ClaimedAttempt>), Failure>> + Send;

    /// Returns the queue (of offers) of the pool `id`, as the kept units left it: each offer (of an attempt) that waits for it and that its engine signed, by its card and then its turn, with what it is ordered by, and what the clock says. It says no order, which is the domain's to say, and it locks nothing: an offer of it may be claimed by none once the unit asks for its lock. The unit's own time stays unread.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where the unit has not locked the pool's claimed attempts, by [`Pools::lock_claims`]; [`Failure::Corrupt`] where a row does not read, or the clock reads past what a time holds; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn queue(
        &self,
        unit: Self::Unit,
        id: &Id,
    ) -> impl Future<Output = Result<(Self::Unit, Queue), Failure>> + Send;

    /// Locks the offers (of an attempt) of `order` that wait for the pool `id` until the unit ends, no more of each kind of session than `free` has slots, and returns them: of each kind those that come first in `order`. It waits for none: one that another unit has locked, to withdraw it, to keep its card's priority or to keep its signature, is passed over for the next of its kind; and so is one that waits no more, or that its engine has not signed.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where the unit has not locked the pool's claimed attempts, by [`Pools::lock_claims`], or after any lock or time that comes after theirs; [`Failure::Corrupt`] where a row does not read; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn lock_offers(
        &self,
        unit: Self::Unit,
        id: &Id,
        free: Slots,
        order: &[AttemptRef],
    ) -> impl Future<Output = Result<(Self::Unit, Vec<AttemptRef>), Failure>> + Send;

    /// Keeps that the pool `id` was handed `attempt` at `at`, which is when its claim was last heard of, and returns its work order, as it was offered and as its engine signed it. An offer (of an attempt) is claimed by it, through `runner`; an attempt that the pool claimed before keeps the runner (of a pool) that claimed it. It waits for no other unit, since it takes no lock: the unit locked the attempt before, by [`Pools::lock_claims`] where the pool claimed it, and by [`Pools::lock_offers`] where it waits for the pool.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where the unit has not locked the pool's claimed attempts, where it has not locked `attempt` by one of those two calls, as of one that the store does not keep for that pool or that another unit has locked, or where `at` is before the least time that the store keeps; [`Failure::Corrupt`] where the work order does not read; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn keep_claim(
        &self,
        unit: Self::Unit,
        id: &Id,
        attempt: AttemptRef,
        runner: &RunnerId,
        at: Time,
    ) -> impl Future<Output = Result<(Self::Unit, ClaimedOrder), Failure>> + Send;

    /// Keeps each of `attempts`, which the pool `id` claimed, as listed, and its claim as last heard of at `at`.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where the unit has not locked the pool's claimed attempts, where one of `attempts` is none that the pool claimed, or is given twice, or where `at` is before the least time that the store keeps; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn keep_listed(
        &self,
        unit: Self::Unit,
        id: &Id,
        attempts: &[AttemptRef],
        at: Time,
    ) -> impl Future<Output = Result<Self::Unit, Failure>> + Send;

    /// Keeps `pause` as the organisation's, whatever stood before: none where the organisation is resumed.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where the unit has not locked the organisation's row, or has only shared it, or where the pause began before the least time that the store keeps; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn keep_pause(
        &self,
        unit: Self::Unit,
        pause: Option<&Pause>,
    ) -> impl Future<Output = Result<Self::Unit, Failure>> + Send;

    /// Answers whether the pool `id` could claim an offer (of an attempt) now: whether one that its engine signed waits for it, of a kind of session of which it has a slot that none of its claimed attempts takes, while the organisation is not paused. It reads what the store's kept units left, in a read of its own that no unit holds, locks nothing and waits for no unit. So it is no claim, and no promise of one: a unit that asks after it may find the offer claimed or withdrawn, and one that it does not see yet is found by the next call. A pool that the store does not keep could claim none.
    ///
    /// # Errors
    ///
    /// [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn could_claim(&self, id: &Id) -> impl Future<Output = Result<bool, Failure>> + Send;

    /// Returns how the pool `id` proves itself, none where the store keeps no pool of that id, with the store's time as it was read then, by which whoever proves the pool judges what its runner (of a pool) shows. It reads what the store's kept units left, in a read of its own that no unit holds, locks nothing, waits for no unit, and has ended once it answers: so its caller asks an issuer with nothing of the store's open.
    ///
    /// # Errors
    ///
    /// [`Failure::Corrupt`] where what the pool proves itself by does not read, or the clock reads past what a time holds; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn proof(&self, id: &Id)
    -> impl Future<Output = Result<(Option<Proof>, Time), Failure>> + Send;
}
