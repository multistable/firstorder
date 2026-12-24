// SPDX-License-Identifier: Apache-2.0
//! A fresh database of access's shape, and what the suite asks of a store's tests.

use std::future::Future;

use access_ports::suite::Stores;
use firstorder_access_infrastructure::{PostgresStore, migrate};
use jiff::Timestamp;
use pg::{Database, TestDatabase, Transaction};
use wire::Time;

/// An empty database of its own on the tests' server, brought to access's shape.
pub(crate) struct Fresh {
    /// The database.
    test: TestDatabase,
}

impl Fresh {
    /// Makes the database, and runs access's migrations on it.
    pub(crate) async fn create() -> Self {
        let fresh = Self {
            test: TestDatabase::create(TestDatabase::TIMEOUTS).await.unwrap(),
        };
        migrate(fresh.test.database()).await.unwrap();
        fresh
    }

    /// Drops the database from the server.
    pub(crate) async fn remove(self) {
        self.test.remove().await.unwrap();
    }

    /// Returns the database, for what only Postgres shows.
    pub(crate) const fn database(&self) -> &Database {
        self.test.database()
    }
}

impl Stores for Fresh {
    type Store = PostgresStore;

    fn store(&self) -> PostgresStore {
        PostgresStore::new(self.test.database().clone())
    }

    async fn begin(&self, at: Time) -> Transaction {
        let micros = Timestamp::from(at).as_microsecond();
        self.test.database().fixed(micros).begin().await.unwrap()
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
