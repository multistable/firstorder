// SPDX-License-Identifier: Apache-2.0
//! What the tests of the board's store, of the contexts above and of the host take of it, under the feature `testing`: an empty database of the board's shape, or of none, made by the test database of `firstorder-pg` with the board's two database roles and held to the port's suite, whose store runs as the migrations' role, and which either database role takes too; and the means to end a process of the tests in the middle of a unit.
//!
//! A test that ends a process inside a unit runs twice: once as the test runner starts it, the parent, and once as the parent starts it again, its child, the same test binary running the same test alone with the database's name in its environment. The test asks [`run`] first. In the child it answers the store on the parent's database, and the test commits there until it is ended. The parent holds one of the store's locks ([`Lock`]), starts the child ([`Empty::spawn`]), waits until a session waits for that lock ([`Empty::waiter`]), ends the child by a signal that it cannot catch ([`Child::kill`]), lets the lock go, and waits until the server has ended the child's session ([`Empty::ended`]), which ends the child's unit with nothing kept. The instant between a unit's last statement and the server's answer to its `COMMIT` is not reached so, and a killed server is not held here.
//!
//! The statements here are the tests' own, sent as text and not checked as the crate is built, as those of the store's own tests are.

use std::env;
use std::future::Future;
use std::io;
use std::process::{Child as Process, Command, Stdio};
use std::time::Duration;

use board_ports::suite::{ByHand, Stores};
use jiff::Timestamp;
use pg::{Bound, Failure as Postgres, Key, NotMade, TestDatabase, Timeouts, Transaction, Unmade};
use wire::Time;
use wire::access::OrganisationId;
use wire::board::{ActorId, BoardId, CardId, CommandKey};

use crate::{HISTORY, PostgresStore, migrate, steps};

/// The variable that names the database that a child opens; a process of the tests started with it is a child.
const DATABASE: &str = "FIRSTORDER_TEST_CHILD_DATABASE";

/// A line kept by hand about the card `$2`, or about the organisation where `$2` is null, of the kind `$3` in its shape `$4`, in the organisation `$1`: it moves the organisation's head, or makes its row at 1, and the card's revision, and says the card's board, as the store's append does; a line about the organisation names no card, no revision and no board.
const LINE: &str = "WITH head AS (INSERT INTO head AS kept (org, seq) VALUES ($1, 1)
        ON CONFLICT (org) DO UPDATE SET seq = kept.seq + 1 RETURNING seq),
    card AS (UPDATE cards SET revision = revision + 1 WHERE org = $1 AND id = $2::uuid
        RETURNING id, revision, board)
    INSERT INTO events (org, seq, card, revision, board, at, actor, via, kind, v, body, policy, cause)
    SELECT $1, head.seq, card.id, card.revision, card.board, now(),
        coalesce(card.id, '00000000-0000-0000-0000-000000000000'), 'engine', $3, $4, '{}', 1, NULL
    FROM head LEFT JOIN card ON true
    WHERE $2::uuid IS NULL OR card.id IS NOT NULL";

/// How long a child's unit waits for a lock, and how long it may sit idle: past any test's time, so that the child still waits at the parent's lock when the parent ends it.
const CHILD_TIMEOUTS: Timeouts = Timeouts {
    lock: Duration::from_secs(60),
    idle: Duration::from_secs(60),
};

/// An empty database of its own on the tests' server, brought to the board's shape or, made [`Empty::unshaped`], to none, with the store on it.
pub struct Empty {
    /// The database.
    test: TestDatabase,
}

/// Which process of a test that ends a process this one is.
pub enum Run {
    /// The parent, which the test runner started.
    Parent,
    /// The child, with the store on the parent's database.
    Child(PostgresStore),
    /// A child that could not open the parent's database, which ends its test at once.
    Unopened(NotMade),
}

/// One of the store's locks, which a parent holds so that its child's unit waits at it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Lock {
    /// An actor's command key: the child's unit waits at `receipt`, before any other lock.
    Key(ActorId, CommandKey),
    /// A board's row: the child's unit waits at `lock_board`.
    Board(BoardId),
    /// The row of a card that the store keeps: the child's unit waits at `lock`.
    Card(CardId),
    /// The log's head: the child's unit waits at `append`, before it writes anything.
    Head,
    /// The log's lines: the child's unit waits at `append`, once it has moved the head on and kept a new card's row, before it writes a line.
    Lines,
    /// The receipts: the child's unit waits at `keep_receipt`, once it has written its lines, before it keeps its receipt.
    Receipts,
}

