// SPDX-License-Identifier: Apache-2.0
//! An empty database of the flow's shape, made by the test database of `firstorder-pg` with the flow's two database roles, and what the suite asks of a store's tests: the store, its units and the cell's side run as the platform's database role, as which the engine is designed to run, or as the migrations' role, which owns the tables and which no row rule binds, as `serve` runs the store today.

use std::borrow::Cow;
use std::future::Future;
use std::num::{NonZeroU32, NonZeroU64};

use firstorder_flow_infrastructure::{HISTORY, PostgresCell, PostgresStore, migrate};
use flow_domain::{LEASE_SECONDS, LeaseNumber};
use flow_ports::Failure;
use flow_ports::suite::{ORGANISATION, Stores};
use jiff::Timestamp;
use pg::{
    Bound, Database, Failure as Postgres, Key, NotMade, TestDatabase, Timeouts, Transaction, Unmade,
};
use wire::Time;
use wire::access::OrganisationId;
use wire::board::Seq;

/// Which database role a store runs as: the platform's, or the migrations' role, which owns the tables.
#[derive(Clone, Copy, Debug)]
pub(crate) enum DatabaseRole {
    /// The platform's.
    Platform,
    /// The migrations' role, the test database's owner.
    Migrations,
}

/// An empty database of its own on the tests' server, made with the flow's two database roles, brought to the flow's shape or, made [`Empty::unshaped`], to none, with the store on it as the platform's database role, or as the migrations' role.
pub(crate) struct Empty {
    /// The database.
    test: TestDatabase,
    /// The database as the database role that the store runs as takes it.
    served: Database,
}

impl Empty {
    /// Makes an empty database on the tests' server, whose units wait and sit idle as [`TestDatabase::TIMEOUTS`] says, runs the flow's migrations on it as the migrations' role, told the two database roles, and runs the store as the platform's database role.
    pub(crate) async fn create() -> Result<Self, Unmade<Failure>> {
        Self::create_as(DatabaseRole::Platform).await
    }

    /// Makes an empty database on the tests' server, whose units wait and sit idle as [`TestDatabase::TIMEOUTS`] says, runs the flow's migrations on it as the migrations' role, told the two database roles, and runs the store as `role`.
    pub(crate) async fn create_as(role: DatabaseRole) -> Result<Self, Unmade<Failure>> {
        let empty = Self::made(TestDatabase::TIMEOUTS, role)
            .await
            .map_err(Unmade::Server)?;
        migrate(empty.database(), TestDatabase::ROLES)
            .await
            .map_err(Unmade::Shape)?;
        Ok(empty)
    }

    /// Makes an empty database on the tests' server with the flow's two database roles, whose units wait for a lock and sit idle as `timeouts` say, runs none of the flow's migrations on it, and runs the store as the platform's database role.
    pub(crate) async fn unshaped(timeouts: Timeouts) -> Result<Self, NotMade> {
        Self::made(timeouts, DatabaseRole::Platform).await
    }

    /// Makes an empty database on the tests' server with the flow's two database roles, whose units wait for a lock and sit idle as `timeouts` say, with the store on it as `role`. The test database makes the roles before it is handed out, so that a migration's grant to them comes after them.
    async fn made(timeouts: Timeouts, role: DatabaseRole) -> Result<Self, NotMade> {
        let roles = TestDatabase::ROLES;
        let test = TestDatabase::create_with(timeouts, &[roles.callers, roles.platform]).await?;
        let served = match role {
            DatabaseRole::Platform => test.as_role(roles.platform).unwrap(),
            DatabaseRole::Migrations => test.database().clone(),
        };
        Ok(Self { test, served })
    }

    /// Returns the database as the migrations' role takes it, which owns the tables, for what only Postgres shows.
    pub(crate) const fn database(&self) -> &Database {
        self.test.database()
    }

    /// Returns the database as the database role that the store runs as takes it.
    pub(crate) const fn served(&self) -> &Database {
        &self.served
    }

    /// Returns the database as the tests' superuser takes it, whom no rule binds, for a fault that a test plants, as [`TestDatabase::superuser`] says.
    pub(crate) const fn superuser(&self) -> &Database {
        self.test.superuser()
    }

    /// Returns the database as the callers' database role takes it.
    pub(crate) fn callers(&self) -> Database {
        self.test.as_role(TestDatabase::ROLES.callers).unwrap()
    }

    /// Returns another handle on the database, as the migrations' role, of one connection of its own: each of its units runs on one session, and none on a session of [`Empty::database`]'s.
    pub(crate) async fn alone(&self) -> Result<Database, Postgres> {
        self.test
            .connected(NonZeroU32::MIN, TestDatabase::TIMEOUTS)
            .await
    }

