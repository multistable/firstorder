// SPDX-License-Identifier: Apache-2.0
//! A store's test database: a test database made with the database roles that a store's migrations are told, and handed to the store as the one that a test names, or as the callers' where it names none, so that a row rule binds a store's test unless the test says that none does.

use std::thread;

use crate::{Database, NotMade, TestDatabase, Timeouts};

/// The database role that a test runs a store as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DatabaseRole {
    /// The callers', which a row rule binds: the default of [`StoreDatabase::create`].
    Callers,
    /// The platform's, which a row rule binds.
    Platform,
    /// The migrations', the test database's owner, which no row rule binds: a test runs a store as it to hold what the store's own statements do where no rule keeps the rows of two keys apart, or to do what neither other is granted.
    Migrations,
}

impl DatabaseRole {
    /// Every database role, so that a test's name is read for each.
    const EVERY: [Self; 3] = [Self::Callers, Self::Platform, Self::Migrations];

    /// Returns how the name of a test ends that says that it runs a store as this database role.
    const fn claim(self) -> &'static str {
        match self {
            Self::Callers => "_as_the_callers_database_role",
            Self::Platform => "_as_the_platforms_database_role",
            Self::Migrations => "_as_the_migrations_database_role",
        }
    }
}

/// A [`TestDatabase`] made with the two database roles of [`TestDatabase::ROLES`], and the handle on it of the database role that the store under test runs as. Its maker runs the store's migrations on it as its owner, [`TestDatabase::database`]; the roles are made before it is handed out, so that a migration's grant to them comes after them.
pub struct StoreDatabase {
    /// The test database.
    test: TestDatabase,
    /// The database as the database role that the store runs as takes it.
    served: Database,
}

impl StoreDatabase {
    /// Makes the database for a store that runs as the callers' database role, whose every role waits for a lock and lets a transaction sit idle there as `timeouts` say: [`StoreDatabase::create_as`], where the test names no database role.
    ///
    /// # Errors
    ///
    /// As [`TestDatabase::create_with`]'s.
    ///
    /// # Panics
    ///
    /// As [`StoreDatabase::create_as`].
    pub async fn create(timeouts: Timeouts) -> Result<Self, NotMade> {
        Self::create_as(timeouts, DatabaseRole::Callers).await
    }

    /// Makes the database for a store that runs as `role`, whose every role waits for a lock and lets a transaction sit idle there as `timeouts` say.
    ///
    /// # Errors
    ///
    /// As [`TestDatabase::create_with`]'s.
    ///
    /// # Panics
    ///
    /// Where the name of the test that calls it, which is its thread's, ends by saying another database role than `role`, as `…_as_the_migrations_database_role` does. So a clause that a store's tests hold as two database roles is never held as one of them twice.
    pub async fn create_as(timeouts: Timeouts, role: DatabaseRole) -> Result<Self, NotMade> {
        let test = thread::current();
        let name = test.name().unwrap_or_default();
        for claimed in DatabaseRole::EVERY {
            assert!(
                claimed == role || !name.ends_with(claimed.claim()),
                "The test `{name}` says that it runs the store as {claimed:?}, and runs it as {role:?}."
            );
        }
        let roles = TestDatabase::ROLES;
        let test = TestDatabase::create_with(timeouts, &[roles.callers, roles.platform]).await?;
        let served = taken(&test, role);
        Ok(Self { test, served })
    }

    /// Returns the database as the database role that the store runs as takes it.
    #[must_use]
    pub const fn served(&self) -> &Database {
        &self.served
    }

    /// Returns the database as `role` takes it, whichever the store runs as.
    #[must_use]
    pub fn as_role(&self, role: DatabaseRole) -> Database {
        taken(&self.test, role)
    }

    /// Returns the test database, for what a test does beside the store: as its owner, as the tests' superuser, or of its server.
    #[must_use]
    pub const fn test(&self) -> &TestDatabase {
        &self.test
    }

    /// Drops the database from the server, as [`TestDatabase::remove`] does.
    ///
    /// # Errors
    ///
    /// As [`TestDatabase::remove`]'s.
    pub async fn remove(self) -> Result<(), crate::Failure> {
        self.test.remove().await
    }
}

/// Returns `test`, which was made with both roles of [`TestDatabase::ROLES`], as `role` takes it.
#[expect(
    clippy::expect_used,
    reason = "a store's test database is made with both roles of `TestDatabase::ROLES`"
)]
fn taken(test: &TestDatabase, role: DatabaseRole) -> Database {
    let named = |role| {
        test.as_role(role).expect(
            "A store's test database is made with the callers' database role and the platform's.",
        )
    };
    match role {
        DatabaseRole::Callers => named(TestDatabase::ROLES.callers),
        DatabaseRole::Platform => named(TestDatabase::ROLES.platform),
        DatabaseRole::Migrations => test.database().clone(),
    }
}
