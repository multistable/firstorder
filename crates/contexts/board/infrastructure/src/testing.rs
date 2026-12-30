// SPDX-License-Identifier: Apache-2.0
//! What the tests of the board's store, of the contexts above and of the host take of it, under the feature `testing`: an empty database of the board's shape, or of none, made by the store's test database of `firstorder-pg` and held to the port's suite, whose store runs as the callers' database role unless a test names another, and which each database role takes too; and the means to end a process of the tests in the middle of a unit ([`ended`]).
//!
//! The statements here are the tests' own, sent as text and not checked as the crate is built, as those of the store's own tests are.

mod ended;

use std::future::Future;
use std::num::{NonZeroU16, NonZeroU32};
use std::process::Command;

use board_domain::chain::KeptLine;
use board_ports::suite::{ByHand, Stores};
use board_ports::{Failure, Store};
use jiff::Timestamp;
pub use pg::DatabaseRole;
use pg::{
    Bound, Failure as Postgres, Key, NotMade, StoreDatabase, TestDatabase, Timeouts, Transaction,
    Unmade,
};
use sqlx::migrate::Migrator;
use wire::Time;
use wire::access::OrganisationId;
use wire::board::{ActorId, CardId, PolicyNumber, Spot};
use wire::policy::default_policy;

pub use self::ended::{Child, Held, Lock, Run, run};
use crate::failures::{of, read};
use crate::lines::{number, organisation, seq};
use crate::log::{self, Salts};
use crate::{HISTORY, NotMigrated, PostgresCell, PostgresStore, migrate};

/// An empty database of its own on the tests' server, brought to the board's shape or, made [`Empty::unshaped`], to none, with the store on it, which runs as the callers' database role unless the test names another.
pub struct Empty {
    /// The database, and the database role that the store runs as.
    database: StoreDatabase,
    /// The database as the database role that the cell's side of the store runs as takes it.
    across: pg::Database,
    /// The salts of the lines that its stores write, counted across them all, so that no two lines of a test carry one.
    salts: Salts,
}

impl Empty {
    /// Makes an empty database on the tests' server, and runs the board's migrations on it as the migrations' database role, told the board's two database roles; the store runs as the callers' database role, the default of [`StoreDatabase`], and the cell's side as [`Empty::create_as`] says.
    ///
    /// # Errors
    ///
    /// [`Unmade::Server`] where the tests' server is not named or fails, and [`Unmade::Shape`] where a migration fails.
    pub async fn create() -> Result<Self, Unmade<NotMigrated>> {
        let made = Self::unshaped(TestDatabase::TIMEOUTS).await;
        made.map_err(Unmade::Server)?.shaped().await
    }

    /// Makes an empty database on the tests' server, and runs the board's migrations on it as the migrations' database role, told the board's two database roles; the store runs as `role`, its units, those of the store of another organisation and those bound to none alike. The cell's side runs as the platform's database role, which reads every head by the row rule's read across organisations, or, where the store runs as the migrations' database role, as that one.
    ///
    /// A clause that holds organisations apart runs as the callers' database role, which holds that the grants serve the store's calls and that the row rule keeps the rows apart, and again as the migrations', which holds that the store's own statements do, which name their organisation. A clause that keeps a line of the engine's kinds is refused it as the callers' database role; and the platform's keeps no card and no policy, so that no clause that makes one runs as it.
    ///
    /// # Errors
    ///
    /// [`Unmade::Server`] where the tests' server is not named or fails, and [`Unmade::Shape`] where a migration fails.
    pub async fn create_as(role: DatabaseRole) -> Result<Self, Unmade<NotMigrated>> {
        let made = StoreDatabase::create_as(TestDatabase::TIMEOUTS, role).await;
        let across = match role {
            DatabaseRole::Callers | DatabaseRole::Platform => DatabaseRole::Platform,
            DatabaseRole::Migrations => DatabaseRole::Migrations,
        };
        Self::over(made.map_err(Unmade::Server)?, across)
            .shaped()
            .await
    }

    /// Makes an empty database on the tests' server, whose units wait for a lock and sit idle as `timeouts` say, and runs none of the board's migrations on it: the store runs as [`Empty::create`] says.
    ///
    /// # Errors
    ///
    /// Where the tests' server is not named or fails, as the sentence of `firstorder-pg` says.
    pub async fn unshaped(timeouts: Timeouts) -> Result<Self, NotMade> {
        let database = StoreDatabase::create(timeouts).await?;
        Ok(Self::over(database, DatabaseRole::Platform))
    }

