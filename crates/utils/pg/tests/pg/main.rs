// SPDX-License-Identifier: Apache-2.0
//! The plumbing of Postgres, as a store's adapter takes it, against the server that `cargo xtask verify` starts.

use std::time::Duration;

use firstorder_pg::{Database, Failure, NotMade, TestDatabase, Timeouts, Transaction};

#[cfg(test)]
mod address;
#[cfg(test)]
mod bound;
#[cfg(test)]
mod failure;
#[cfg(test)]
mod fits;
#[cfg(test)]
mod key;
#[cfg(test)]
mod migrate;
#[cfg(test)]
mod test_database;
#[cfg(test)]
mod timeouts;
#[cfg(test)]
mod transaction;

/// Makes an empty database of its own, whose connections wait `lock` for a lock and let a transaction sit idle for `idle`.
async fn fresh(lock: Duration, idle: Duration) -> Result<TestDatabase, NotMade> {
    TestDatabase::create(Timeouts { lock, idle }).await
}

/// Returns the rows of the table `marks` of `database`, in order, as a new transaction reads them.
async fn marks(database: &Database) -> Result<Vec<i32>, Failure> {
    let mut transaction = database.begin().await?;
    sqlx::query_scalar("SELECT n FROM marks ORDER BY n")
        .fetch_all(transaction.connection())
        .await
        .map_err(|error| Failure::of(&error))
}

/// Runs `statements` in one transaction of `database`, and keeps it.
async fn kept(database: &Database, statements: &'static str) -> Result<(), Failure> {
    let mut transaction = database.begin().await?;
    sqlx::raw_sql(statements)
        .execute(transaction.connection())
        .await
        .map_err(|error| Failure::of(&error))?;
    transaction.finish().await
}

/// Returns the server's session that `transaction` runs on.
async fn session(transaction: &mut Transaction) -> Result<i32, Failure> {
    sqlx::query_scalar("SELECT pg_backend_pid()")
        .fetch_one(transaction.connection())
        .await
        .map_err(|error| Failure::of(&error))
}
