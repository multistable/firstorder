// SPDX-License-Identifier: Apache-2.0
//! One transaction, whose writes are kept together or lost together.

use std::collections::BTreeSet;

use sqlx::{AssertSqlSafe, PgConnection, Postgres};
use tracing::Instrument as _;

use crate::{Bound, Failure, Key};

mod span;

pub(crate) use span::TransactionSpan;

/// How much of what other transactions keep while it runs a transaction sees, as [`Transaction::isolate`] sets it. A level enters with its first caller.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Isolation {
    /// One snapshot of the database, taken at its first read, for every statement after it: what others keep later is not seen.
    RepeatableRead,
}

/// One transaction: all of its writes are kept by [`Transaction::finish`], or none is. After a statement that Postgres failed, which is a failure that carries a code, or after its connection is lost, the transaction is over: nothing of it is kept, `finish` answers a failure, and it is dropped; a try is a new transaction. That is not so where the statement ran inside a savepoint of the caller's own that the caller then rolled back to.
///
/// A failure with no code is the driver's own, such as no row where one was asked, or a value that does not read as its type: Postgres saw no failed statement, so the transaction stands, and `finish` keeps what it wrote.
///
/// It keeps three more things, in the program and not on the server, for every caller that writes in it: the order of its steps, the rows that it holds by one of them, and its one time. A step is a rank and a key (of a step) that the caller names, as a lock that it takes: each comes after the last, so that callers that take their locks in one order never wait on each other. A step that locks many rows, some of them only where no other transaction has them, does not say which it locked: its caller notes each. Its time is read once from the server's clock, or is the time that its database's handle fixed, as [`Database::fixed`](crate::Database::fixed) says. Each caller that writes in one transaction names this type, so what they all need of it is kept here. None knows whether a statement failed: after one, the steps, the rows held and a time already read or fixed answer as before, and a time first asked of the server then fails, as the statements and [`Transaction::finish`] do.
///
/// It is one span, the call outward to the database, which says how it ended in its field `outcome`: `kept`; `dropped`, where it was dropped unfinished; `failed`, where it could not be begun, bound or finished; or `unknown`, where its commit was asked and not answered. A statement that a caller runs on its connection, or by `isolate`, `read_only` or `time`, has no span: where one fails and the transaction is then let go, it is `dropped`, with no code, and why is the caller's to tell.
///
/// Dropped unfinished, it rolls back in a task that the driver starts on the Tokio runtime: a drop outside one panics, and a lock that it held may outlive the drop by a moment, until that task has run.
pub struct Transaction {
    /// The driver's transaction, which rolls back when it is dropped.
    inner: sqlx::Transaction<'static, Postgres>,
    /// The steps taken, each a rank and a key (of a step); the last one taken is the greatest.
    steps: BTreeSet<(u16, Vec<u8>)>,
    /// The rows that its callers noted as locked, each by the rank of the step that locked it and a key of the caller's.
    held: BTreeSet<(u16, Vec<u8>)>,
    /// Its one time, in microseconds since the Unix epoch, once it has been read.
    time: Option<i64>,
    /// The key (of a database) that it is bound to: by its first statement, where a [`Bound`](crate::Bound) database began it, or by [`Transaction::bind_to`]; none until then.
    key: Option<Key>,
    /// Its span, which was opened before it waited for its connection and closes with it.
    span: TransactionSpan,
}

impl Transaction {
    /// Returns the transaction that the driver began, in its span `span`, with no step taken, and its time where its database's handle fixed one, else none read.
    pub(crate) const fn new(
        inner: sqlx::Transaction<'static, Postgres>,
        time: Option<i64>,
        span: TransactionSpan,
    ) -> Self {
        Self {
            inner,
            steps: BTreeSet::new(),
            held: BTreeSet::new(),
            time,
            key: None,
            span,
        }
    }