    /// Runs `statements`, the test's own, in one transaction, as the migrations' role, and keeps it, as [`TestDatabase::kept`] does.
    pub(crate) async fn kept(&self, statements: &'static str) -> Result<(), Postgres> {
        self.test.kept(statements).await
    }

    /// Runs `statements`, the test's own, in one transaction of the store's database role bound to the organisation `id`, as a writer of that organisation's rows that is not the store would, and keeps it.
    pub(crate) async fn kept_in(&self, id: &str, statements: &'static str) -> Result<(), Postgres> {
        let mut writing = bound(self.served(), &id.parse().unwrap()).begin().await?;
        sqlx::raw_sql(statements)
            .execute(writing.connection())
            .await
            .map_err(|error| Postgres::of(&error))?;
        writing.finish().await
    }

    /// Begins a transaction that holds the lock that a run of the flow's migrations takes first, named by their [`HISTORY`], as [`TestDatabase::hold`] takes it, until the transaction ends.
    pub(crate) async fn hold_migrations(&self) -> Result<Transaction, Postgres> {
        self.test.hold(HISTORY).await
    }

    /// Returns the version of each of the flow's migrations that the database's history holds, in order, as [`TestDatabase::versions`] reads them.
    pub(crate) async fn versions(&self) -> Result<Vec<i64>, Postgres> {
        self.test.versions(HISTORY).await
    }

    /// Returns the name of each table that the database holds, as [`TestDatabase::tables`] reads them.
    pub(crate) async fn tables(&self) -> Result<Vec<String>, Postgres> {
        self.test.tables().await
    }

    /// Drops the database from the server.
    pub(crate) async fn remove(self) -> Result<(), Postgres> {
        self.test.remove().await
    }
}

/// Returns `database` bound to the organisation `id`, by its id as its key.
pub(crate) fn bound(database: &Database, id: &OrganisationId) -> Bound {
    Bound::new(database.clone(), Key::read(id.as_str()).unwrap())
}

/// Returns the code of the database's error `error`, where it has one.
pub(crate) fn code(error: &sqlx::Error) -> Option<String> {
    error.as_database_error()?.code().map(Cow::into_owned)
}

/// Returns `database` bound to the suite's organisation, whose store and units [`Stores::store`] and [`Stores::begin`] give: for a unit on a handle of the test's own.
pub(crate) fn ours(database: &Database) -> Bound {
    Bound::new(database.clone(), Key::read(ORGANISATION).unwrap())
}

impl Stores for Empty {
    type Store = PostgresStore;
    type Cell = PostgresCell;

    fn store_of(&self, id: &OrganisationId) -> PostgresStore {
        PostgresStore::new(bound(self.served(), id))
    }

    /// The cell's side as the database role that the store runs as, on a database bound to none.
    fn cell(&self, at: Time) -> PostgresCell {
        PostgresCell::new(self.served().fixed(Timestamp::from(at).as_microsecond()))
    }

    async fn begin_in(&self, id: OrganisationId, at: Time) -> Transaction {
        let micros = Timestamp::from(at).as_microsecond();
        bound(self.served(), &id)
            .fixed(micros)
            .begin()
            .await
            .unwrap()
    }

    async fn unbound(&self) -> Transaction {
        self.served().begin().await.unwrap()
    }

    /// Claims the lease as the store's database role, by the statement of the store's own claim.
    async fn claiming(&self, at: Time) -> (Transaction, LeaseNumber) {
        let mut claiming = self.served().begin().await.unwrap();
        let until = Timestamp::from(at.plus_seconds(LEASE_SECONDS));
        let engine: i64 = sqlx::query_scalar(
            "UPDATE fleet SET engine = nextval('leases'),
                until = timestamptz 'epoch' + $1 * interval '1 microsecond'
            RETURNING engine",
        )
        .bind(until.as_microsecond())
        .fetch_one(claiming.connection())
        .await
        .unwrap();
        let number = NonZeroU64::new(engine.try_into().unwrap()).unwrap();
        (claiming, LeaseNumber::new(number))
    }

    /// Keeps the place as the store's database role, in a transaction bound to the organisation `id`, as a writer that is not the engine would.
    async fn keep_place(&self, id: &OrganisationId, through: Seq) {
        let mut writing = bound(self.served(), id).begin().await.unwrap();
        sqlx::query(
            "INSERT INTO places (org, followed) VALUES ($1, $2)
            ON CONFLICT (org) DO UPDATE SET followed = EXCLUDED.followed",
        )
        .bind(id.as_str())
        .bind(i64::try_from(through.get().get()).unwrap())
        .execute(writing.connection())
        .await
        .unwrap();
        writing.finish().await.unwrap();
    }

    async fn finish(&self, unit: Transaction) {
        unit.finish().await.unwrap();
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
}
