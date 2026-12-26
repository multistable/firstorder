// SPDX-License-Identifier: Apache-2.0
//! The means to end a process of the tests in the middle of a unit.
//!
//! A test that ends a process inside a unit runs twice: once as the test runner starts it, the parent, and once as the parent starts it again, its child, the same test binary running the same test alone with the database's name in its environment. The test asks [`run`] first. In the child it answers the store on the parent's database, and the test commits there until it is ended. The parent holds one of the store's locks ([`Lock`]), starts the child ([`Empty::spawn`]), waits until a session waits for that lock ([`Empty::waiter`]), ends the child by a signal that it cannot catch ([`Child::kill`]), lets the lock go, and waits until the server has ended the child's session ([`Empty::ended`]), which ends the child's unit with nothing kept. The instant between a unit's last statement and the server's answer to its `COMMIT` is not reached so, and a killed server is not held here.

use std::env;
use std::io;
use std::process::{Child as Process, Command, Stdio};
use std::time::Duration;

use pg::{Failure as Postgres, NotMade, TestDatabase, Timeouts};
use wire::board::{ActorId, BoardId, CardId, CommandKey};

use super::{Empty, bound_on};
use crate::{PostgresStore, steps};

/// The variable that names the database that a child opens; a process of the tests started with it is a child.
const DATABASE: &str = "FIRSTORDER_TEST_CHILD_DATABASE";

/// How long a child's unit waits for a lock, and how long it may sit idle: past any test's time, so that the child still waits at the parent's lock when the parent ends it.
const CHILD_TIMEOUTS: Timeouts = Timeouts {
    lock: Duration::from_secs(60),
    idle: Duration::from_secs(60),
};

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
    /// Starts this process's own program again, running the test `test` alone, by its exact name as the test runner gives it, as a child that opens this database: the child's run of the test finds itself one by [`run`]. Its output is thrown away.
    ///
    /// # Errors
    ///
    /// Where the program cannot be found or started.
    pub fn spawn(&self, test: &str) -> io::Result<Child> {
        let process = Command::new(env::current_exe()?)
            .args([test, "--exact", "--test-threads=1"])
            .env(DATABASE, self.database.test().name())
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
        let mut transaction = self.database().begin().await?;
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

    /// Returns the process id that the server gives the session that waits for a lock, once one does, as [`TestDatabase::waiter`] asks it: none where no session came to wait within its time.
    ///
    /// # Errors
    ///
    /// The server's failure, where it could not be asked.
    pub async fn waiter(&self) -> Result<Option<i32>, Postgres> {
        self.database.test().waiter().await
    }

    /// Returns whether the server has ended the session of the process id `pid`, once it has, as [`TestDatabase::ended`] asks it: a session whose program was ended lives until the server next speaks to it, as when the lock that it waited for is let go.
    ///
    /// # Errors
    ///
    /// The server's failure, where it could not be asked.
    pub async fn ended(&self, pid: i32) -> Result<bool, Postgres> {
        self.database.test().ended(pid).await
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
///
/// The child's store runs as the tests' superuser, as [`TestDatabase::open`] opens the database, whom no row rule binds and no grant limits: enough for what its test holds, that a unit whose process dies keeps nothing, which Postgres answers alike for every role. What each database role may do, other tests hold, and the parent's store runs as [`Empty`] says.
pub async fn run() -> Run {
    let Ok(name) = env::var(DATABASE) else {
        return Run::Parent;
    };
    match TestDatabase::open(&name, CHILD_TIMEOUTS).await {
        Ok(database) => Run::Child(PostgresStore::new(bound_on(database, TestDatabase::key()))),
        Err(unopened) => Run::Unopened(unopened),
    }
}
