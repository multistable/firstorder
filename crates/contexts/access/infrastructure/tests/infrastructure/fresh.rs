// SPDX-License-Identifier: Apache-2.0
//! A fresh database of access's shape, and what the suite asks of a store's tests, whose store runs as one of access's two database roles.

use std::future::Future;

use access_ports::suite::Stores;
use firstorder_access_infrastructure::{DatabaseRoles, PostgresStore, migrate};
use jiff::Timestamp;
use pg::{Database, TestDatabase, Transaction};
use wire::Time;

/// The names of the tests' callers' database role and platform's, which the test database makes for each name once for the tests' server.
pub(crate) const ROLES: DatabaseRoles<'static> = DatabaseRoles {
    callers: "firstorder_test_callers",
    platform: "firstorder_test_platform",
};

/// Which of access's two database roles a store runs as.
#[derive(Clone, Copy, Debug)]
pub(crate) enum DatabaseRole {
    /// The callers'.
    Callers,
    /// The platform's.
    Platform,
}

impl DatabaseRole {
    /// Returns its name among the tests' [`ROLES`].
    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::Callers => ROLES.callers,
            Self::Platform => ROLES.platform,
        }
    }
}

/// An empty database of its own on the tests' server, brought to access's shape, whose store runs as one of access's two database roles.
pub(crate) struct Fresh {
    /// The database.
    test: TestDatabase,
    /// The database as the database role that the store runs as takes it.
    served: Database,
}

impl Fresh {
    /// Makes the database, runs access's migrations on it as the migrations' role, and runs the store as the callers' database role.
    pub(crate) async fn create() -> Self {
        Self::create_as(DatabaseRole::Callers).await
    }

    /// Makes the database with access's two database roles, runs access's migrations on it as the migrations' role, told the two, and runs the store as `role`. The test database makes the roles before it is handed out, so that a migration's grant to them comes after them.
    pub(crate) async fn create_as(role: DatabaseRole) -> Self {
        let test =
            TestDatabase::create_with(TestDatabase::TIMEOUTS, &[ROLES.callers, ROLES.platform])
                .await
                .unwrap();
        migrate(test.database(), ROLES).await.unwrap();
        let served = test.as_role(role.name()).unwrap();
        Self { test, served }
    }

    /// Returns the database as `role` takes it, whichever the store runs as.
    pub(crate) fn as_role(&self, role: DatabaseRole) -> Database {
        self.test.as_role(role.name()).unwrap()
    }

    /// Drops the database from the server.
    pub(crate) async fn remove(self) {
        self.test.remove().await.unwrap();
    }

    /// Returns the database as the migrations' role takes it, for what only Postgres shows.
    pub(crate) const fn database(&self) -> &Database {
        self.test.database()
    }

    /// Returns the database as the store's database role takes it.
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