/// A lock that a parent holds, in a transaction of its own, until [`Held::release`].
pub struct Held {
    /// The transaction that holds it.
    transaction: pg::Transaction,
}

/// A child process of the tests, which is ended where it is dropped.
pub struct Child {
    /// The process.
    process: Process,
}

impl Empty {
    /// Makes an empty database on the tests' server, and runs the board's migrations on it as the migrations' role, told the board's two database roles.
    ///
    /// # Errors
    ///
    /// [`Unmade::Server`] where the tests' server is not named or fails, and [`Unmade::Shape`] where a migration fails.
    pub async fn create() -> Result<Self, Unmade<board_ports::Failure>> {
        let empty = Self::unshaped(TestDatabase::TIMEOUTS)
            .await
            .map_err(Unmade::Server)?;
        migrate(empty.database(), TestDatabase::ROLES)
            .await
            .map_err(Unmade::Shape)?;
        Ok(empty)
    }

    /// Makes an empty database on the tests' server, with the board's two database roles, whose units wait for a lock and sit idle as `timeouts` say, and runs none of the board's migrations on it. The test database makes the roles before it is handed out, so that a migration's grant to them comes after them.
    ///
    /// # Errors
    ///
    /// Where the tests' server is not named or fails, as the sentence of `firstorder-pg` says.
    pub async fn unshaped(timeouts: Timeouts) -> Result<Self, NotMade> {
        let roles = TestDatabase::ROLES;
        let test = TestDatabase::create_with(timeouts, &[roles.callers, roles.platform]).await?;
        Ok(Self { test })
    }

    /// Returns the database, for what only Postgres shows.
    #[must_use]
    pub const fn database(&self) -> &pg::Database {
        self.test.database()
    }

    /// Returns the database bound to the tests' key, as the store is built from it: for a store whose units take a time that the test fixes.
    #[must_use]
    pub fn bound(&self) -> Bound {
        self.test.bound()
    }

    /// Returns the store on the database, whose units read the server's clock.
    #[must_use]
    pub fn store(&self) -> PostgresStore {
        PostgresStore::new(self.test.bound())
    }

    /// Returns the database as the database role `role` takes it, bound to no organisation, as [`TestDatabase::as_role`] does: none where the database was not made with that role, as one of the board's two, which `TestDatabase::ROLES` names.
    #[must_use]
    pub fn as_role(&self, role: &str) -> Option<pg::Database> {
        self.test.as_role(role)
    }

    /// Gives `command` the database's whole address as the variable `variable` of the program's environment, as [`TestDatabase::hand_to`] does, so that a program that a test starts opens it.
    pub fn hand_to(&self, command: &mut Command, variable: &str) {
        self.test.hand_to(command, variable);
    }

    /// Runs `statements`, the test's own, in one transaction, and keeps it, as [`TestDatabase::kept`] does: what a test writes by hand that no unit of the store writes.
    ///
    /// # Errors
    ///
    /// The server's failure, where a statement failed or the transaction was not kept.
    pub async fn kept(&self, statements: &'static str) -> Result<(), Postgres> {
        self.test.kept(statements).await
    }

    /// Returns the names of the database's tables, in order, as [`TestDatabase::tables`] reads them.
    ///
    /// # Errors
    ///
    /// The server's failure, where it could not be asked.
    pub async fn tables(&self) -> Result<Vec<String>, Postgres> {
        self.test.tables().await
    }

    /// Begins a transaction that holds the lock that a run of the board's migrations takes first, as [`TestDatabase::hold`] takes it, until the transaction ends.
    ///
    /// # Errors
    ///
    /// The server's failure, [`Postgres::Busy`] among them where another session holds the lock past the unit's wait.
    pub async fn hold_migrations(&self) -> Result<pg::Transaction, Postgres> {
        self.test.hold(HISTORY).await
    }

    /// Returns the version of each of the board's migrations that the database's history holds, in order, as [`TestDatabase::versions`] reads them.
    ///
    /// # Errors
    ///
    /// The server's failure, where it could not be asked.
    pub async fn versions(&self) -> Result<Vec<i64>, Postgres> {
        self.test.versions(HISTORY).await
    }

    /// Drops the database from the server.
    ///
    /// # Errors
    ///
    /// The server's failure, where it could not drop it.
    pub async fn remove(self) -> Result<(), Postgres> {
        self.test.remove().await
    }

    /// Starts this process's own program again, running the test `test` alone, by its exact name as the test runner gives it, as a child that opens this database: the child's run of the test finds itself one by [`run`]. Its output is thrown away.
    ///
    /// # Errors
    ///
    /// Where the program cannot be found or started.
    pub fn spawn(&self, test: &str) -> io::Result<Child> {
        let process = Command::new(env::current_exe()?)
            .args([test, "--exact", "--test-threads=1"])
            .env(DATABASE, self.test.name())
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        Ok(Child { process })
    }

