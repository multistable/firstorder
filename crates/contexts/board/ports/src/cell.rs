// SPDX-License-Identifier: Apache-2.0
//! The cell's side of the store: what it reads of every organisation at once, bound to no organisation, the heads of their logs and the newest numbers of their inboxes.

use std::future::Future;

use wire::access::OrganisationId;
use wire::board::Seq;

use crate::{ArrivalNumber, Failure};

/// The board's store of the whole cell, bound to no organisation: what reads the head of every organisation's log at once, so that one read finds each organisation whose log has moved past the place from which its caller last followed it, and the newest number of every organisation's inbox, to the same end. It reads nothing else of any organisation's, and writes nothing.
///
/// Each call runs in a transaction of its own, bound to no organisation: no caller hands it a unit, so that it never runs inside an organisation's unit. It reads only what is kept, by a unit or, as the head of 0 that the first migration gave `local`, by a migration, and waits for no unit: a unit that holds its organisation's head, or its newest arrival's number, has not moved it until it is kept.
pub trait Cell: Send + Sync {
    /// Returns the head of each organisation's log that the store keeps one of, once, by the organisations' ascending ids: the `seq` of the log's last kept line.
    ///
    /// An organisation in whose log nothing was written may have a head all the same: it is 0, the number of no line, and is given here as none, as [`Store::follow`](crate::Store::follow) gives it. Another such organisation has no head kept, and is not here. So an organisation whose head is none, and one that is not here, alike have no line to follow.
    ///
    /// # Errors
    ///
    /// [`Failure::Corrupt`] where a head is no line's number and not 0, or where an organisation's id is none; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn heads(
        &self,
    ) -> impl Future<Output = Result<Vec<(OrganisationId, Option<Seq>)>, Failure>> + Send;

    /// Returns the number of the newest arrival of each organisation for which something arrived, once, by the organisations' ascending ids, whether or not a unit has taken it.
    ///
    /// # Errors
    ///
    /// [`Failure::Corrupt`] where a number is no arrival's, or where an organisation's id is none; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn newest_arrivals(
        &self,
    ) -> impl Future<Output = Result<Vec<(OrganisationId, ArrivalNumber)>, Failure>> + Send;
}
