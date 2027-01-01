// SPDX-License-Identifier: Apache-2.0
//! The cell's side of the store: the engine's lease, claimed, renewed and given back bound to no organisation, and what it reads of every organisation at once, the engine's places and which organisations hold cards or effects (acts owed outside) that are due.

use std::future::Future;

use flow_domain::{Lease, LeaseNumber};
use wire::Time;
use wire::access::OrganisationId;

use crate::{Failure, Place};

/// The flow's store of the whole cell, bound to no organisation: what claims, renews and gives back the engine's lease, which no organisation owns, and what reads, of every organisation of the cell at once, the engine's place, whether it holds a card or an effect that is due, and since when the oldest of each is. It writes no organisation's place, due time or effect, and reads nothing of an organisation's but those, whether it has a pool, and when its first was made.
///
/// Each call runs in a transaction of its own, bound to no organisation, but that [`Cell::renew`] runs a second once its first is kept: no caller hands it a unit, so that no organisation's unit claims the lease through it, and none of its reads runs inside an organisation's unit. A call that succeeds has kept what it ran, and one that fails has dropped it, but that a renewal may be kept though its call fails, as [`Cell::renew`] says, and that a connection lost while a transaction finishes leaves it unknown whether it was kept. Its reads read only what a unit kept.
///
/// [`Cell::claim`], [`Cell::renew`] and [`Cell::give_back`] take the fleet's lock, which an organisation's [`Store::fence`](crate::Store::fence) takes too, and read their transaction's one time after it, so that a call that waited for the lock reads the time after its wait. A store keeps a time to the microsecond, and a call that reads its time, where that is before 24 November 4714 BC, 00:00:00 UTC, fails with [`Failure::Misused`], and keeps nothing.
pub trait Cell: Send + Sync {
    /// Claims the lease where the last ran out, by the call's time: its number is greater than every number that a claim was given before, kept or not, and is never given again; it lasts until [`LEASE_SECONDS`](flow_domain::LEASE_SECONDS) after that time, and the count of the failed beats begins at 0. None where the last still stands.
    ///
    /// # Errors
    ///
    /// [`Failure::Corrupt`] where the fleet's row is missing; [`Failure::Misused`] where the call's time is before the least that the store keeps; [`Failure::Busy`] as anywhere. Nothing is kept then. [`Failure::Lost`] where the connection went: nothing is kept where it went before the claim finished, and where it went while the claim finished it is unknown whether the claim was kept, and the answer does not say which. The caller holds no lease by that answer; a lease that was kept so stands until it runs out, with no engine that knows its number, and a claim meanwhile gives none.
    fn claim(&self) -> impl Future<Output = Result<Option<Lease>, Failure>> + Send;

    /// Renews the lease numbered `number` where it is the last that a kept unit claimed and has not run out by the call's time: it then lasts until [`LEASE_SECONDS`](flow_domain::LEASE_SECONDS) after that time, which is returned, and `failed_beats`, how many of the engine's beats have failed, one after another, is kept beside it, in the same write. None where it ran out by then, or where it is not the last claimed, and nothing is kept then.
    ///
    /// Only once the renewal is kept, and in a transaction of its own, does the call write beside the lease since when the oldest work of the cell is due, over every organisation: the least time since when a card is due, and the least time from which a try of an effect that is due could begin, each none where none is, and each by what the engine itself reads as due, as [`Store::due`](crate::Store::due) and [`Effects::due_effects`](crate::Effects::due_effects) read it. A card is due since its due time; and one that waits for a pool, as [`Store::await_pool`](crate::Store::await_pool) keeps it, where its organisation has one, since the later of when its offer last found none and when that organisation's first was made, as [`Pools::keep_pool`](crate::Pools::keep_pool) keeps it, or since its due time where that came sooner. It writes neither where another lease was claimed since. They are for whoever watches the engine: no call of the engine reads them.
    ///
    /// # Errors
    ///
    /// As [`Cell::claim`] fails, but that the renewal may be kept all the same: it is where the failure came after it, as the oldest work was read or written, and [`Failure::Lost`] may leave it unknown whether it is; the answer does not say which. The caller holds the lease no longer by that answer than it did before the call; where the renewal was kept, the lease stands until [`LEASE_SECONDS`](flow_domain::LEASE_SECONDS) after the call's time. The caller may renew the same number again.
    fn renew(
        &self,
        number: LeaseNumber,
        failed_beats: u32,
    ) -> impl Future<Output = Result<Option<Time>, Failure>> + Send;

    /// Gives back the lease numbered `number`, so that another engine claims one without waiting for its end: where it is the last that a kept unit claimed and has not run out by the call's time, it runs out at that time. It keeps its number, so a unit is fenced for it until another is claimed, and the next claim's number is greater. Where it ran out by then, or where it is not the last claimed, nothing changes; the answer does not say so, since no caller would act on it.
    ///
    /// # Errors
    ///
    /// As [`Cell::claim`] fails, but that what [`Failure::Lost`] may leave unknown is whether the lease was given back. One that was not stands until it runs out.
    fn give_back(&self, number: LeaseNumber) -> impl Future<Output = Result<(), Failure>> + Send;

    /// Returns the engine's place in each organisation where it has followed a line or taken an arrival, one for each such organisation, by ascending id. An organisation in which it has done neither is not among them.
    ///
    /// # Errors
    ///
    /// [`Failure::Corrupt`] where a place is no line's number or no arrival's, or an organisation's id is none; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn places(&self) -> impl Future<Output = Result<Vec<(OrganisationId, Place)>, Failure>> + Send;

    /// Returns each organisation that holds, by the call's time, a card that is due, one that waited for the pool that the organisation has now among them, or an effect whose next try may begin, as [`Effects::due_effects`](crate::Effects::due_effects) reads one, once, by ascending id. Where the forge rests until `rest`, and that is after the call's time, an effect that waits for it counts for none, as that read leaves it out too.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where the call's time is before the least that the store keeps; [`Failure::Corrupt`] where an organisation's id is none; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn organisations_due(
        &self,
        rest: Option<Time>,
    ) -> impl Future<Output = Result<Vec<OrganisationId>, Failure>> + Send;
}
