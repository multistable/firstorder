// SPDX-License-Identifier: Apache-2.0
//! An empty database of the flow's shape, made by the store's test database of `firstorder-pg`, and what the suite asks of a store's tests: the store, its units, the attempts' side, the effects' side and the cell's side run as the platform's database role, as which the engine runs, the pools' side, the turn hosts' and the readers' as the callers', or each as the migrations' database role, which owns the tables and which no row rule binds.

use std::future::Future;
use std::num::{NonZeroU32, NonZeroU64};
use std::time::Duration;

use firstorder_flow_infrastructure::{
    HISTORY, PostgresAttempts, PostgresCell, PostgresEffects, PostgresPools, PostgresStore, migrate,
};
use flow_domain::{LEASE_SECONDS, LeaseNumber, Pause, Pool};
use flow_ports::suite::{ORGANISATION, Stores, signed};
use flow_ports::{Failure, Pools};
use jiff::Timestamp;
pub(crate) use pg::DatabaseRole;
use pg::{
    Bound, Database, Failure as Postgres, Key, NotMade, StoreDatabase, TestDatabase, Timeouts,
    Transaction, Unmade, Unmigrated,
};
use sqlx::migrate::Migrator;
use wire::Time;
use wire::access::OrganisationId;
use wire::board::{CardId, Seq};
use wire::flow::{TurnNumber, WorkOrder};

/// An empty database of its own on the tests' server, brought to the flow's shape or, made [`Empty::unshaped`], to none, with the store on it as the database role that a test names, the platform's where it names none.
pub(crate) struct Empty {
    /// The database, and the database role that the store runs as.
    database: StoreDatabase,
    /// The database role that a unit which answers a turn host, or a reader, runs as: the callers', but the migrations' where the store runs as that one.
    answers: DatabaseRole,
}

impl Empty {
    /// Makes an empty database on the tests' server, whose units wait and sit idle as [`TestDatabase::TIMEOUTS`] says, runs the flow's migrations on it as the migrations' database role, told the two database roles, and runs the store as the platform's database role: named, since the engine, which calls the store and its cell's side, runs as that role, and the default of [`StoreDatabase`] is the callers'.
    pub(crate) async fn create() -> Result<Self, Unmade<Failure>> {
        Self::create_as(DatabaseRole::Platform).await
    }

    /// Makes an empty database on the tests' server, whose units wait and sit idle as [`TestDatabase::TIMEOUTS`] says, runs the flow's migrations on it as the migrations' database role, told the two database roles, and runs the store as `role`.
    pub(crate) async fn create_as(role: DatabaseRole) -> Result<Self, Unmade<Failure>> {
        let database = StoreDatabase::create_as(TestDatabase::TIMEOUTS, role)
            .await
            .map_err(Unmade::Server)?;
        migrate(database.test().database(), TestDatabase::ROLES)
            .await
            .map_err(Unmade::Shape)?;
        let answers = match role {
            DatabaseRole::Migrations => DatabaseRole::Migrations,
            DatabaseRole::Platform | DatabaseRole::Callers => DatabaseRole::Callers,
        };
        Ok(Self { database, answers })
    }

    /// Makes an empty database on the tests' server, whose units wait for a lock and sit idle as `timeouts` say, runs none of the flow's migrations on it, and runs the store as the platform's database role.
    pub(crate) async fn unshaped(timeouts: Timeouts) -> Result<Self, NotMade> {
        let database = StoreDatabase::create_as(timeouts, DatabaseRole::Platform).await?;
        let answers = DatabaseRole::Callers;
        Ok(Self { database, answers })
    }

    /// Makes a database as [`Empty::create`] does, on which units that wait for each other are told so, by the server, before a wait runs out: it looks for a deadlock once a wait has lasted 500 ms, and a unit waits for a lock for longer than a test runs.
    pub(crate) async fn tying() -> Result<Self, Unmade<Failure>> {
        let timeouts = Timeouts {
            lock: Duration::from_mins(1),
            idle: TestDatabase::TIMEOUTS.idle,
        };
        let empty = Self::unshaped(timeouts).await.map_err(Unmade::Server)?;
        migrate(empty.database(), TestDatabase::ROLES)
            .await
            .map_err(Unmade::Shape)?;
        let mut setting = empty.superuser().begin().await.unwrap();
        sqlx::raw_sql(
            "DO $$ BEGIN
                EXECUTE format('ALTER DATABASE %I SET deadlock_timeout = ''500ms''', current_database());
            END $$",
        )
        .execute(setting.connection())
        .await
        .unwrap();
        setting.finish().await.unwrap();
        Ok(empty)
    }

