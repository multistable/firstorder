// SPDX-License-Identifier: Apache-2.0
//! The cell's side of the store: the engine's lease, claimed and renewed bound to no organisation, and what it reads of every organisation at once, the engine's places and which organisations hold cards that are due.

use std::future::Future;

use flow_domain::{Lease, LeaseNumber};
use wire::Time;
use wire::access::OrganisationId;
use wire::board::Seq;

use crate::Failure;

/// The flow's store of the whole cell, bound to no organisation: what claims and renews the engine's lease, which no organisation owns, and what reads, of every organisation of the cell at once, the engine's place and whether it holds a card that is due. It writes no organisation's place or due time, and reads none of an organisation's but those two.
///
/// Each call runs in a transaction of its own, bound to no organisation: no caller hands it a unit, so that no organisation's unit claims the lease through it, and none of its reads runs inside an organisation's unit. A call that succeeds has kept its transaction, and one that fails has dropped it, but that a connection lost while the transaction finishes leaves it unknown whether it was kept. Its reads read only what a unit kept.
///
/// [`Cell::claim`] and [`Cell::renew`] take the fleet's lock as the organisation's [`Store`](crate::Store) takes it, and read their transaction's one time after it, so that a call that waited for the lock reads the time after its wait; each is the same claim or renewal as the organisation's store's, on the same lease. A store keeps a time to the microsecond, and a claim or a renewal whose time is before 24 November 4714 BC, 00:00:00 UTC, fails with [`Failure::Misused`], and keeps nothing.
pub trait Cell: Send + Sync {
    /// Claims the lease where the last ran out, by the call's time, as [`Store::claim`](crate::Store::claim) does in a unit: its number is greater than every number that a claim was given before, kept or not, and is never given again; it lasts until [`LEASE_SECONDS`](flow_domain::LEASE_SECONDS) after that time. None where the last still stands.
    ///
    /// # Errors
    ///
    /// [`Failure::Corrupt`] where the fleet's row is missing; [`Failure::Misused`] where the call's time is before the least that the store keeps; [`Failure::Busy`] as anywhere. Nothing is kept then. [`Failure::Lost`] where the connection went: nothing is kept where it went before the claim finished, and where it went while the claim finished it is unknown whether the claim was kept, and the answer does not say which. The caller holds no lease by that answer; a lease that was kept so stands until it runs out, with no engine that knows its number, and a claim meanwhile gives none.
    fn claim(&self) -> impl Future<Output = Result<Option<Lease>, Failure>> + Send;

    /// Renews the lease numbered `number` where it is the last that a kept unit claimed and has not run out by the call's time, as [`Store::renew`](crate::Store::renew) does in a unit: it then lasts until [`LEASE_SECONDS`](flow_domain::LEASE_SECONDS) after that time, which is returned. None where it ran out by then, or where it is not the last claimed.
    ///
    /// # Errors
    ///
    /// As [`Cell::claim`] fails, but that what [`Failure::Lost`] may leave unknown is whether the renewal was kept. The caller holds the lease no longer by that answer than it did before the call; where the renewal was kept, the lease stands until [`LEASE_SECONDS`](flow_domain::LEASE_SECONDS) after the call's time. The caller may renew the same number again.
    fn renew(
        &self,
        number: LeaseNumber,
    ) -> impl Future<Output = Result<Option<Time>, Failure>> + Send;

    /// Returns the engine's place in each organisation's feed where it has followed a line there, one for each such organisation, by ascending id. An organisation whose place stands at none is not among them.
    ///
    /// # Errors
    ///
    /// [`Failure::Corrupt`] where a place is no line's number, or an organisation's id is none; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn places(&self) -> impl Future<Output = Result<Vec<(OrganisationId, Seq)>, Failure>> + Send;

    /// Returns each organisation that holds a card due by `at`, once, by ascending id.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where `at` is before the least time that the store keeps; [`Failure::Corrupt`] where an organisation's id is none; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn organisations_due(
        &self,
        at: Time,
    ) -> impl Future<Output = Result<Vec<OrganisationId>, Failure>> + Send;
}
