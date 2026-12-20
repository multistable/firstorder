// SPDX-License-Identifier: Apache-2.0
//! The board's history of migrations, which brings a database to the shape that the store's queries were described against.

use board_ports::Failure;
use pg::{Database, Failure as Postgres};
use sqlx::migrate::MigrateError;

use crate::failures::{of, read};

/// The table that keeps which of the board's migrations a database has run. Each context keeps its history in a table of its own, so that each numbers its migrations from 1.
const HISTORY: &str = "board_migrations";

/// Runs each migration of the board, from the crate's folder `migrations`, that `database` has not run, in one transaction, and keeps them together.
///
/// Two runs at once take turns: each first takes a lock of the transaction's own, named by the history's table, which it holds until the transaction ends, whether it ends well or not. The second then finds the first's history, and runs nothing again.
///
/// # Errors
///
/// [`Failure::Busy`] where the lock or a connection was not given in time, and [`Failure::Lost`] as anywhere; [`Failure::Corrupt`] where a migration fails, with Postgres's code, or where the history that the database keeps does not fit the board's migrations, as one that was run and has since changed.
pub async fn migrate(database: &Database) -> Result<(), Failure> {
    let mut migrator = sqlx::migrate!();
    // The call is dangerous where a database keeps its history under the name that the
    // call replaces: the history would read as empty, and each migration would run again.
    // No database keeps the board's under another name, since it has had this one since
    // its first migration.
    migrator.dangerous_set_table_name(HISTORY);
    // The driver's own lock is the session's, and is let go when a run ends, before the
    // transaction is kept: a second run would take it, miss the first's history, and run
    // each migration again. After a run that failed, it is never let go, and the
    // connection back in the pool keeps it. The transaction's lock below ends with it.
    migrator.set_locking(false);
    let mut transaction = database.begin().await.map_err(read)?;
    sqlx::query!("SELECT FROM pg_advisory_xact_lock(hashtext($1))", HISTORY)
        .execute(transaction.connection())
        .await
        .map_err(|error| of(&error))?;
    migrator
        .run(transaction.connection())
        .await
        .map_err(|error| failed(&error))?;
    transaction.finish().await.map_err(read)
}

/// Reads why the migrations did not run: a failure of Postgres as the store reads it, and a history that does not fit as [`Failure::Corrupt`].
fn failed(error: &MigrateError) -> Failure {
    if let MigrateError::Execute(failure) | MigrateError::ExecuteMigration(failure, _) = error {
        return read(Postgres::of(failure));
    }
    Failure::Corrupt(format!(
        "The board's history of migrations does not fit its migrations: {error}."
    ))
}
