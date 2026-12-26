// SPDX-License-Identifier: Apache-2.0
//! What the tests of access's store and of its application take of it, under the feature `testing`: an empty database of access's shape, made by the test database of `firstorder-pg` with access's two database roles, whose store runs as one of the two or as the migrations' database role, and held to the port's suite: the store of each organisation on it, its units, which the board's store would begin and finish, the unit bound to none in which an organisation is made, an organisation marked removed, one made with its members, and the members that it keeps.
//!
//! The statements here are the tests' own, sent as text and not checked as the crate is built, as those of the store's own tests are.

use std::future::Future;

use access_ports::suite::Stores;
use jiff::Timestamp;
use pg::{Bound, Database, Failure as Postgres, TestDatabase, Transaction, Unmade};
use uuid::Uuid;
use wire::Time;
use wire::access::OrganisationId;
use wire::board::ActorId;

use crate::{PostgresStore, migrate};

/// Which database role a store runs as: one of access's two, or the migrations' database role, which owns the tables and makes an organisation.
#[derive(Clone, Copy, Debug)]
pub enum DatabaseRole {
    /// The callers'.
    Callers,
    /// The platform's.
    Platform,
    /// The migrations' database role, the test database's owner.
    Migrations,
}

/// An empty database of its own on the tests' server, brought to access's shape, whose store runs as one of access's two database roles, or as the migrations' database role.
pub struct Empty {
    /// The database.
    test: TestDatabase,
    /// The database as the database role that the store runs as takes it.
    served: Database,
}

impl Empty {
    /// Makes the database, runs access's migrations on it as the migrations' database role, and runs the store as the callers' database role, which serves every caller but the platform.
    ///
    /// # Errors
    ///
    /// [`Unmade::Server`] where the tests' server is not named or fails, and [`Unmade::Shape`] where a migration fails.
    pub async fn create() -> Result<Self, Unmade<access_ports::Failure>> {
        Self::create_as(DatabaseRole::Callers).await
    }

    /// Makes the database with access's two database roles, runs access's migrations on it as the migrations' database role, told the two, and runs the store as `role`. The test database makes the roles before it is handed out, so that a migration's grant to them comes after them.
    ///
    /// # Errors
    ///
    /// [`Unmade::Server`] where the tests' server is not named or fails, and [`Unmade::Shape`] where a migration fails.
    pub async fn create_as(role: DatabaseRole) -> Result<Self, Unmade<access_ports::Failure>> {
        let roles = TestDatabase::ROLES;
        let test =
            TestDatabase::create_with(TestDatabase::TIMEOUTS, &[roles.callers, roles.platform])
                .await
                .map_err(Unmade::Server)?;
        migrate(test.database(), roles)
            .await
            .map_err(Unmade::Shape)?;
        let served = taken(&test, role);
        Ok(Self { test, served })
    }

    /// Returns the database as `role` takes it, whichever the store runs as.
    ///
    /// # Panics
    ///
    /// Never: the test database is made with both of access's database roles.
    #[must_use]
    pub fn as_role(&self, role: DatabaseRole) -> Database {
        taken(&self.test, role)
    }

    /// Returns the database as the migrations' database role takes it, for what only Postgres shows.
    #[must_use]
    pub const fn database(&self) -> &Database {
        self.test.database()
    }

    /// Returns the database as the store's database role takes it.
    #[must_use]
    pub const fn served(&self) -> &Database {
        &self.served
    }

    /// Returns the database as the store's database role takes it, bound to the organisation `id`, as [`crate::bound`] binds it.
    #[must_use]
    pub fn bound(&self, id: &OrganisationId) -> Bound {
        crate::bound(self.served.clone(), id)
    }

    /// Begins a unit bound to the organisation `id`, as the board's store of that organisation begins one, which reads the server's clock, so that a token kept in it is live by the database's clock as it is read.
    ///
    /// # Errors
    ///
    /// The server's failure, where no unit could be begun.
    pub async fn begin_now(&self, id: &OrganisationId) -> Result<Transaction, Postgres> {
        self.bound(id).begin().await
    }

    /// Begins a unit bound to the organisation `id` whose one time is `micros`, in microseconds since the Unix epoch, as a unit of a store whose clock a test fixed reads it, so that a test keeps a token that has ended by the server's clock.
    ///
    /// # Errors
    ///
    /// The server's failure, where no unit could be begun.
    pub async fn begin_at(
        &self,
        id: &OrganisationId,
        micros: i64,
    ) -> Result<Transaction, Postgres> {
        self.bound(id).fixed(micros).begin().await
    }

