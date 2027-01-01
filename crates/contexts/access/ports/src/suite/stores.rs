// SPDX-License-Identifier: Apache-2.0
//! What a store's tests hand the suite: the store of an organisation over an empty database, the units that the board's store of that organisation would begin, one bound to none, and the few things that only they can do.

use std::future::Future;

use wire::Time;
use wire::access::OrganisationId;
use wire::board::ActorId;

use crate::suite::given::{ORGANISATION, organisation};
use crate::{Automations, Callers, Installations, NewConsent, Store, Tokens};

/// What a store's tests hand each clause: an empty database with access's shape, which keeps no organisation, no actor, no automation, no token, no grant, no member's binding, no request to sign in, no browser's sign-in, no consent and no installation, the store of each organisation over it, and units of the board's store of each. A clause takes the suite's organisation, `acme`, unless it names another.
pub trait Stores {
    /// The store under test, over the empty database.
    type Store: Callers + Automations + Installations + Tokens;

    /// Returns a handle on the store of the organisation `id`: each call another handle, over the same database, whose reads outside a unit are in that organisation and read the database's clock.
    fn store_of(&self, id: &OrganisationId) -> Self::Store;

    /// Returns a handle on the store of the suite's organisation, as [`Stores::store_of`] does.
    fn store(&self) -> Self::Store {
        self.store_of(&organisation(ORGANISATION))
    }

    /// Begins a unit bound to the organisation `id`, as the board's store of that organisation begins one, whose time is `at`, to the microsecond, as a unit of a store whose clock a test fixed reads it.
    fn begin_in(
        &self,
        id: OrganisationId,
        at: Time,
    ) -> impl Future<Output = <Self::Store as Store>::Unit>;

    /// Begins a unit bound to the suite's organisation, as [`Stores::begin_in`] does.
    fn begin(&self, at: Time) -> impl Future<Output = <Self::Store as Store>::Unit> {
        self.begin_in(organisation(ORGANISATION), at)
    }

    /// Begins a unit bound to the organisation `id`, as [`Stores::begin_in`] does, but one that reads the database's clock, so that a clause works out a time from the one that a read outside a unit is judged by.
    fn begin_by_clock(
        &self,
        id: OrganisationId,
    ) -> impl Future<Output = <Self::Store as Store>::Unit>;

    /// Begins a unit bound to no organisation, on a database bound to none, as the program begins the unit in which it makes an organisation, which reads the database's clock.
    fn unbound(&self) -> impl Future<Output = <Self::Store as Store>::Unit>;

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

    /// Keeps the organisation `id`, where the store keeps none of it, and each of `actors`, which a unit kept in it, as its member, by hand, as the database role that makes an organisation: a clause of the grants, or of signing in, runs as another, which may write no member. It fails the clause where they are not kept.
    fn members_in(&self, id: &OrganisationId, actors: &[ActorId]) -> impl Future<Output = ()>;

    /// Keeps `actor` as an automation's in the organisation `id`, by hand, with no id of the automation's: a clause that keeps a token for it runs as another database role than the one that makes an automation. It fails the clause where it is not kept.
    fn automation_in(&self, id: &OrganisationId, actor: ActorId) -> impl Future<Output = ()>;

    /// Keeps `consent` in the organisation `id`, by the store's own call, in a unit of its own whose time is `at`, as the database role of whoever a person comes back to: a clause that reads a consent, or binds by it, runs as another, which may keep none. It fails the clause where it is not kept.
    fn consent_in(
        &self,
        id: &OrganisationId,
        consent: &NewConsent,
        at: Time,
    ) -> impl Future<Output = ()>;
}