    /// Runs the flow's migrations below `first` on the database, under their history, told its two database roles, as a release before `first` did.
    pub(crate) async fn migrated_below(&self, first: i64) -> Result<(), Unmigrated> {
        self.migrated_by(|version| version < first).await
    }

    /// Runs the flow's migrations but the one numbered `left_out` on the database, under their history, told its two database roles, as a release that had those after it and not that one did.
    pub(crate) async fn migrated_without(&self, left_out: i64) -> Result<(), Unmigrated> {
        self.migrated_by(|version| version != left_out).await
    }

    /// Runs, on the database, each of the flow's migrations of whose version `holds` answers so, under their history, told its two database roles.
    async fn migrated_by(&self, holds: impl Fn(i64) -> bool) -> Result<(), Unmigrated> {
        let every = sqlx::migrate!();
        let some = every.iter().filter(|one| holds(one.version)).cloned();
        let some = Migrator::with_migrations(some.collect());
        let told = TestDatabase::ROLES.told();
        pg::migrate(self.database(), HISTORY, some, &told).await
    }

    /// Returns the database as the migrations' database role takes it, which owns the tables, for what only Postgres shows.
    pub(crate) const fn database(&self) -> &Database {
        self.database.test().database()
    }

    /// Returns the database as the database role that the store runs as takes it.
    pub(crate) const fn served(&self) -> &Database {
        self.database.served()
    }

    /// Returns the database as the tests' superuser takes it, whom no rule binds, for a fault that a test plants, as [`TestDatabase::superuser`] says.
    pub(crate) const fn superuser(&self) -> &Database {
        self.database.test().superuser()
    }

    /// Returns the database as the callers' database role takes it.
    pub(crate) fn callers(&self) -> Database {
        self.database.as_role(DatabaseRole::Callers)
    }

    /// Returns another handle on the database, as the migrations' database role, of one connection of its own: each of its units runs on one session, and none on a session of [`Empty::database`]'s.
    pub(crate) async fn alone(&self) -> Result<Database, Postgres> {
        self.database
            .test()
            .connected(NonZeroU32::MIN, TestDatabase::TIMEOUTS)
            .await
    }

    /// Runs `statements`, the test's own, in one transaction, as the migrations' database role, and keeps it, as [`TestDatabase::kept`] does.
    pub(crate) async fn kept(&self, statements: &'static str) -> Result<(), Postgres> {
        self.database.test().kept(statements).await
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
        self.database.test().hold(HISTORY).await
    }

    /// Returns the version of each of the flow's migrations that the database's history holds, in order, as [`TestDatabase::versions`] reads them.
    pub(crate) async fn versions(&self) -> Result<Vec<i64>, Postgres> {
        self.database.test().versions(HISTORY).await
    }

    /// Keeps in the flow's history a migration one past the last that it holds, as [`TestDatabase::keep_a_later_migration`] does.
    pub(crate) async fn keep_a_later_migration(&self) -> Result<(), Postgres> {
        self.database.test().keep_a_later_migration(HISTORY).await
    }

    /// Returns the name of each table that the database holds, as [`TestDatabase::tables`] reads them.
    pub(crate) async fn tables(&self) -> Result<Vec<String>, Postgres> {
        self.database.test().tables().await
    }

    /// Drops the database from the server.
    pub(crate) async fn remove(self) -> Result<(), Postgres> {
        self.database.remove().await
    }
}

/// Returns `database` bound to the organisation `id`, by its id as its key.
pub(crate) fn bound(database: &Database, id: &OrganisationId) -> Bound {
    Bound::new(database.clone(), Key::read(id.as_str()).unwrap())
}

/// Returns `database` bound to the suite's organisation, whose store and units [`Stores::store`] and [`Stores::begin`] give: for a unit on a handle of the test's own.
pub(crate) fn ours(database: &Database) -> Bound {
    bound(database, &ORGANISATION.parse().unwrap())
}

/// Returns what `statement`, the test's own, reads: one text a row, as the migrations' database role, which no row rule binds.
pub(crate) async fn texts(empty: &Empty, statement: &'static str) -> Vec<String> {
    let mut reading = empty.database().begin().await.unwrap();
    sqlx::query_scalar(statement)
        .fetch_all(reading.connection())
        .await
        .unwrap()
}