    /// Marks the organisation `id` removed, at the database's clock, as the migrations' database role, as no call of the store does yet, and answers whether the store kept one of `id` to mark.
    ///
    /// # Errors
    ///
    /// The server's failure, where it was not marked.
    pub async fn mark_removed(&self, id: &OrganisationId) -> Result<bool, Postgres> {
        let mut writing = self.database().begin().await?;
        let marked = sqlx::query("UPDATE organisations SET removed = now() WHERE id = $1::text")
            .bind(id.as_str())
            .execute(writing.connection())
            .await
            .map_err(|error| Postgres::of(&error))?;
        writing.finish().await?;
        Ok(marked.rows_affected() == 1)
    }

    /// Keeps the organisation `id`, where the store keeps none of it, and each of `actors`, which it keeps, as its member, as the migrations' database role, which alone may: so that a store run as another has members to keep a grant for.
    ///
    /// # Errors
    ///
    /// The server's failure, where they were not kept.
    pub async fn keep_members(
        &self,
        id: &OrganisationId,
        actors: &[ActorId],
    ) -> Result<(), Postgres> {
        let mut writing = self.database().begin().await?;
        sqlx::query(
            "INSERT INTO organisations (id, made) VALUES ($1::text, now()) ON CONFLICT DO NOTHING",
        )
        .bind(id.as_str())
        .execute(writing.connection())
        .await
        .map_err(|error| Postgres::of(&error))?;
        let actors: Vec<Uuid> = actors.iter().map(|actor| actor.as_uuid()).collect();
        sqlx::query("INSERT INTO members (org, actor) SELECT $1::text, unnest($2)")
            .bind(id.as_str())
            .bind(&actors)
            .execute(writing.connection())
            .await
            .map_err(|error| Postgres::of(&error))?;
        writing.finish().await
    }

    /// Returns every member that the store keeps, each its organisation's id and its actor, in that order, as the migrations' database role reads them, which no row rule binds: no call of the store reads them yet.
    ///
    /// # Errors
    ///
    /// The server's failure, where they were not read.
    pub async fn members(&self) -> Result<Vec<(String, ActorId)>, Postgres> {
        let mut reading = self.database().begin().await?;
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

/// Returns `test` as `role` takes it.
#[expect(
    clippy::expect_used,
    reason = "the test database is made with both of access's database roles, and a test fails where one is not"
)]
fn taken(test: &TestDatabase, role: DatabaseRole) -> Database {
    match role {
        DatabaseRole::Callers => test
            .as_role(TestDatabase::ROLES.callers)
            .expect("The test database was made with the callers' database role."),
        DatabaseRole::Platform => test
            .as_role(TestDatabase::ROLES.platform)
            .expect("The test database was made with the platform's database role."),
        DatabaseRole::Migrations => test.database().clone(),
    }
}

/// What the port's suite asks of the store's tests, on the empty database. A clause has no failure of its own to give, so where the server fails, the clause fails where it stands.
#[expect(
    clippy::expect_used,
    reason = "a clause of the suite fails where the server under it fails, as a test does"
)]
impl Stores for Empty {
    type Store = PostgresStore;

    fn store_of(&self, id: &OrganisationId) -> PostgresStore {
        PostgresStore::new(self.bound(id))
    }

    async fn begin_in(&self, id: OrganisationId, at: Time) -> Transaction {
        let micros = Timestamp::from(at).as_microsecond();
        self.begin_at(&id, micros)
            .await
            .expect("The server did not begin a unit.")
    }

    async fn unbound(&self) -> Transaction {
        crate::begin(self.served())
            .await
            .expect("The server did not begin a unit bound to none.")
    }

    async fn finish(&self, unit: Transaction) {
        unit.finish()
            .await
            .expect("The server did not keep the unit.");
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

    /// Marks the organisation removed as [`Empty::mark_removed`] marks it, by the database's clock.
    async fn removed(&self, id: &OrganisationId) {
        let marked = self
            .mark_removed(id)
            .await
            .expect("The server did not mark the organisation.");
        assert!(marked, "no organisation `{id}` was marked");
    }

    /// Keeps the organisation and its members as [`Empty::keep_members`] keeps them.
    async fn members_in(&self, id: &OrganisationId, actors: &[ActorId]) {
        self.keep_members(id, actors)
            .await
            .expect("The server did not keep the members.");
    }
}