    /// Returns `database` with the store on it, whose cell's side runs as `across`.
    fn over(database: StoreDatabase, across: DatabaseRole) -> Self {
        let across = database.as_role(across);
        Self {
            database,
            across,
            salts: Salts::counted(),
        }
    }

    /// Runs the board's migrations on the database, as its owner.
    async fn shaped(self) -> Result<Self, Unmade<NotMigrated>> {
        migrate(self.database(), TestDatabase::ROLES)
            .await
            .map_err(Unmade::Shape)?;
        Ok(self)
    }

    /// Runs the board's migrations below `first` on the database, under their history, told its two database roles, as a release before `first` did.
    ///
    /// # Errors
    ///
    /// Why they did not run, as `firstorder-pg`'s `migrate` says.
    pub async fn migrated_below(&self, first: i64) -> Result<(), pg::Unmigrated> {
        let every = sqlx::migrate!();
        let before = every.iter().filter(|one| one.version < first).cloned();
        let before = Migrator::with_migrations(before.collect());
        let told = TestDatabase::ROLES.told();
        pg::migrate(self.database(), HISTORY, before, &told).await
    }

    /// Returns the database as the migrations' database role takes it, which owns the tables, for what only Postgres shows.
    #[must_use]
    pub const fn database(&self) -> &pg::Database {
        self.database.test().database()
    }

    /// Returns the database bound to the tests' key, as the store is built from it, as the database role that the store runs as: for a store whose units take a time that the test fixes.
    #[must_use]
    pub fn bound(&self) -> Bound {
        bound_on(self.database.served().clone(), TestDatabase::key())
    }

    /// Returns the store on the database, whose units read the server's clock.
    #[must_use]
    pub fn store(&self) -> PostgresStore {
        self.store_on(self.bound())
    }

    /// Returns the store on `bound`, whose lines take their salts from the database's count.
    fn store_on(&self, bound: Bound) -> PostgresStore {
        PostgresStore::new(bound).salted(self.salts.clone())
    }

    /// Returns the database as the database role `role` takes it, bound to no organisation, whichever the store runs as.
    #[must_use]
    pub fn as_role(&self, role: DatabaseRole) -> pg::Database {
        self.database.as_role(role)
    }

    /// Gives `command` the database's whole address as the variable `variable` of the program's environment, as [`TestDatabase::hand_to`] does, so that a program that a test starts opens it.
    pub fn hand_to(&self, command: &mut Command, variable: &str) {
        self.database.test().hand_to(command, variable);
    }

    /// Runs `statements`, the test's own, in one transaction, and keeps it, as [`TestDatabase::kept`] does: what a test writes by hand that no unit of the store writes.
    ///
    /// # Errors
    ///
    /// The server's failure, where a statement failed or the transaction was not kept.
    pub async fn kept(&self, statements: &'static str) -> Result<(), Postgres> {
        self.database.test().kept(statements).await
    }

    /// Returns the names of the database's tables, in order, as [`TestDatabase::tables`] reads them.
    ///
    /// # Errors
    ///
    /// The server's failure, where it could not be asked.
    pub async fn tables(&self) -> Result<Vec<String>, Postgres> {
        self.database.test().tables().await
    }

    /// Begins a transaction that holds the lock that a run of the board's migrations takes first, as [`TestDatabase::hold`] takes it, until the transaction ends.
    ///
    /// # Errors
    ///
    /// The server's failure, [`Postgres::Busy`] among them where another session holds the lock past the unit's wait.
    pub async fn hold_migrations(&self) -> Result<pg::Transaction, Postgres> {
        self.database.test().hold(HISTORY).await
    }

    /// Returns the version of each of the board's migrations that the database's history holds, in order, as [`TestDatabase::versions`] reads them.
    ///
    /// # Errors
    ///
    /// The server's failure, where it could not be asked.
    pub async fn versions(&self) -> Result<Vec<i64>, Postgres> {
        self.database.test().versions(HISTORY).await
    }

    /// Keeps in the board's history a migration one past the last that it holds, as [`TestDatabase::keep_a_later_migration`] does.
    ///
    /// # Errors
    ///
    /// The server's failure, as where the database keeps no history of the board's.
    pub async fn keep_a_later_migration(&self) -> Result<(), Postgres> {
        self.database.test().keep_a_later_migration(HISTORY).await
    }

