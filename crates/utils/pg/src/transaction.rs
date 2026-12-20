// SPDX-License-Identifier: Apache-2.0
//! One transaction, whose writes are kept together or lost together.

use sqlx::{PgConnection, Postgres};

use crate::Failure;

/// One transaction: all of its writes are kept by [`Transaction::finish`], or none is. After a statement that Postgres failed, which is a failure that carries a code, or after its connection is lost, the transaction is over: nothing of it is kept, `finish` answers a failure, and it is dropped; a try is a new transaction. That is not so where the statement ran inside a savepoint of the caller's own that the caller then rolled back to.
///
/// A failure with no code is the driver's own, such as no row where one was asked, or a value that does not read as its type: Postgres saw no failed statement, so the transaction stands, and `finish` keeps what it wrote.
///
/// Dropped unfinished, it rolls back in a task that the driver starts on the Tokio runtime: a drop outside one panics, and a lock that it held may outlive the drop by a moment, until that task has run.
pub struct Transaction {
    /// The driver's transaction, which rolls back when it is dropped.
    inner: sqlx::Transaction<'static, Postgres>,
}

impl Transaction {
    /// Returns the transaction that the driver began.
    pub(crate) const fn new(inner: sqlx::Transaction<'static, Postgres>) -> Self {
        Self { inner }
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
        sqlx::raw_sql("SELECT 1")
            .execute(self.connection())
            .await
            .map_err(|error| Failure::of(&error))?;
        self.inner
            .commit()
            .await
            .map_err(|error| Failure::of(&error))
    }
}
