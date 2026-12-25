// SPDX-License-Identifier: Apache-2.0
//! An empty database of access's shape, and what the suite asks of a store's tests, whose store runs as one of access's two database roles, or as the migrations' role.

use std::future::Future;

use access_ports::suite::Stores;
use firstorder_access_infrastructure::{DatabaseRoles, PostgresStore, migrate};
use jiff::Timestamp;
use pg::{Bound, Database, Key, TestDatabase, Transaction};
use wire::Time;
use wire::access::OrganisationId;

/// The names of the tests' callers' database role and platform's, which the test database makes for each name once for the tests' server.
pub(crate) const ROLES: DatabaseRoles<'static> = DatabaseRoles {
    callers: "firstorder_test_callers",
    platform: "firstorder_test_platform",
};

/// Which database role a store runs as: one of access's two, or the migrations' role, which owns the tables and makes an organisation.
#[derive(Clone, Copy, Debug)]
pub(crate) enum DatabaseRole {
    /// The callers'.
    Callers,
    /// The platform's.
    Platform,
    /// The migrations' role, the test database's owner.
    Migrations,
}

/// Returns `test` as `role` takes it.
fn taken(test: &TestDatabase, role: DatabaseRole) -> Database {
    match role {
        DatabaseRole::Callers => test.as_role(ROLES.callers).unwrap(),
        DatabaseRole::Platform => test.as_role(ROLES.platform).unwrap(),
        DatabaseRole::Migrations => test.database().clone(),
    }
}

/// An empty database of its own on the tests' server, brought to access's shape, whose store runs as one of access's two database roles, or as the migrations' role.
pub(crate) struct Empty {
    /// The database.
    test: TestDatabase,
    /// The database as the database role that the store runs as takes it.
    served: Database,
}

impl Empty {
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
        let served = taken(&test, role);
        Self { test, served }
    }

    /// Returns the database as `role` takes it, whichever the store runs as.
    pub(crate) fn as_role(&self, role: DatabaseRole) -> Database {
        taken(&self.test, role)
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

    /// Returns the database as the store's database role takes it, bound to the organisation `id`, by its id as its key.
    pub(crate) fn bound(&self, id: &OrganisationId) -> Bound {
        Bound::new(self.served.clone(), Key::read(id.as_str()).unwrap())
    }
}

impl Stores for Empty {
    type Store = PostgresStore;

    fn store_of(&self, id: &OrganisationId) -> PostgresStore {
        PostgresStore::new(self.bound(id))
    }

    async fn begin_in(&self, id: OrganisationId, at: Time) -> Transaction {
        let micros = Timestamp::from(at).as_microsecond();
        self.bound(&id).fixed(micros).begin().await.unwrap()
    }

    async fn unbound(&self) -> Transaction {
        firstorder_access_infrastructure::begin(self.served())
            .await
            .unwrap()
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

    /// Marks the organisation removed as the migrations' role, at the database's clock.
    async fn removed(&self, id: &OrganisationId) {
        let mut writing = self.database().begin().await.unwrap();
        let marked = sqlx::query("UPDATE organisations SET removed = now() WHERE id = $1::text")
            .bind(id.as_str())
            .execute(writing.connection())
            .await
            .unwrap();
        writing.finish().await.unwrap();
        assert_eq!(
            marked.rows_affected(),
            1,
            "no organisation `{id}` was marked"
        );
    }
}