    /// Takes the migration `version` out of the board's history, as [`TestDatabase::take_out_the_migration`] does.
    ///
    /// # Errors
    ///
    /// The server's failure, as where the database keeps no history of the board's.
    pub async fn take_out_the_migration(&self, version: i64) -> Result<(), Postgres> {
        let test = self.database.test();
        test.take_out_the_migration(HISTORY, version).await
    }

    /// Drops the database from the server.
    ///
    /// # Errors
    ///
    /// The server's failure, where it could not drop it.
    pub async fn remove(self) -> Result<(), Postgres> {
        self.database.remove().await
    }

    /// Begins a transaction that passes the tables' references, since a write by hand stands for what a store that lost a row would hold.
    async fn by_hand(&self) -> Result<pg::Transaction, Postgres> {
        let mut transaction = self.database().begin().await?;
        // This setting lets a test's database hold a row that breaks a reference, as one that lost a row does. It ends with the transaction, and is not the organisation's.
        // ast-grep-ignore: ORG-003
        sqlx::raw_sql("SET LOCAL session_replication_role = replica")
            .execute(transaction.connection())
            .await
            .map_err(|error| Postgres::of(&error))?;
        Ok(transaction)
    }

    /// Writes `row` by hand among the rows of the organisation `id`, as the suite's [`Stores::write_by_hand`] does among those of the organisation that the store is bound to: in one transaction, which passes the tables' references, and which it keeps.
    ///
    /// # Errors
    ///
    /// The store's failure, where the server did not keep the row, or where a line is written on a card that the organisation does not hold.
    pub async fn write_in(&self, id: &OrganisationId, row: ByHand) -> Result<(), Failure> {
        let mut transaction = self.by_hand().await.map_err(read)?;
        let connection = transaction.connection();
        // Each row is the organisation's, its first parameter.
        let ours = |sql| sqlx::query(sql).bind(id.as_str().to_owned());
        match row {
            ByHand::Head(seq) => ours(HEAD).bind(bigint(seq)).execute(connection),
            ByHand::Seq(seq, to) => ours(SEQ)
                .bind(bigint(seq))
                .bind(bigint(to))
                .execute(connection),
            ByHand::Payload(seq, body) => ours(PAYLOAD)
                .bind(bigint(seq))
                .bind(body)
                .execute(connection),
            ByHand::Policy(seq, policy) => ours(POLICY)
                .bind(bigint(seq))
                .bind(bigint(policy))
                .execute(connection),
            ByHand::Far(seq) => ours(FAR).bind(bigint(seq)).execute(connection),
            ByHand::Removed(seq) => ours(REMOVED).bind(bigint(seq)).execute(connection),
            ByHand::NextNumber(board, next) => {
                ours("UPDATE boards SET next_number = $3 WHERE org = $1 AND id = $2")
                    .bind(board.to_string())
                    .bind(bigint(next))
                    .execute(connection)
            }
            ByHand::Revision(card, revision) => {
                ours("UPDATE cards SET revision = $3 WHERE org = $1 AND id = $2::uuid")
                    .bind(card.to_string())
                    .bind(bigint(revision))
                    .execute(connection)
            }
            ByHand::Board(card, board) => {
                ours("UPDATE cards SET board = $3 WHERE org = $1 AND id = $2::uuid")
                    .bind(card.to_string())
                    .bind(board.to_string())
                    .execute(connection)
            }
            ByHand::Number(card, number) => {
                ours("UPDATE cards SET number = $3 WHERE org = $1 AND id = $2::uuid")
                    .bind(card.to_string())
                    .bind(bigint(number))
                    .execute(connection)
            }
            ByHand::Locator(card, locator) => {
                ours("UPDATE links SET locator = $3 WHERE org = $1 AND card = $2::uuid")
                    .bind(card.to_string())
                    .bind(locator)
                    .execute(connection)
            }
            ByHand::Unlinked(card) => ours("DELETE FROM links WHERE org = $1 AND card = $2::uuid")
                .bind(card.to_string())
                .execute(connection),
            ByHand::Unkept(card) => ours(UNKEPT).bind(card.to_string()).execute(connection),
            ByHand::Kept {
                actor,
                key,
                card,
                command,
                receipt,
            } => ours(
                "INSERT INTO keys (org, actor, key, card, command, receipt, at)
                VALUES ($1, $2::uuid, $3, $4::uuid, $5, $6, now())",
            )
            .bind(actor.to_string())
            .bind(key.as_str().to_owned())
            .bind(card.to_string())
            .bind(command)
            .bind(receipt)
            .execute(connection),
            ByHand::Line { card, kind, v } => {
                line(&mut transaction, id, &self.salts, card, (&kind, v)).await?;
                return transaction.finish().await.map_err(read);
            }
        }
        .await
        .map_err(|error| of(&error))?;
        transaction.finish().await.map_err(read)
    }
}

