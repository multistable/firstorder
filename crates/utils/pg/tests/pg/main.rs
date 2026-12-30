// SPDX-License-Identifier: Apache-2.0
//! The plumbing of Postgres, as a store's adapter takes it, against the server that `cargo xtask verify` starts.

use std::time::Duration;

use firstorder_pg::{Database, Failure, NotMade, TestDatabase, Timeouts, Transaction, Unmigrated};

#[cfg(test)]
mod address;
#[cfg(test)]
mod bound;
/// What a logger writes, kept in a test's memory: one file, which every test that reads log lines reaches.
#[cfg(test)]
#[path = "../shared/captured.rs"]
mod captured;
#[cfg(test)]
mod catalogue;
#[cfg(test)]
mod characteristics;
#[cfg(test)]
mod failure;
#[cfg(test)]
mod fits;
#[cfg(test)]
mod key;
#[cfg(test)]
mod logged;
#[cfg(test)]
mod migrate;
#[cfg(test)]
mod roles;
#[cfg(test)]
mod store_database;
#[cfg(test)]
mod test_database;
#[cfg(test)]
mod timeouts;
#[cfg(test)]
mod tls;
#[cfg(test)]
mod transaction;

/// Makes an empty database of its own, whose connections wait `lock` for a lock and let a transaction sit idle for `idle`.
async fn fresh(lock: Duration, idle: Duration) -> Result<TestDatabase, NotMade> {
    fresh_with(lock, idle, &[]).await
}

/// Makes an empty database of its own and the roles `roles`, whose connections wait `lock` for a lock and let a transaction sit idle for `idle`.
async fn fresh_with(
    lock: Duration,
    idle: Duration,
    roles: &[&str],
) -> Result<TestDatabase, NotMade> {
    TestDatabase::create_with(Timeouts { lock, idle }, roles).await
}

/// Returns the rows of the table `marks` of `database`, in order, as a new transaction reads them.
async fn marks(database: &Database) -> Result<Vec<i32>, Failure> {
    let mut transaction = database.begin().await?;
    sqlx::query_scalar("SELECT n FROM marks ORDER BY n")
        .fetch_all(transaction.connection())
        .await
        .map_err(|error| Failure::of(&error))
}

/// Returns the server's session that `transaction` runs on.
async fn session(transaction: &mut Transaction) -> Result<i32, Failure> {
    sqlx::query_scalar("SELECT pg_backend_pid()")
        .fetch_one(transaction.connection())
        .await
        .map_err(|error| Failure::of(&error))
}

/// Returns the code of the failure of Postgres with which `run` ended, a run of migrations or the reading of whether a history fits them, as [`TestDatabase::code`] reads it; none where it ended well, or where the history does not fit.
fn reported<T>(run: Result<T, Unmigrated>) -> Option<String> {
    match run.err()? {
        Unmigrated::Failed(failure) => Some(TestDatabase::code(&failure)),
        Unmigrated::Unfit(_) => None,
    }
}
