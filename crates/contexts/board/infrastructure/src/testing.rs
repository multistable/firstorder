// SPDX-License-Identifier: Apache-2.0
//! What the tests of the board's store, of the contexts above and of the host take of it, under the feature `testing`: an empty database of the board's shape, or of none, and the means to end a process of the tests in the middle of a unit.
//!
//! A test that ends a process inside a unit runs twice: once as the test runner starts it, the parent, and once as the parent starts it again, its child, the same test binary running the same test alone with the database's name in its environment. The test asks [`run`] first. In the child it answers the store on the parent's database, and the test commits there until it is ended. The parent holds one of the store's locks ([`Lock`]), starts the child ([`Empty::spawn`]), waits until a session waits for that lock ([`Empty::waiter`]), ends the child by a signal that it cannot catch ([`Child::kill`]), lets the lock go, and waits until the server has ended the child's session ([`Empty::ended`]), which ends the child's unit with nothing kept. The instant between a unit's last statement and the server's answer to its `COMMIT` is not reached so, and a killed server is not held here.
//!
//! The statements here are the tests' own, sent as text and not checked as the crate is built, as those of the store's own tests are.

use std::env;
use std::io;
use std::process::{Child as Process, Command, Stdio};
use std::time::Duration;

use pg::{Bound, Failure as Postgres, NotMade, TestDatabase, Timeouts};
use wire::board::{ActorId, BoardId, CardId, CommandKey};

use crate::{PostgresStore, migrate, steps};

/// The variable that names the database that a child opens; a process of the tests started with it is a child.
const DATABASE: &str = "FIRSTORDER_TEST_CHILD_DATABASE";

/// How long a unit of an empty database waits for a lock, and how long it may sit idle: a wait long enough to see another unit end on a loaded machine, and short enough that a test that waits it out ends within its time.
pub const TIMEOUTS: Timeouts = Timeouts {
    lock: Duration::from_secs(1),
    idle: Duration::from_secs(10),
};

/// How long a child's unit waits for a lock, and how long it may sit idle: past any test's time, so that the child still waits at the parent's lock when the parent ends it.
const CHILD_TIMEOUTS: Timeouts = Timeouts {
    lock: Duration::from_secs(60),
    idle: Duration::from_secs(60),
};

/// How often [`Empty::waiter`] and [`Empty::ended`] ask the server, at most, a pause of 5 ms between two asks.
const ASKS: u32 = 400;

/// An empty database of its own on the tests' server, brought to the board's shape or, made [`Empty::unshaped`], to none, with the store on it.
pub struct Empty {
    /// The database.
    test: TestDatabase,
}

/// Why an empty database was not given: the tests' server was not reached, or the board's migrations did not run on it.
#[derive(Debug)]
pub enum Unmade {
    /// The tests' server was not reached, as the sentence of `firstorder-pg` says.
    Server(NotMade),
    /// The board's migrations did not run on it.
    Shape(board_ports::Failure),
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
    /// Makes an empty database on the tests' server, and runs the board's migrations on it.
    ///
    /// # Errors
    ///
    /// [`Unmade::Server`] where the tests' server is not named or fails, and [`Unmade::Shape`] where a migration fails.
    pub async fn create() -> Result<Self, Unmade> {
        let empty = Self::unshaped(TIMEOUTS).await.map_err(Unmade::Server)?;
        migrate(empty.database()).await.map_err(Unmade::Shape)?;
        Ok(empty)
    }

