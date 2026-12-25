// SPDX-License-Identifier: Apache-2.0
//! An empty database of the flow's shape, made by the test database of `firstorder-pg`, and what the suite asks of a store's tests.

use std::future::Future;
use std::num::NonZeroU32;

use firstorder_flow_infrastructure::{HISTORY, PostgresStore, migrate};
use flow_ports::Failure;
use flow_ports::suite::{ORGANISATION, Stores};
use jiff::Timestamp;
use pg::{
    Bound, Database, Failure as Postgres, Key, NotMade, TestDatabase, Timeouts, Transaction, Unmade,
};
use wire::Time;
use wire::access::OrganisationId;
use wire::board::Seq;

/// An empty database of its own on the tests' server, brought to the flow's shape or, made [`Empty::unshaped`], to none, with the store on it.
pub(crate) struct Empty {
    /// The database.
    test: TestDatabase,
}

impl Empty {
    /// Makes an empty database on the tests' server, whose units wait and sit idle as [`TestDatabase::TIMEOUTS`] says, and runs the flow's migrations on it.
    pub(crate) async fn create() -> Result<Self, Unmade<Failure>> {
        let empty = Self::unshaped(TestDatabase::TIMEOUTS)
            .await
            .map_err(Unmade::Server)?;
        migrate(empty.database()).await.map_err(Unmade::Shape)?;
        Ok(empty)
    }

    /// Makes an empty database on the tests' server, whose units wait for a lock and sit idle as `timeouts` say, and runs none of the flow's migrations on it.
    pub(crate) async fn unshaped(timeouts: Timeouts) -> Result<Self, NotMade> {
        let test = TestDatabase::create(timeouts).await?;
        Ok(Self { test })
    }

    /// Returns the database, for what only Postgres shows.
    pub(crate) const fn database(&self) -> &Database {
        self.test.database()
    }

    /// Returns another handle on the database, of one connection of its own: each of its units runs on one session, and none on a session of [`Empty::database`]'s.
    pub(crate) async fn alone(&self) -> Result<Database, Postgres> {
        self.test
            .connected(NonZeroU32::MIN, TestDatabase::TIMEOUTS)
            .await
    }

    /// Runs `statements`, the test's own, in one transaction, and keeps it, as [`TestDatabase::kept`] does.
    pub(crate) async fn kept(&self, statements: &'static str) -> Result<(), Postgres> {
        self.test.kept(statements).await
    }

    /// Begins a transaction that holds the lock that a run of the flow's migrations takes first, named by their [`HISTORY`], as [`TestDatabase::hold`] takes it, until the transaction ends.
    pub(crate) async fn hold_migrations(&self) -> Result<Transaction, Postgres> {
        self.test.hold(HISTORY).await
    }

    /// Returns the version of each of the flow's migrations that the database's history holds, in order, as [`TestDatabase::versions`] reads them.
    pub(crate) async fn versions(&self) -> Result<Vec<i64>, Postgres> {
        self.test.versions(HISTORY).await
    }

    /// Drops the database from the server.
    pub(crate) async fn remove(self) -> Result<(), Postgres> {
        self.test.remove().await
    }
}

/// Returns `database` bound to the organisation `id`, by its id as its key.
fn bound(database: &Database, id: &OrganisationId) -> Bound {
    Bound::new(database.clone(), Key::read(id.as_str()).unwrap())
}

/// Returns `database` bound to the suite's organisation, whose store and units [`Stores::store`] and [`Stores::begin`] give: for a unit on a handle of the test's own.
pub(crate) fn ours(database: &Database) -> Bound {
    Bound::new(database.clone(), Key::read(ORGANISATION).unwrap())
}

impl Stores for Empty {
    type Store = PostgresStore;

    fn store_of(&self, id: &OrganisationId) -> PostgresStore {
        PostgresStore::new(bound(self.database(), id))
    }

    async fn begin_in(&self, id: OrganisationId, at: Time) -> Transaction {
        let micros = Timestamp::from(at).as_microsecond();
        bound(self.database(), &id)
            .fixed(micros)
            .begin()
            .await
            .unwrap()
    }

    async fn unbound(&self) -> Transaction {
        self.database().begin().await.unwrap()
    }

    async fn keep_place(&self, id: &OrganisationId, through: Seq) {
        let mut writing = self.database().begin().await.unwrap();
        sqlx::query(
            "INSERT INTO places (org, followed) VALUES ($1, $2)
            ON CONFLICT (org) DO UPDATE SET followed = EXCLUDED.followed",
        )
        .bind(id.as_str())
        .bind(i64::try_from(through.get().get()).unwrap())
        .execute(writing.connection())
        .await
        .unwrap();
        writing.finish().await.unwrap();
    }

    async fn finish(&self, unit: Transaction) {
        unit.finish().await.unwrap();
    }

    fn both<A: Future, B: Future>(
        &self,
        first: A,
        second: B,
    ) -> impl Future<Output = (A::Output, B::Output)> {
        TestDatabase::both(first, second)
    }

    fn waiting(&self) -> impl Future<Output = ()> {
        self.test.waiting()
    }
}
