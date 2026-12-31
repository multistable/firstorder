// SPDX-License-Identifier: Apache-2.0
//! The turn hosts' side of the store: the one attempt that a turn host runs, held as it is while a request of its is judged, the work order that it was handed, what it reports, and that a report was answered to stop, in a unit of the board's store.

use std::future::Future;

use flow_domain::KeptAttempt;
use wire::Time;
use wire::flow::{AttemptRef, HandedOrder, ReportCall};

use crate::Failure;

/// The flow's store of the attempts of one organisation's turns, as a turn host asks it: each call names one attempt, by its card, its turn and its number, and reads and locks no other. It keeps and reads no other organisation's.
///
/// Its caller reads and writes in a unit of the board's store of the same organisation, which this store names as its own [`TurnHosts::Unit`], as [`Store`](crate::Store) does. A call of a unit that is not bound to the store's organisation, bound to another or to none, fails with [`Failure::Misused`] of [`NOT_THE_ATTEMPTS_ORGANISATIONS`](crate::NOT_THE_ATTEMPTS_ORGANISATIONS), whatever the call and before anything else is asked of the unit.
///
/// A unit shares an attempt, or locks it alone, where the board's port places the attempts of a card, and after the lock of all of them, [`Attempts::lock_attempts`](crate::Attempts::lock_attempts), where it takes both: so after the cards' and the pools' locks, and before the organisation's row, the fleet's lock and the board's time. A call out of that order fails with [`Failure::Misused`].
///
/// Each call of a unit takes it and gives it back only where it succeeds, so that a unit that met a failure is dropped and never finished.
pub trait TurnHosts: Send + Sync {
    /// A unit of the store, which is the board's store's own: dropped before it is finished, it writes nothing.
    type Unit: Send;

    /// Holds `attempt` as it is until the unit ends, and returns it, with what it had spent at its last report: the engine and the attempt's pool wait to change it, and another unit that shares it waits for neither. A unit that waited for one of those reads what it kept. None where the store keeps no attempt of that number, as of one that is gone and of one that another took the place of; and then nothing is held.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] after any lock or time that comes after a card's attempts', and after an attempt that comes after it, by its card, its turn and its number; [`Failure::Corrupt`] where its row does not read; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn share_attempt(
        &self,
        unit: Self::Unit,
        attempt: AttemptRef,
    ) -> impl Future<Output = Result<(Self::Unit, Option<KeptAttempt>), Failure>> + Send;

    /// Locks `attempt` alone until the unit ends, and returns it as [`TurnHosts::share_attempt`] does: whatever else would change it, share it or lock it waits, and the unit for each that holds it, and then reads what that one kept. It is what a unit that writes on the attempt asks from its start: of two units that shared it first and then changed it, each would wait for the other. None, with nothing locked, where the store keeps no attempt of that number.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] as [`TurnHosts::share_attempt`], and where the unit has shared `attempt` already; [`Failure::Corrupt`] where its row does not read; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn lock_attempt(
        &self,
        unit: Self::Unit,
        attempt: AttemptRef,
    ) -> impl Future<Output = Result<(Self::Unit, Option<KeptAttempt>), Failure>> + Send;

    /// Keeps `report` of `attempt`, which the unit locked alone, as made at `at`: what the turn does now, where the report says it, with that time; what the attempt has spent, in the place of what an earlier report said; that its claim was heard of then; and, of its first report, when that was. What the caller holds the report to is the caller's own.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where the unit has not locked `attempt` alone, where the store keeps none of its number that a pool claimed, or for a time before those that the store keeps; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn keep_report(
        &self,
        unit: Self::Unit,
        attempt: AttemptRef,
        report: &ReportCall,
        at: Time,
    ) -> impl Future<Output = Result<Self::Unit, Failure>> + Send;

    /// Keeps `since` as when `attempt`, which the unit locked alone, was stopped, where it was not stopped before; one that was stays stopped since then. It is what a report keeps that the organisation's pause answers to stop, before the engine stops the turn: the attempt is leaving from then on, for the engine as for its turn host.
    ///
    /// # Errors
    ///
    /// As [`TurnHosts::keep_report`] fails.
    fn mark_stopped(
        &self,
        unit: Self::Unit,
        attempt: AttemptRef,
        since: Time,
    ) -> impl Future<Output = Result<Self::Unit, Failure>> + Send;

    /// Returns the work order of `attempt`, which the unit shares: the one that a claim of it hands, whole as it was offered.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where the unit has not shared `attempt`, or the store keeps none of its number; [`Failure::Corrupt`] where the order does not read as an object; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn work_order(
        &self,
        unit: Self::Unit,
        attempt: AttemptRef,
    ) -> impl Future<Output = Result<(Self::Unit, HandedOrder), Failure>> + Send;
}