    /// Makes an empty database on the tests' server, whose units wait for a lock and sit idle as `timeouts` say, and runs none of the board's migrations on it.
    ///
    /// # Errors
    ///
    /// Where the tests' server is not named or fails, as the sentence of `firstorder-pg` says.
    pub async fn unshaped(timeouts: Timeouts) -> Result<Self, NotMade> {
        let test = TestDatabase::create(timeouts).await?;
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

    /// Gives `command` the database's whole address as the variable `variable` of the program's environment, as [`TestDatabase::hand_to`] does, so that a program that a test starts opens it.
    pub fn hand_to(&self, command: &mut Command, variable: &str) {
        self.test.hand_to(command, variable);
    }

    /// Runs `statements`, the test's own, in one transaction, and keeps it: what a test writes by hand that no unit of the store writes.
    ///
    /// # Errors
    ///
    /// The server's failure, where a statement failed or the transaction was not kept.
    pub async fn kept(&self, statements: &'static str) -> Result<(), Postgres> {
        let mut transaction = self.test.database().begin().await?;
        sqlx::raw_sql(statements)
            .execute(transaction.connection())
            .await
            .map_err(|error| Postgres::of(&error))?;
        transaction.finish().await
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
        let statement = match lock {
            Lock::Key(actor, key) => {
                sqlx::query("SELECT FROM pg_advisory_xact_lock(hashtextextended($1, 0))")
                    .bind(steps::key(*actor, key))
            }
            Lock::Board(board) => sqlx::query("SELECT FROM boards WHERE id = $1 FOR UPDATE")
                .bind(board.as_str().to_owned()),
            Lock::Card(card) => sqlx::query("SELECT FROM cards WHERE id = $1::uuid FOR UPDATE")
                .bind(card.to_string()),
            Lock::Head => sqlx::query("SELECT FROM head FOR UPDATE"),
            Lock::Lines => sqlx::query("LOCK TABLE events IN EXCLUSIVE MODE"),
            Lock::Receipts => sqlx::query("LOCK TABLE keys IN EXCLUSIVE MODE"),
        };
        statement
            .execute(transaction.connection())
            .await
            .map_err(|error| Postgres::of(&error))?;
        Ok(Held { transaction })
    }

    /// Returns the process id that the server gives the session that waits for a lock, once one does: none where no session came to wait within 400 asks. Postgres tells nobody when a session starts to wait, so it is asked.
    ///
    /// # Errors
    ///
    /// The server's failure, where it could not be asked.
    pub async fn waiter(&self) -> Result<Option<i32>, Postgres> {
        self.asked(
            "SELECT pid FROM pg_stat_activity
            WHERE datname = current_database() AND wait_event_type = 'Lock' LIMIT 1",
            None,
        )
        .await
    }

    /// Returns whether the server has ended the session of the process id `pid`, once it has, asking it at most 400 times: a session whose program was ended lives until the server next speaks to it, as when the lock that it waited for is let go.
    ///
    /// # Errors
    ///
    /// The server's failure, where it could not be asked.
    pub async fn ended(&self, pid: i32) -> Result<bool, Postgres> {
        let gone = self
            .asked(
                "SELECT 1 WHERE NOT EXISTS (SELECT 1 FROM pg_stat_activity WHERE pid = $1)",
                Some(pid),
            )
            .await?;
        Ok(gone.is_some())
    }

    /// Asks the server `query`, with `pid` as its one value where one is given, from a transaction of its own each time, until it answers a row, at most 400 times; returns the first column of that row, or none.
    async fn asked(&self, query: &'static str, pid: Option<i32>) -> Result<Option<i32>, Postgres> {
        for _ in 0..ASKS {
            let mut probe = self.test.database().begin().await?;
            let mut asking = sqlx::query_scalar(query);
            if let Some(pid) = pid {
                asking = asking.bind(pid);
            }
            let found: Option<i32> = asking
                .fetch_optional(probe.connection())
                .await
                .map_err(|error| Postgres::of(&error))?;
            if found.is_some() {
                return Ok(found);
            }
            sqlx::query("SELECT pg_sleep(0.005)")
                .execute(probe.connection())
                .await
                .map_err(|error| Postgres::of(&error))?;
        }
        Ok(None)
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
        Ok(database) => Run::Child(PostgresStore::new(Bound::new(
            database,
            TestDatabase::key(),
        ))),
        Err(unopened) => Run::Unopened(unopened),
    }
}