    /// Holds `lock`, in a transaction of its own, until the hold is released.
    ///
    /// # Errors
    ///
    /// The server's failure, where the lock could not be taken.
    pub async fn hold(&self, lock: &Lock) -> Result<Held, Postgres> {
        let mut transaction = self.test.database().begin().await?;
        let org = TestDatabase::key().as_str().to_owned();
        let statement = match lock {
            Lock::Key(actor, key) => {
                sqlx::query("SELECT FROM pg_advisory_xact_lock(hashtextextended($1, 0))")
                    .bind(steps::key(&org, *actor, key))
            }
            Lock::Board(board) => {
                sqlx::query("SELECT FROM boards WHERE org = $1 AND id = $2 FOR UPDATE")
                    .bind(org)
                    .bind(board.as_str().to_owned())
            }
            Lock::Card(card) => {
                sqlx::query("SELECT FROM cards WHERE org = $1 AND id = $2::uuid FOR UPDATE")
                    .bind(org)
                    .bind(card.to_string())
            }
            // The organisation's row of the head, made here where the organisation has none
            // yet, so that a unit's own making of it waits for this one.
            Lock::Head => sqlx::query(
                "INSERT INTO head AS kept (org, seq) VALUES ($1, 0)
                ON CONFLICT (org) DO UPDATE SET seq = kept.seq",
            )
            .bind(org),
            Lock::Lines => sqlx::query("LOCK TABLE events IN EXCLUSIVE MODE"),
            Lock::Receipts => sqlx::query("LOCK TABLE keys IN EXCLUSIVE MODE"),
        };
        statement
            .execute(transaction.connection())
            .await
            .map_err(|error| Postgres::of(&error))?;
        Ok(Held { transaction })
    }

    /// Returns the process id that the server gives the session that waits for a lock, once one does, as [`TestDatabase::waiter`] asks it: none where no session came to wait within its asks.
    ///
    /// # Errors
    ///
    /// The server's failure, where it could not be asked.
    pub async fn waiter(&self) -> Result<Option<i32>, Postgres> {
        self.test.waiter().await
    }

    /// Returns whether the server has ended the session of the process id `pid`, once it has, as [`TestDatabase::ended`] asks it: a session whose program was ended lives until the server next speaks to it, as when the lock that it waited for is let go.
    ///
    /// # Errors
    ///
    /// The server's failure, where it could not be asked.
    pub async fn ended(&self, pid: i32) -> Result<bool, Postgres> {
        self.test.ended(pid).await
    }

    /// Begins a transaction that passes the tables' references, since a write by hand stands for what a store that lost a row would hold.
    async fn by_hand(&self) -> Result<pg::Transaction, Postgres> {
        let mut transaction = self.test.database().begin().await?;
        sqlx::raw_sql("SET LOCAL session_replication_role = replica")
            .execute(transaction.connection())
            .await
            .map_err(|error| Postgres::of(&error))?;
        Ok(transaction)
    }

