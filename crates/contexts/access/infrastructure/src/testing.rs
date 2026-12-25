// SPDX-License-Identifier: Apache-2.0
//! What the tests of access's application take of its store, under the feature `testing`: an empty database of access's shape, the store of the tests' organisation on it, its units, which the board's store would begin and finish, the unit bound to none in which the organisation is made, an organisation marked removed, and the members that it keeps.

use pg::{Failure as Postgres, NotMade, TestDatabase, Transaction};
use uuid::Uuid;
use wire::access::OrganisationId;
use wire::board::ActorId;

use crate::{DatabaseRoles, PostgresStore, migrate};

/// An empty database of its own on the tests' server, brought to access's shape.
pub struct Empty {
    /// The database.
    test: TestDatabase,
}

/// Why an empty database was not given: the tests' server was not reached, or access's migrations did not run on it.
#[derive(Debug)]
pub enum Unmade {
    /// The tests' server was not reached, as the sentence of `firstorder-pg` says.
    Server(NotMade),
    /// Access's migrations did not run on it.
    Shape(access_ports::Failure),
}

impl Empty {
    /// Makes an empty database on the tests' server, and runs access's migrations on it, which name the migrations' role, whom its store runs as, for both of access's database roles.
    ///
    /// # Errors
    ///
    /// [`Unmade::Server`] where the tests' server is not named or fails, and [`Unmade::Shape`] where a migration fails.
    pub async fn create() -> Result<Self, Unmade> {
        let test = TestDatabase::create(TestDatabase::TIMEOUTS)
            .await
            .map_err(Unmade::Server)?;
        let role = test.database().role();
        let roles = DatabaseRoles {
            callers: &role,
            platform: &role,
        };
        migrate(test.database(), roles)
            .await
            .map_err(Unmade::Shape)?;
        Ok(Self { test })
    }

    /// Returns the store of the tests' organisation, whose id is the test database's key, `test`, on the database, whose reads read the server's clock.
    #[must_use]
    pub fn store(&self) -> PostgresStore {
        PostgresStore::new(self.test.bound())
    }

    /// Begins a unit bound to the tests' organisation, as the board's store of that organisation begins one, which reads the server's clock.
    ///
    /// # Errors
    ///
    /// The server's failure, where no unit could be begun.
    pub async fn begin(&self) -> Result<Transaction, Postgres> {
        self.test.bound().begin().await
    }

    /// Begins a unit bound to the tests' organisation whose one time is `micros`, in microseconds since the Unix epoch, as a unit of a store whose clock a test fixed reads it, so that a test keeps a token that has ended by the server's clock.
    ///
    /// # Errors
    ///
    /// The server's failure, where no unit could be begun.
    pub async fn begin_at(&self, micros: i64) -> Result<Transaction, Postgres> {
        self.test.bound().fixed(micros).begin().await
    }

    /// Begins a unit bound to no organisation, as [`begin`](crate::begin) does, in which an organisation is made.
    ///
    /// # Errors
    ///
    /// The store's failure, where no unit could be begun.
    pub async fn unbound(&self) -> Result<Transaction, access_ports::Failure> {
        crate::begin(self.test.database()).await
    }

    /// Keeps all that `unit` wrote, as the board's store finishes a unit.
    ///
    /// # Errors
    ///
    /// The server's failure, where the unit was not kept.
    pub async fn finish(&self, unit: Transaction) -> Result<(), Postgres> {
        unit.finish().await
    }

    /// Marks the organisation `id` removed, at the server's clock, as no call of the store does yet, and answers whether the store kept one of `id` to mark.
    ///
    /// # Errors
    ///
    /// The server's failure, where it was not marked.
    pub async fn removed(&self, id: &OrganisationId) -> Result<bool, Postgres> {
        let mut writing = self.test.database().begin().await?;
        let marked =
            sqlx::query("UPDATE organisations SET removed = clock_timestamp() WHERE id = $1::text")
                .bind(id.as_str())
                .execute(writing.connection())
                .await
                .map_err(|error| Postgres::of(&error))?;
        writing.finish().await?;
        Ok(marked.rows_affected() == 1)
    }

    /// Returns every member that the store keeps, each its organisation's id and its actor, in that order, as the migrations' role reads them, which no row rule binds: no call of the store reads them yet.
    ///
    /// # Errors
    ///
    /// The server's failure, where they were not read.
    pub async fn members(&self) -> Result<Vec<(String, ActorId)>, Postgres> {
        let mut reading = self.test.database().begin().await?;
        let rows: Vec<(String, Uuid)> =
            sqlx::query_as("SELECT org::text, actor FROM members ORDER BY org, actor")
                .fetch_all(reading.connection())
                .await
                .map_err(|error| Postgres::of(&error))?;
        reading.finish().await?;
        Ok(rows
            .into_iter()
            .map(|(org, actor)| (org, ActorId::from_uuid(actor)))
            .collect())
    }

    /// Drops the database from the server.
    ///
    /// # Errors
    ///
    /// The server's failure, where it could not drop it.
    pub async fn remove(self) -> Result<(), Postgres> {
        self.test.remove().await
    }
}