/// What the port's suite asks of the store's tests, on the empty database. A clause has no failure of its own to give, so where the server fails, the clause fails where it stands.
#[expect(
    clippy::expect_used,
    reason = "a clause of the suite fails where the server under it fails, as a test does"
)]
impl Stores for Empty {
    type Store<'a> = PostgresStore;
    type Cell = PostgresCell;

    fn store(&self) -> PostgresStore {
        Empty::store(self)
    }

    /// Returns the store of the organisation `id` on the database, as the database role that the store runs as takes it, bound to `id` by its id as its key, as [`bound_to`] binds it.
    fn store_of(&self, id: &OrganisationId) -> PostgresStore {
        self.store_on(bound_to(self.database.served().clone(), id))
    }

    /// Returns the store of the organisation `id`, as the database role that the cell's side runs as takes it: the platform's, which takes arrivals, or the migrations' where the store runs as that one.
    fn taking_of(&self, id: &OrganisationId) -> PostgresStore {
        self.store_on(bound_to(self.across.clone(), id))
    }

    /// Returns the cell's side on the database, as the database role that it runs as takes it, bound to no organisation.
    fn cell(&self) -> PostgresCell {
        PostgresCell::new(self.across.clone())
    }

    /// Begins a unit on the database, as the database role that the store runs as takes it, bound to no organisation.
    async fn unbound(&self) -> Transaction {
        self.database
            .served()
            .begin()
            .await
            .expect("The server did not begin a unit bound to none.")
    }

    fn fixed(&self, at: Time) -> PostgresStore {
        self.store_on(fixed(&self.bound(), at))
    }

    /// Returns the store of the organisation `id`, bound as `store_of` binds it, its clock fixed at `at`.
    fn fixed_of(&self, id: &OrganisationId, at: Time) -> PostgresStore {
        self.store_on(fixed(&bound_to(self.database.served().clone(), id), at))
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

    /// Writes `row` by [`Empty::write_in`], for the organisation that the store's database is bound to.
    async fn write_by_hand(&self, row: ByHand) {
        let ours = organisation(TestDatabase::key().as_str())
            .expect("The key of the tests' database is an organisation's id.");
        self.write_in(&ours, row)
            .await
            .expect("The server did not keep the row written by hand.");
    }
}

/// Moves the head of the organisation `$1` to `$2`, and with it the line that it says is the last, where the log holds one: the append reads that line's digest.
const HEAD: &str = "WITH last AS (UPDATE events SET seq = $2,
            prev = CASE WHEN $2 = 1 THEN NULL ELSE coalesce(prev, digest) END
        WHERE org = $1 AND seq = (SELECT seq FROM head WHERE org = $1))
    INSERT INTO head (org, seq) VALUES ($1, $2)
    ON CONFLICT (org) DO UPDATE SET seq = EXCLUDED.seq";

/// Moves the line `$2` to the number `$3`, and nothing else with it.
const SEQ: &str = "UPDATE events SET seq = $3 WHERE org = $1 AND seq = $2";

/// Changes the payload of the line `$2` to `$3`, and nothing else of it, its digest among what it leaves.
const PAYLOAD: &str = "UPDATE events SET body = $3 WHERE org = $1 AND seq = $2";

/// Changes the number of the policy of the line `$2` to `$3`, and nothing else of it.
const POLICY: &str = "UPDATE events SET policy = $3 WHERE org = $1 AND seq = $2";

/// Moves the time of the line `$2` to the last year that Postgres holds, which microseconds in 64 bits do not reach.
const FAR: &str = "UPDATE events SET at = '294276-12-31 00:00:00+00' WHERE org = $1 AND seq = $2";

/// Takes the line `$2` out of the log, and leaves the head as it was.
const REMOVED: &str = "DELETE FROM events WHERE org = $1 AND seq = $2";

