// SPDX-License-Identifier: Apache-2.0
//! What the tests of access's application take of its store, under the feature `testing`: an empty database of access's shape, the store on it, its units, which the board's store would begin and finish, and an organisation marked removed.

use pg::{Failure as Postgres, NotMade, TestDatabase, Transaction};
use wire::access::OrganisationId;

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

    /// Returns the store on the database, whose units read the server's clock.
    #[must_use]
    pub fn store(&self) -> PostgresStore {
        PostgresStore::new(self.test.database().clone())
    }

    /// Begins a unit, as the board's store begins one, which reads the server's clock.
    ///
    /// # Errors
    ///
    /// The server's failure, where no unit could be begun.
    pub async fn begin(&self) -> Result<Transaction, Postgres> {
        self.test.database().begin().await
    }

    /// Begins a unit whose one time is `micros`, in microseconds since the Unix epoch, as a unit of a store whose clock a test fixed reads it, so that a test keeps a token that has ended by the server's clock.
    ///
    /// # Errors
    ///
    /// The server's failure, where no unit could be begun.
    pub async fn begin_at(&self, micros: i64) -> Result<Transaction, Postgres> {
        self.test.database().fixed(micros).begin().await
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

    /// Drops the database from the server.
    ///
    /// # Errors
    ///
    /// The server's failure, where it could not drop it.
    pub async fn remove(self) -> Result<(), Postgres> {
        self.test.remove().await
    }
}
