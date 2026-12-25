// SPDX-License-Identifier: Apache-2.0
//! An empty database of the flow's shape, made by the test database of `firstorder-pg`, and what the suite asks of a store's tests.

use std::future::Future;
use std::num::NonZeroU32;

use firstorder_flow_infrastructure::{HISTORY, PostgresStore, migrate};
use flow_ports::suite::Stores;
use jiff::Timestamp;
use pg::{Database, TestDatabase, Transaction};
use wire::Time;

/// An empty database of its own on the tests' server, brought to the flow's shape, whose units wait and sit idle as [`TestDatabase::TIMEOUTS`] says.
pub(crate) struct Empty {
    /// The database.
    test: TestDatabase,
}

impl Empty {
    /// Makes the database, and runs the flow's migrations on it.
    pub(crate) async fn create() -> Self {
        let empty = Self::unshaped().await;
        migrate(empty.test.database()).await.unwrap();
        empty
    }

    /// Makes the database, and runs none of the flow's migrations on it.
    pub(crate) async fn unshaped() -> Self {
        Self {
            test: TestDatabase::create(TestDatabase::TIMEOUTS).await.unwrap(),
        }
    }

    /// Drops the database from the server.
    pub(crate) async fn remove(self) {
        self.test.remove().await.unwrap();
    }

    /// Runs `statements` in one transaction, and keeps it, as [`TestDatabase::kept`] does.
    pub(crate) async fn kept(&self, statements: &'static str) {
        self.test.kept(statements).await.unwrap();
    }

    /// Begins a transaction that holds the lock that a run of the flow's migrations takes first, named by their [`HISTORY`], as [`TestDatabase::hold`] does, until it ends.
    pub(crate) async fn hold_migrations(&self) -> Transaction {
        self.test.hold(HISTORY).await.unwrap()
    }

    /// Returns the database, for what only Postgres shows.
    pub(crate) const fn database(&self) -> &Database {
        self.test.database()
    }

    /// Returns another handle on the database, of one connection of its own: each of its units runs on one session, and none on a session of [`Empty::database`]'s.
    pub(crate) async fn alone(&self) -> Database {
        self.test
            .connected(NonZeroU32::MIN, TestDatabase::TIMEOUTS)
            .await
            .unwrap()
    }
}

impl Stores for Empty {
    type Store = PostgresStore;

    fn store(&self) -> PostgresStore {
        PostgresStore::new(self.test.bound())
    }

    async fn begin(&self, at: Time) -> Transaction {
        let micros = Timestamp::from(at).as_microsecond();
        self.test.bound().fixed(micros).begin().await.unwrap()
    }

    async fn finish(&self, unit: Transaction) {
        unit.finish().await.unwrap();
    }

    async fn both<A: Future, B: Future>(&self, first: A, second: B) -> (A::Output, B::Output) {
        tokio::join!(first, second)
    }

    /// Asks Postgres, as the test database's waiter does, whether a session of the database waits for a lock: Postgres tells nobody when one starts to.
    async fn waiting(&self) {
        let waiter = self.test.waiter().await.unwrap();
        assert!(
            waiter.is_some(),
            "No unit of the store came to wait for a lock within the waiter's asks."
        );
    }
}