/// Takes the card `$2` out of the table of cards, and its links with it.
const UNKEPT: &str = "WITH unlinked AS (DELETE FROM links WHERE org = $1 AND card = $2::uuid)
    DELETE FROM cards WHERE org = $1 AND id = $2::uuid";

/// Keeps in `unit`, in the log of `organisation`, a line about `card`, or about the organisation where it names none, of the kind and the shape `(kind, v)`, with an empty payload, as a newer program's store would: it moves the organisation's head and the card's revision, says the card's board, and carries its digest, the digest of the line before it and a salt of `salts`, as each line that the store appends does; a line about the organisation names no card, no revision and no board.
async fn line(
    unit: &mut Transaction,
    organisation: &OrganisationId,
    salts: &Salts,
    card: Option<CardId>,
    (kind, v): (&str, NonZeroU16),
) -> Result<(), Failure> {
    let spot = match card {
        Some(card) => {
            let revision: i64 = sqlx::query_scalar(
                "UPDATE cards SET revision = revision + 1 WHERE org = $1 AND id = $2::uuid
                RETURNING revision",
            )
            .bind(organisation.as_str())
            .bind(card.to_string())
            .fetch_one(unit.connection())
            .await
            .map_err(|error| of(&error))?;
            let revision = number(revision).ok_or(Failure::Misused(
                "A line was written by hand on a card at its last revision.",
            ))?;
            Some(Spot { card, revision })
        }
        None => None,
    };
    let at_micros = unit.time().await.map_err(read)?;
    let (first, prev) = log::head(unit, organisation.as_str(), 1).await?;
    let kept = KeptLine {
        organisation,
        seq: seq(first)?,
        spot,
        at_micros,
        actor: card.map_or(ActorId::numbered(0), |card| {
            ActorId::from_uuid(card.as_uuid())
        }),
        via: "engine",
        kind,
        v,
        payload: "{}",
        policy: PolicyNumber::new(NonZeroU32::MIN),
        cause: None,
        salt: salts.next()?,
    };
    log::write(unit, &kept, prev.as_ref()).await.map(drop)
}

/// Keeps the program's own default policy through `store`, in a unit of its own, and with it the one board that the policy names, `main`, whose next card takes the number 1: the board that a test creates its cards on, kept as a store keeps one.
///
/// # Errors
///
/// The store's failure, as `keep_policy` and the calls beside it give it.
pub async fn keep_main<S: Store>(store: &S) -> Result<(), Failure> {
    let unit = store.begin().await?;
    let unit = store.lock_policy(unit).await?;
    let (unit, _) = store.keep_policy(unit, &default_policy()).await?;
    store.finish(unit).await
}

/// Returns `bound` with its clock fixed, so that each unit takes `at`, to the microsecond, as its time.
fn fixed(bound: &Bound, at: Time) -> Bound {
    bound.fixed(Timestamp::from(at).as_microsecond())
}

/// Returns `database` bound to `key`: the one place where the board's tests bind a database themselves. The test database of `firstorder-pg` binds the database that it made, to its own key alone, which [`Empty::store`] takes; and the map lets no crate of the board name access's, whose `bound` binds an organisation's database for the program. So the store of another organisation, a child's store on the database that its parent made, and the database as a database role takes it, bound to an organisation, are bound here.
fn bound_on(database: pg::Database, key: Key) -> Bound {
    Bound::new(database, key)
}

/// Returns `database` bound to the organisation `id`, as the store of that organisation is built from it: for the database as a database role takes it, which [`Empty::as_role`] returns.
#[must_use]
pub fn bound_to(database: pg::Database, id: &OrganisationId) -> Bound {
    bound_on(database, key_of(id))
}

/// Returns the key of the organisation `id`, as the store of that organisation is bound to it.
#[expect(
    clippy::expect_used,
    reason = "every organisation's id is a key, and a test fails where one is not"
)]
fn key_of(id: &OrganisationId) -> Key {
    Key::read(id.as_str()).expect("An organisation's id is a key.")
}

/// Returns `number` as a column of Postgres's `bigint` holds it: a number that a clause writes by hand and that no such column holds fails the clause where it stands.
#[expect(
    clippy::expect_used,
    reason = "a clause of the suite that writes a number past the column's bound fails, as a test does"
)]
fn bigint(number: u64) -> i64 {
    i64::try_from(number).expect("A number written by hand fits a column of Postgres's bigint.")
}
