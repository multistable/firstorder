// SPDX-License-Identifier: Apache-2.0
//! What a store's tests hand the suite: the store over a fresh database, the units that the board's store would begin, and the few things that only they can do.

use std::future::Future;

use wire::Time;
use wire::access::OrganisationId;

use crate::Store;

/// What a store's tests hand each clause: a fresh database with access's shape, which keeps no organisation, no actor and no token, and units of the board's store over it.
pub trait Stores {
    /// The store under test, over the fresh database.
    type Store: Store;

    /// Returns a handle on the store: each call another handle, over the same database, whose reads outside a unit read the database's clock.
    fn store(&self) -> Self::Store;

    /// Begins a unit, as the board's store begins one, whose time is `at`, to the microsecond, as a unit of a store whose clock a test fixed reads it.
    fn begin(&self, at: Time) -> impl Future<Output = <Self::Store as Store>::Unit>;

    /// Keeps all that `unit` wrote, as the board's store finishes a unit. It fails the clause where the unit is not kept.
    fn finish(&self, unit: <Self::Store as Store>::Unit) -> impl Future<Output = ()>;

    /// Runs `first` and `second` at once, until both end, and returns what each answered.
    fn both<A: Future, B: Future>(
        &self,
        first: A,
        second: B,
    ) -> impl Future<Output = (A::Output, B::Output)>;

    /// Returns once a unit of the store waits for a lock that another unit holds. It fails the clause where none comes to wait within two seconds.
    fn waiting(&self) -> impl Future<Output = ()>;

    /// Marks the organisation `id`, which the store keeps, removed, by hand, as no call of the store does yet. It fails the clause where none is marked.
    fn removed(&self, id: &OrganisationId) -> impl Future<Output = ()>;
}