impl Stores for Empty {
    type Store = PostgresStore;
    type Cell = PostgresCell;
    type Pools = PostgresPools;
    type Attempts = PostgresAttempts;
    type TurnHosts = PostgresAttempts;
    type Readers = PostgresAttempts;
    type Effects = PostgresEffects;

    fn store_of(&self, id: &OrganisationId) -> PostgresStore {
        PostgresStore::new(bound(self.served(), id))
    }

    fn pools_of(&self, id: &OrganisationId) -> PostgresPools {
        PostgresPools::new(bound(self.served(), id))
    }

    fn attempts_of(&self, id: &OrganisationId) -> PostgresAttempts {
        PostgresAttempts::new(bound(self.served(), id))
    }

    fn hosts_of(&self, id: &OrganisationId) -> PostgresAttempts {
        PostgresAttempts::new(bound(&self.database.as_role(self.answers), id))
    }

    fn readers_of(&self, id: &OrganisationId) -> PostgresAttempts {
        self.hosts_of(id)
    }

    async fn begin_for_a_host(&self, id: &OrganisationId) -> Transaction {
        let answering = bound(&self.database.as_role(self.answers), id);
        answering.begin().await.unwrap()
    }

    fn effects_of(&self, id: &OrganisationId) -> PostgresEffects {
        PostgresEffects::new(bound(self.served(), id))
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
        .bind(i64::from(through))
        .execute(writing.connection())
        .await
        .unwrap();
        writing.finish().await.unwrap();
    }

    /// Keeps the pool as the callers' database role, by the pools' side.
    async fn make_pool(&self, id: &OrganisationId, pool: &Pool) {
        let callers = bound(&self.callers(), id);
        let unit = callers.begin().await.unwrap();
        let kept = PostgresPools::new(callers).keep_pool(unit, pool).await;
        kept.unwrap().unwrap().finish().await.unwrap();
    }

    /// Keeps the pause as the callers' database role, by the pools' side.
    async fn make_pause(&self, id: &OrganisationId, pause: Option<&Pause>) {
        let callers = bound(&self.callers(), id);
        let unit = callers.begin().await.unwrap();
        let pools = PostgresPools::new(callers);
        let (unit, _) = pools.lock_organisation(unit).await.unwrap();
        let kept = pools.keep_pause(unit, pause).await.unwrap();
        kept.finish().await.unwrap();
    }

    /// Offers the attempt as the platform's database role, in a transaction bound to the order's organisation: what the attempts' side writes of an offer, and then of its signature.
    async fn make_offer(&self, order: &WorkOrder, at: Time) {
        let platform = self.database.as_role(DatabaseRole::Platform);
        let mut writing = bound(&platform, &order.org).begin().await.unwrap();
        let kind = serde_json::to_value(&order.kind).unwrap();
        let signed = signed(order);
        sqlx::query(
            "INSERT INTO attempts (org, card, turn, attempt, kind, pool, work_order, offered_at, signed_by, signature)
            VALUES ($1, $2, $3, $4, $5, $6, $7::text::json, timestamptz 'epoch' + $8 * interval '1 microsecond', $9, $10)",
        )
        .bind(order.org.as_str())
        .bind(order.card.as_uuid())
        .bind(i64::from(order.turn.get().get()))
        .bind(i64::from(order.attempt.get().get()))
        .bind(kind.as_str().unwrap())
        .bind(order.pool.as_str())
        .bind(signed.text)
        .bind(Timestamp::from(at).as_microsecond())
        .bind(signed.key)
        .bind(signed.signature)
        .execute(writing.connection())
        .await
        .unwrap();
        writing.finish().await.unwrap();
    }

    /// Claims the attempt as the callers' database role, in a transaction bound to the organisation `id`: what the pools' side writes of a claim, but its time, which is the offer's.
    async fn take_attempt(&self, id: &OrganisationId, card: CardId, turn: TurnNumber) {
        let mut writing = bound(&self.callers(), id).begin().await.unwrap();
        let claimed = sqlx::query(
            "UPDATE attempts SET runner = 'one', heard_at = offered_at
            WHERE org = $1 AND card = $2 AND turn = $3 AND runner IS NULL",
        )
        .bind(id.as_str())
        .bind(card.as_uuid())
        .bind(i64::from(turn.get().get()))
        .execute(writing.connection())
        .await
        .unwrap();
        writing.finish().await.unwrap();
        assert_eq!(claimed.rows_affected(), 1, "no offer to claim");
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
        self.database.test().waiting()
    }
}
