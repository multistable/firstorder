// SPDX-License-Identifier: Apache-2.0
//! The board's history of migrations, which brings a database to the shape that the store's queries were described against.

use board_ports::Failure;
use pg::{Database, Unmigrated};

use crate::failures::read;

/// The table that keeps which of the board's migrations a database has run: the board's own, so that it numbers its migrations from 1, and named so since its first migration.
const HISTORY: &str = "board_migrations";

/// Runs each migration of the board, from the crate's folder `migrations`, that `database` has not run, in one transaction, and keeps them together, as `firstorder-pg`'s `migrate` says: two runs at once take turns, and the second runs nothing again.
///
/// # Errors
///
/// [`Failure::Busy`] where the lock or a connection was not given in time, and [`Failure::Lost`] as anywhere; [`Failure::Corrupt`] where a migration fails, with Postgres's code, or where the history that the database keeps does not fit the board's migrations, as one that was run and has since changed.
pub async fn migrate(database: &Database) -> Result<(), Failure> {
    pg::migrate(database, HISTORY, sqlx::migrate!())
        .await
        .map_err(|unmigrated| match unmigrated {
            Unmigrated::Failed(failure) => read(failure),
            Unmigrated::Unfit(words) => Failure::Corrupt(format!(
                "The board's history of migrations does not fit its migrations: {words}."
            )),
        })
}
