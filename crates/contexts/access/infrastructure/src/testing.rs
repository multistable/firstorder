// SPDX-License-Identifier: Apache-2.0
//! What the tests of access's adapters and of the parts above them take, under the feature `testing`: a stand-in for an issuer, in [`issuer`]; and an empty database of access's shape, made by the store's test database of `firstorder-pg`, whose store runs as one of access's two database roles or as the migrations' database role, which owns the tables and makes an organisation, and held to the port's suite: the store of each organisation on it, its units, which the board's store would begin and finish, the unit bound to none in which an organisation is made, an organisation marked removed, one made with its members, the members that it keeps, an automation's actor, and the route (of an installation).
//!
//! The statements here are the tests' own, sent as text and not checked as the crate is built, as those of the store's own tests are.

pub mod issuer;

use std::future::Future;

use access_ports::Installation;
use access_ports::suite::Stores;
use jiff::Timestamp;
pub use pg::DatabaseRole;
use pg::{Bound, Database, Failure as Postgres, StoreDatabase, TestDatabase, Transaction, Unmade};
use uuid::Uuid;
use wire::Time;
use wire::access::OrganisationId;
use wire::board::ActorId;

use crate::{PostgresStore, migrate};

/// An empty database of its own on the tests' server, brought to access's shape, whose store runs as one of access's two database roles, or as the migrations' database role.
pub struct Empty {
    /// The database, and the database role that the store runs as.
    database: StoreDatabase,
}

impl Empty {
    /// Makes the database, runs access's migrations on it as the migrations' database role, and runs the store as the callers' database role, the default of [`StoreDatabase`], which serves every caller but the platform.
    ///
    /// # Errors
    ///
    /// [`Unmade::Server`] where the tests' server is not named or fails, and [`Unmade::Shape`] where a migration fails.
    pub async fn create() -> Result<Self, Unmade<access_ports::Failure>> {
        let made = StoreDatabase::create(TestDatabase::TIMEOUTS).await;
        Self::shaped(made.map_err(Unmade::Server)?).await
    }

    /// Makes the database, runs access's migrations on it as the migrations' database role, told access's two database roles, and runs the store as `role`.
    ///
    /// # Errors
    ///
    /// [`Unmade::Server`] where the tests' server is not named or fails, and [`Unmade::Shape`] where a migration fails.
    pub async fn create_as(role: DatabaseRole) -> Result<Self, Unmade<access_ports::Failure>> {
        let made = StoreDatabase::create_as(TestDatabase::TIMEOUTS, role).await;
        Self::shaped(made.map_err(Unmade::Server)?).await
    }

    /// Runs access's migrations on `database`, as its owner.
    async fn shaped(database: StoreDatabase) -> Result<Self, Unmade<access_ports::Failure>> {
        migrate(database.test().database(), TestDatabase::ROLES)
            .await
            .map_err(Unmade::Shape)?;
        Ok(Self { database })
    }

    /// Returns the database as `role` takes it, whichever the store runs as.
    #[must_use]
    pub fn as_role(&self, role: DatabaseRole) -> Database {
        self.database.as_role(role)
    }

    /// Returns the database as the migrations' database role takes it, for what only Postgres shows.
    #[must_use]
    pub const fn database(&self) -> &Database {
        self.database.test().database()
    }

    /// Returns the database as the store's database role takes it.
    #[must_use]
    pub const fn served(&self) -> &Database {
        self.database.served()
    }

    /// Returns the database as the store's database role takes it, bound to the organisation `id`, as [`crate::bound`] binds it.
    #[must_use]
    pub fn bound(&self, id: &OrganisationId) -> Bound {
        crate::bound(self.served().clone(), id)
    }

    /// Begins a unit bound to the organisation `id`, as the board's store of that organisation begins one, which reads the server's clock, so that a token, or a browser's sign-in, that is kept in it is live by the database's clock as it is read.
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

    /// Returns every member that the store keeps, each its organisation's id and its actor, in that order, as the migrations' database role reads them, which no row rule binds: a call of the store reads those of its own organisation alone.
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

    /// Keeps `actor` as an automation's in the organisation `id`, as the migrations' database role, and no id of the automation's, so that a store run as another keeps a token for it.
    ///
    /// # Errors
    ///
    /// The server's failure, where it was not kept.
    pub async fn keep_automation(
        &self,
        id: &OrganisationId,
        actor: ActorId,
    ) -> Result<(), Postgres> {
        let mut writing = self.database().begin().await?;
        sqlx::query("INSERT INTO actors (org, id, kind) VALUES ($1::text, $2, 'automation')")
            .bind(id.as_str())
            .bind(actor.as_uuid())
            .execute(writing.connection())
            .await
            .map_err(|error| Postgres::of(&error))?;
        writing.finish().await
    }

    /// Keeps the route of `installation`, as `organisation`'s, by hand, as the migrations' database role, which owns the table, since no call of the program keeps one yet. The change that binds an installation to an organisation brings that call, and then this goes.
    ///
    /// # Errors
    ///
    /// The server's failure, where it was not kept: [`Unique`](Postgres::Unique), where the installation has a route already.
    pub async fn keep_route(
        &self,
        installation: &Installation,
        organisation: &OrganisationId,
    ) -> Result<(), Postgres> {
        let mut writing = self.database().begin().await?;
        sqlx::query(
            "INSERT INTO routes (app, installation, organisation) VALUES ($1, $2, $3::text)",
        )
        .bind(installation.app().word())
        .bind(installation.id())
        .bind(organisation.as_str())
        .execute(writing.connection())
        .await
        .map_err(|error| Postgres::of(&error))?;
        writing.finish().await
    }

    /// Drops the database from the server.
    ///
    /// # Errors
    ///
    /// The server's failure, where it could not drop it.
    pub async fn remove(self) -> Result<(), Postgres> {
        self.database.remove().await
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

    /// Begins the unit as [`Empty::begin_now`] begins it.
    async fn begin_by_clock(&self, id: OrganisationId) -> Transaction {
        self.begin_now(&id)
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
        self.database.test().waiting()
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

    /// Keeps the automation's actor as [`Empty::keep_automation`] keeps it.
    async fn automation_in(&self, id: &OrganisationId, actor: ActorId) {
        self.keep_automation(id, actor)
            .await
            .expect("The server did not keep the automation.");
    }
}