    /// Writes `row` in a transaction that passes the tables' references, as [`Empty::by_hand`] begins it, and keeps it.
    async fn written(&self, row: ByHand) -> Result<(), Postgres> {
        let mut transaction = self.by_hand().await?;
        let connection = transaction.connection();
        // Each row is the organisation's that the store's database is bound to, its first parameter.
        let org = TestDatabase::key().as_str().to_owned();
        let of = |sql| sqlx::query(sql).bind(org.clone());
        match row {
            ByHand::Head(seq) => of("INSERT INTO head (org, seq) VALUES ($1, $2)
                ON CONFLICT (org) DO UPDATE SET seq = EXCLUDED.seq")
            .bind(bigint(seq))
            .execute(connection),
            ByHand::NextNumber(board, next) => {
                of("UPDATE boards SET next_number = $3 WHERE org = $1 AND id = $2")
                    .bind(board.to_string())
                    .bind(bigint(next))
                    .execute(connection)
            }
            ByHand::Revision(card, revision) => {
                of("UPDATE cards SET revision = $3 WHERE org = $1 AND id = $2::uuid")
                    .bind(card.to_string())
                    .bind(bigint(revision))
                    .execute(connection)
            }
            ByHand::Board(card, board) => {
                of("UPDATE cards SET board = $3 WHERE org = $1 AND id = $2::uuid")
                    .bind(card.to_string())
                    .bind(board.to_string())
                    .execute(connection)
            }
            ByHand::Number(card, number) => {
                of("UPDATE cards SET number = $3 WHERE org = $1 AND id = $2::uuid")
                    .bind(card.to_string())
                    .bind(bigint(number))
                    .execute(connection)
            }
            ByHand::Locator(card, locator) => {
                of("UPDATE links SET locator = $3 WHERE org = $1 AND card = $2::uuid")
                    .bind(card.to_string())
                    .bind(locator)
                    .execute(connection)
            }
            ByHand::Unlinked(card) => of("DELETE FROM links WHERE org = $1 AND card = $2::uuid")
                .bind(card.to_string())
                .execute(connection),
            ByHand::Unkept(card) => of(
                "WITH unlinked AS (DELETE FROM links WHERE org = $1 AND card = $2::uuid)
                DELETE FROM cards WHERE org = $1 AND id = $2::uuid",
            )
            .bind(card.to_string())
            .execute(connection),
            ByHand::Kept {
                actor,
                key,
                card,
                command,
                receipt,
            } => of(
                "INSERT INTO keys (org, actor, key, card, command, receipt, at)
                VALUES ($1, $2::uuid, $3, $4::uuid, $5, $6, now())",
            )
            .bind(actor.to_string())
            .bind(key.as_str().to_owned())
            .bind(card.to_string())
            .bind(command)
            .bind(receipt)
            .execute(connection),
            ByHand::Line { card, kind, v } => of(LINE)
                .bind(card.map(|card| card.to_string()))
                .bind(kind)
                .bind(i32::from(v.get()))
                .execute(connection),
        }
        .await
        .map_err(|error| Postgres::of(&error))?;
        transaction.finish().await
    }
}

/// What the port's suite asks of the store's tests, on the empty database. A clause has no failure of its own to give, so where the server fails, the clause fails where it stands.
#[expect(
    clippy::expect_used,
    reason = "a clause of the suite fails where the server under it fails, as a test does"
)]
impl Stores for Empty {
    type Store<'a> = PostgresStore;

    fn store(&self) -> PostgresStore {
        PostgresStore::new(self.test.bound())
    }

    /// Returns the store of the organisation `id` on the database, as the migrations' role takes it, bound to `id` by its id as its key, as `store_on` binds it.
    fn store_of(&self, id: &OrganisationId) -> PostgresStore {
        store_on(self.test.database().clone(), key_of(id))
    }

    /// Begins a unit on the database, as the migrations' role takes it, bound to no organisation.
    async fn unbound(&self) -> Transaction {
        self.test
            .database()
            .begin()
            .await
            .expect("The server did not begin a unit bound to none.")
    }

    fn fixed(&self, at: Time) -> PostgresStore {
        let micros = Timestamp::from(at).as_microsecond();
        PostgresStore::new(self.test.bound().fixed(micros))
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

    /// Writes `row` in a transaction that passes the tables' references, as [`Empty::by_hand`] begins it.
    async fn write_by_hand(&self, row: ByHand) {
        self.written(row)
            .await
            .expect("The server did not keep the row written by hand.");
    }
}

impl Held {
    /// Lets the lock go.
    ///
    /// # Errors
    ///
    /// The server's failure, where the transaction that held it could not end.
    pub async fn release(self) -> Result<(), Postgres> {
        self.transaction.finish().await
    }
}

impl Child {
    /// Ends the child by a signal that it cannot catch, and waits until it has ended.
    ///
    /// # Errors
    ///
    /// Where the signal could not be sent, or the child not waited for.
    pub fn kill(mut self) -> io::Result<()> {
        self.process.kill()?;
        self.process.wait().map(drop)
    }
}

impl Drop for Child {
    /// Ends a child that its test did not end, as when the test failed first, so that no child outlives its test.
    fn drop(&mut self) {
        // A child that has ended already refuses the signal, which is no failure here.
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

/// Returns which process of a test that ends a process this one is: the child, with the store on the database that its parent named, where its environment names one; else the parent.
pub async fn run() -> Run {
    let Ok(name) = env::var(DATABASE) else {
        return Run::Parent;
    };
    match TestDatabase::open(&name, CHILD_TIMEOUTS).await {
        Ok(database) => Run::Child(store_on(database, TestDatabase::key())),
        Err(unopened) => Run::Unopened(unopened),
    }
}

/// Returns the store on `database`, bound to `key`, as [`bound_on`] binds it.
fn store_on(database: pg::Database, key: Key) -> PostgresStore {
    PostgresStore::new(bound_on(database, key))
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