    /// Binds it, once, to `key` from its next statement on, for itself alone, as a [`Bound`](crate::Bound) database's transaction is bound from its first: it sets the key as the setting [`Bound::SETTING`](crate::Bound::SETTING), so that, for a role that a row rule binds, it reaches the rows of that key alone from then on, and its [`Transaction::key`] is the key. Once it ends, kept or not, its connection holds no key.
    ///
    /// A transaction of a database bound to none is bound so at one call site alone: the one that writes the row by which a key is first known, and then, bound to that key, the first rows that carry it. It is asked of a transaction bound to none, which its caller reads first by [`Transaction::key`]: bound again, a transaction would reach the rows of the later key alone, so a second binding, to any key, is refused.
    ///
    /// # Errors
    ///
    /// - [`Failure::BoundAgain`] where it is bound already, by its first statement or by an earlier call: the server is asked nothing, and the transaction, dropped, keeps nothing.
    /// - The [`Failure`] of the statement that sets the key; the transaction is then over.
    pub async fn bind_to(mut self, key: Key) -> Result<Self, Failure> {
        if self.key.is_some() {
            return Err(Failure::BoundAgain);
        }
        // `SET` takes no parameter, so the key is spliced: a `Key` holds a lower-case
        // letter, then lower-case letters, digits and hyphens, and nothing else.
        let span = self.span.span();
        sqlx::raw_sql(AssertSqlSafe(format!(
            "SET LOCAL {} = '{}'",
            Bound::SETTING,
            key.as_str()
        )))
        .execute(self.connection())
        .instrument(span)
        .await
        .map_err(|error| self.span.failed(&error))?;
        self.span.bound(&key);
        Ok(Self {
            key: Some(key),
            ..self
        })
    }

    /// Returns the key (of a database) that it is bound to: by its first statement, where a [`Bound`](crate::Bound) database began it, or by [`Transaction::bind_to`]; none until then, so that a store that writes in a transaction that its caller began can tell whose rows it reaches.
    #[must_use]
    pub const fn key(&self) -> Option<&Key> {
        self.key.as_ref()
    }

    /// Takes the step of `key`, a key (of a step), at `rank`: ranks rise, and within one rank keys (of a step) rise, compared byte by byte. The last step taken, taken again, is already taken and is no step back.
    ///
    /// # Errors
    ///
    /// [`Failure::OutOfOrder`] where the step comes before the last one taken, though it was taken itself before that one; the server is asked nothing, and no step is taken.
    pub fn take(&mut self, rank: u16, key: &[u8]) -> Result<(), Failure> {
        let back = self
            .steps
            .last()
            .is_some_and(|(last_rank, last_key)| (rank, key) < (*last_rank, last_key.as_slice()));
        if back {
            return Err(Failure::OutOfOrder);
        }
        self.steps.insert((rank, key.to_vec()));
        Ok(())
    }

    /// Returns whether the step of `key`, a key (of a step), at `rank` was taken.
    #[must_use]
    pub fn taken(&self, rank: u16, key: &[u8]) -> bool {
        self.steps
            .iter()
            .any(|(taken_rank, taken_key)| *taken_rank == rank && taken_key == key)
    }

    /// Notes that it holds the row that `key` names, which a step at `rank` locked until it ends, so that a later call can tell a row that it locked from one that it did not. Rows are noted in any order, and one noted twice is held once; the server is asked nothing.
    pub fn hold(&mut self, rank: u16, key: &[u8]) {
        self.held.insert((rank, key.to_vec()));
    }

    /// Returns whether the row that `key` names was noted as locked by a step at `rank`.
    #[must_use]
    pub fn holds(&self, rank: u16, key: &[u8]) -> bool {
        self.held
            .iter()
            .any(|(held_rank, held_key)| *held_rank == rank && held_key == key)
    }

