// SPDX-License-Identifier: Apache-2.0
//! The pools' side of the store: an organisation's pools, each with its active runner (of a pool), and the organisation's row, which keeps its pause, in a unit of the board's store.

use std::future::Future;

use flow_domain::{KeptPool, Pause, Pool, Runner};
use wire::Time;
use wire::object::Id;

use crate::Failure;

/// The sentence of the [`Failure::Misused`] that every store gives for a unit of the pools' side that is not bound to its organisation, bound to another or to none, whatever the call: so that a caller, and the suite, tell it from a call out of order.
pub const NOT_THE_POOLS_ORGANISATIONS: &str = "A unit came that is not bound to the store's organisation: a unit keeps and reads the pools, their runners and the pause of its own organisation alone.";

/// The flow's store of one organisation's pools: what keeps its pools, the runners (of a pool) that registered with each, and the organisation's row, which holds its pause. It keeps and reads no other organisation's: one pool's id may name a pool in each of two organisations.
///
/// Its caller writes in a unit of the board's store of the same organisation, which this store names as its own [`Pools::Unit`], as [`Store`](crate::Store) does. A call of a unit that is not bound to the store's organisation, bound to another or to none, fails with [`Failure::Misused`] of [`NOT_THE_POOLS_ORGANISATIONS`], whatever the call and before anything else is asked of the unit, and writes nothing.
///
/// A unit takes its locks in the order that the board's store states: a pool's row, each by ascending id, and then the organisation's row, both before the fleet's lock and the board's time. A call out of that order fails with [`Failure::Misused`]. No call here needs the fence, since none acts for the engine.
///
/// Each call of a unit takes it and gives it back only where it succeeds, so that a unit that met a failure is dropped and never finished. A time is kept as [`Store`](crate::Store) keeps one, and no call reads the unit's own time.
pub trait Pools: Send + Sync {
    /// A unit of the store, which is the board's store's own: dropped before it is finished, it writes nothing.
    type Unit: Send;

    /// Keeps `pool`, with no active runner (of a pool), and makes the organisation's row where there is none, so that whoever locks that row finds it once a pool is kept. It takes both locks. The unit, or none where the store keeps a pool of that id already, which stays as it was: the unit then wrote nothing, and is dropped. Of two units that make a pool of one id at once, the second waits for the first.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] after the lock of a pool of a greater id, or after any lock or time that comes after the pools'; [`Failure::Corrupt`] where the organisation's row does not read; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn keep_pool(
        &self,
        unit: Self::Unit,
        pool: &Pool,
    ) -> impl Future<Output = Result<Option<Self::Unit>, Failure>> + Send;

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

    /// Keeps `pause` as the organisation's, whatever stood before: none where the organisation is resumed.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where the unit has not locked the organisation's row, or where the pause began before the least time that the store keeps; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn keep_pause(
        &self,
        unit: Self::Unit,
        pause: Option<&Pause>,
    ) -> impl Future<Output = Result<Self::Unit, Failure>> + Send;
}
