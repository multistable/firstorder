// SPDX-License-Identifier: Apache-2.0
//! A fresh database of access's shape, and what the suite asks of a store's tests, whose store runs as one of the server's two roles.

use std::future::Future;

use access_ports::suite::Stores;
use firstorder_access_infrastructure::{PostgresStore, Roles, migrate};
use jiff::Timestamp;
use pg::{Database, TestDatabase, Transaction};
use wire::Time;

/// The names of the tests' front's role and engine's role, which the test database makes for each name once for the tests' server.
pub(crate) const ROLES: Roles<'static> = Roles {
    front: "firstorder_test_front",
    engine: "firstorder_test_engine",
};

/// Which of the server's two roles a store runs as.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Role {
    /// The front's.
    Front,
    /// The engine's.
    Engine,
}

impl Role {
    /// Both, the front's first: the suite holds the store to each clause as each of them.
    pub(crate) const BOTH: [Self; 2] = [Self::Front, Self::Engine];
}

/// An empty database of its own on the tests' server, brought to access's shape, whose store runs as one of the server's two roles.
pub(crate) struct Fresh {
    /// The database.
    test: TestDatabase,
    /// The database as the role that the store runs as takes it.
    served: Database,
}

impl Fresh {
    /// Makes the database, runs access's migrations on it as the migrations' role, and runs the store as the front's role.
    pub(crate) async fn create() -> Self {
        Self::create_as(Role::Front).await
    }

    /// Makes the database and the server's two roles, the latter where the tests' server holds neither, runs access's migrations on it as the migrations' role, told the two, and runs the store as `role`. The roles come first, since a migration grants them what they may do.
    pub(crate) async fn create_as(role: Role) -> Self {
        let test = TestDatabase::create(TestDatabase::TIMEOUTS).await.unwrap();
        let front = test.as_role(ROLES.front).await.unwrap();
        let engine = test.as_role(ROLES.engine).await.unwrap();
        migrate(test.database(), Some(ROLES)).await.unwrap();
        let served = match role {
            Role::Front => front,
            Role::Engine => engine,
        };
        Self { test, served }
    }

    /// Drops the database from the server.
    pub(crate) async fn remove(self) {
        self.test.remove().await.unwrap();
    }

    /// Returns the database as the migrations' role takes it, for what only Postgres shows.
    pub(crate) const fn database(&self) -> &Database {
        self.test.database()
    }

    /// Returns the database as the store's role takes it.
    pub(crate) const fn served(&self) -> &Database {
        &self.served
    }
}

impl Stores for Fresh {
    type Store = PostgresStore;

    fn store(&self) -> PostgresStore {
        PostgresStore::new(self.served().clone())
    }

    async fn begin(&self, at: Time) -> Transaction {
        let micros = Timestamp::from(at).as_microsecond();
        self.served().fixed(micros).begin().await.unwrap()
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