    /// Returns its one time, in microseconds since the Unix epoch. The first call reads the server's clock as it is then, not as it was when the transaction began; each later call answers the same, and asks the server nothing. Where its database's handle fixed a time, every call answers it, and none asks the server.
    ///
    /// # Errors
    ///
    /// The [`Failure`] of the first read: where a statement of the transaction failed before it, [`Failure::Reported`] with `25P02`.
    pub async fn time(&mut self) -> Result<i64, Failure> {
        let time = self.clock().await?;
        self.time = Some(time);
        Ok(time)
    }

    /// Returns what the clock says now, in microseconds since the Unix epoch, and leaves its one time unread, for a caller that judges by the clock before the last of its locks: [`Transaction::time`] then still reads the server's clock as it is once they are held. Where its one time was read, or its database's handle fixed it, that is the answer, and the server is asked nothing.
    ///
    /// # Errors
    ///
    /// The [`Failure`] of the read, as of [`Transaction::time`].
    pub async fn clock(&mut self) -> Result<i64, Failure> {
        if let Some(time) = self.time {
            return Ok(time);
        }
        sqlx::query_scalar("SELECT (extract(epoch FROM clock_timestamp()) * 1000000)::bigint")
            .fetch_one(self.connection())
            .await
            .map_err(|error| Failure::of(&error))
    }

    /// Makes it see the database at `isolation`, as Postgres's `SET TRANSACTION ISOLATION LEVEL` says: asked before its first read or write, which is where Postgres takes a level, and refused after it.
    ///
    /// # Errors
    ///
    /// [`Failure::Reported`] where a read or a write of the transaction came first, with Postgres's code `25001`; and the [`Failure`] of the statement otherwise.
    pub async fn isolate(&mut self, isolation: Isolation) -> Result<(), Failure> {
        let statement = match isolation {
            Isolation::RepeatableRead => "SET TRANSACTION ISOLATION LEVEL REPEATABLE READ",
        };
        sqlx::raw_sql(statement)
            .execute(self.connection())
            .await
            .map_err(|error| Failure::of(&error))?;
        Ok(())
    }

    /// Makes it write nothing from here on, as Postgres's `SET TRANSACTION READ ONLY` says: a later write is refused, and the transaction is over.
    ///
    /// # Errors
    ///
    /// The [`Failure`] of the statement.
    pub async fn read_only(&mut self) -> Result<(), Failure> {
        sqlx::raw_sql("SET TRANSACTION READ ONLY")
            .execute(self.connection())
            .await
            .map_err(|error| Failure::of(&error))?;
        Ok(())
    }

    /// Returns the connection that its statements run on: the driver's own, one of the two types of the driver that this crate hands on, so that a store runs its queries in the transaction.
    pub fn connection(&mut self) -> &mut PgConnection {
        &mut self.inner
    }

    /// Keeps all that it wrote, and answers once the server has. It first runs one statement, which shows whether Postgres failed a statement of the transaction, since Postgres answers a commit of such a transaction with no error: one round trip more than the commit. It shows no more than that: a caller who ends the transaction by hand through its connection gets no such answer, and `finish` then answers `Ok`, whatever the hand ending kept.
    ///
    /// # Errors
    ///
    /// - Where Postgres failed a statement of the transaction before: [`Failure::Reported`] with `25P02`; or where its connection went: [`Failure::Lost`]. Nothing of it was kept. A failure with no code, the driver's own, is not among these, and what the transaction wrote is kept.
    /// - Where the commit itself fails, as a deferred unique key that is already kept does: the failure, and nothing of it was kept.
    /// - [`Failure::Lost`] where the connection went during the commit, which leaves it unknown whether the transaction was kept.
    pub async fn finish(mut self) -> Result<(), Failure> {
        let span = self.span.span();
        sqlx::raw_sql("SELECT 1")
            .execute(self.connection())
            .instrument(span.clone())
            .await
            .map_err(|error| self.span.failed(&error))?;
        self.span.committing();
        self.inner
            .commit()
            .instrument(span)
            .await
            .map_err(|error| self.span.failed(&error))?;
        self.span.kept();
        Ok(())
    }
}
