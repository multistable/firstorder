// SPDX-License-Identifier: Apache-2.0
//! What a store's tests hand the suite: the store of an organisation over a fresh database, that of its pools, that of its attempts, that of its turn hosts, that of its readers, that of its effects, the cell's side over it, the units that the board's store of that organisation would begin, one bound to none, a claim of the lease that is not kept yet, a place kept by another writer, a pool and a pause made, an attempt offered and one claimed, and the few things that only they can do.

use std::future::Future;

use flow_domain::{LeaseNumber, Pause, Pool};
use wire::Time;
use wire::access::OrganisationId;
use wire::board::{CardId, Seq};
use wire::flow::{TurnNumber, WorkOrder};

use crate::suite::given::{ORGANISATION, organisation};
use crate::{Attempts, Cell, Effects, Pools, Readers, Store, TurnHosts};

/// What a store's tests hand each clause: a fresh database with the flow's shape, in which no lease was claimed, the store of each organisation, that of its pools, that of its attempts, that of its turn hosts, that of its readers and that of its effects over it, the cell's side over it, and units of the board's store of each. A clause takes the suite's organisation, `acme`, unless it names another.
pub trait Stores {
    /// The store under test, over the fresh database.
    type Store: Store;

    /// The cell's side of the store under test, over the same database.
    type Cell: Cell;

    /// The pools' side of the store under test, over the same database, in the same units.
    type Pools: Pools<Unit = <Self::Store as Store>::Unit>;

    /// The attempts' side of the store under test, over the same database, in the same units.
    type Attempts: Attempts<Unit = <Self::Store as Store>::Unit>;

    /// The turn hosts' side of the store under test, over the same database, in the same units.
    type TurnHosts: TurnHosts<Unit = <Self::Store as Store>::Unit>;

    /// The readers' side of the store under test, over the same database, in the same units.
    type Readers: Readers<Unit = <Self::Store as Store>::Unit>;

    /// The effects' side of the store under test, over the same database, in the same units.
    type Effects: Effects<Unit = <Self::Store as Store>::Unit>;

    /// Returns a handle on the store of the organisation `id`: each call another handle, over the same database, whose reads outside a unit are in that organisation.
    fn store_of(&self, id: &OrganisationId) -> Self::Store;

    /// Returns a handle on the cell's side of the store, over the same database, bound to no organisation, each of whose calls reads `at`, to the microsecond, as its time, as a cell whose clock a test fixed reads it.
    fn cell(&self, at: Time) -> Self::Cell;

    /// Returns a handle on the store of the pools of the organisation `id`, over the same database.
    fn pools_of(&self, id: &OrganisationId) -> Self::Pools;

    /// Returns a handle on the store of the suite's organisation's pools, as [`Stores::pools_of`] does.
    fn pools(&self) -> Self::Pools {
        self.pools_of(&organisation(ORGANISATION))
    }

    /// Returns a handle on the store of the attempts of the organisation `id`, over the same database.
    fn attempts_of(&self, id: &OrganisationId) -> Self::Attempts;

    /// Returns a handle on the store of the suite's organisation's attempts, as [`Stores::attempts_of`] does.
    fn attempts(&self) -> Self::Attempts {
        self.attempts_of(&organisation(ORGANISATION))
    }

    /// Returns a handle on the store of the turn hosts of the organisation `id`, over the same database.
    fn hosts_of(&self, id: &OrganisationId) -> Self::TurnHosts;

    /// Returns a handle on the store of the readers of the organisation `id`, over the same database.
    fn readers_of(&self, id: &OrganisationId) -> Self::Readers;

    /// Begins a unit bound to the organisation `id` as what answers a turn host, or a reader, begins one, whose database role is not the engine's.
    fn begin_for_a_host(
        &self,
        id: &OrganisationId,
    ) -> impl Future<Output = <Self::Store as Store>::Unit>;

    /// Returns a handle on the store of the effects of the organisation `id`, over the same database.
    fn effects_of(&self, id: &OrganisationId) -> Self::Effects;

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

    /// Begins a unit bound to no organisation, on a database bound to none, which reads the database's clock.
    fn unbound(&self) -> impl Future<Output = <Self::Store as Store>::Unit>;

    /// Claims the lease at `at`, to the microsecond, by a transaction of the test's own, bound to no organisation, as the cell's side claims it where the last ran out, and returns the transaction, which holds the fleet's lock and is not kept yet, with the number of the lease that it claimed: the cell's side keeps its own claim before it answers. It fails the clause where the claim is not made.
    fn claiming(
        &self,
        at: Time,
    ) -> impl Future<Output = (<Self::Store as Store>::Unit, LeaseNumber)>;

    /// Keeps `through` as the engine's place in the organisation `id`, whatever it was, by a transaction of the test's own outside every unit of the store, bound to that organisation, as a writer that is not the engine would, and returns once it is kept. It fails the clause where it is not kept.
    fn keep_place(&self, id: &OrganisationId, through: Seq) -> impl Future<Output = ()>;

    /// Keeps `pool` in the organisation `id`, in a unit of the pools' side of its own, since the database role that offers an attempt may make no pool, and returns once it is kept. It fails the clause where it is not kept.
    fn make_pool(&self, id: &OrganisationId, pool: &Pool) -> impl Future<Output = ()>;

    /// Keeps `pause` as the pause that stands in the organisation `id`, or none, in a unit of the pools' side of its own, since the database role that offers an attempt may pause nothing, and returns once it is kept. It fails the clause where it is not kept.
    fn make_pause(&self, id: &OrganisationId, pause: Option<&Pause>) -> impl Future<Output = ()>;

    /// Keeps `order`'s attempt as offered at `at` in the organisation that it names, and as [`signed`](crate::suite::signed) signs it, by a transaction of the test's own outside every unit of the store, since the database role that claims an attempt may offer none, and returns once it is kept. It fails the clause where it is not kept.
    fn make_offer(&self, order: &WorkOrder, at: Time) -> impl Future<Output = ()>;

    /// Claims the attempt of `turn` of `card` that the organisation `id` keeps as offered, for a runner (of a pool) of its pool's, by a transaction of the test's own outside every unit of the store, since the database role that offers an attempt may claim none, and returns once it is kept. It fails the clause where there is none, or where it is not kept.
    fn take_attempt(
        &self,
        id: &OrganisationId,
        card: CardId,
        turn: TurnNumber,
    ) -> impl Future<Output = ()>;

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
}
