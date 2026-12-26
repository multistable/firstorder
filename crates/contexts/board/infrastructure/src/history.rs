// SPDX-License-Identifier: Apache-2.0
//! The board's history of migrations, which brings a database to the shape that the store's queries were described against.

use board_ports::Failure;
use pg::{Database, DatabaseRoles, Fit};

use crate::failures::unmigrated;

/// The table that keeps which of the board's migrations a database has run: the board's own, so that it numbers its migrations from 1, and named so since its first migration. A run of the migrations takes the lock of this name first, which the tests' empty database holds by it.
pub const HISTORY: &str = "board_migrations";

/// Runs each migration of the board, from the crate's folder `migrations`, that `database` has not run, in one transaction, and keeps them together, as `firstorder-pg`'s `migrate` says: two runs at once take turns, and the second runs nothing again. The migrations put the row rule on each of the board's tables, and grant the database roles of `roles`, the callers' and the platform's, what each may do of them, as the board's page states it. A server that runs as one role, as the migrations' database role, names that role for both, as the role that its database names.
///
/// # Errors
///
/// [`Failure::Busy`] where the lock or a connection was not given in time, and [`Failure::Lost`] as anywhere; [`Failure::Corrupt`] where a migration fails, with Postgres's code, as one that grants does where `roles` names an empty name, or where the history that the database keeps does not fit the board's migrations, as one that was run and has since changed.
pub async fn migrate(database: &Database, roles: DatabaseRoles<'_>) -> Result<(), Failure> {
    pg::migrate(database, HISTORY, sqlx::migrate!(), &roles.told())
        .await
        .map_err(unmigrated)
}

/// Reads whether the history that `database` keeps fits the board's migrations, in a transaction that only reads, and writes nothing, as `firstorder-pg`'s `fits` says: `Fits` where each ran as it is now, later ones beside them or not, `Behind`, with the versions that have not run, where some have not, and `Unkept`, with every version, where the database keeps no history of the board's.
///
/// # Errors
///
/// [`Failure::Busy`] where a lock or a connection was not given in time, and [`Failure::Lost`] as anywhere; [`Failure::Corrupt`] where Postgres reports any other failure, with its code, or where the history does not fit the board's migrations, as [`migrate`] reads it.
pub async fn fits(database: &Database) -> Result<Fit, Failure> {
    pg::fits(database, HISTORY, sqlx::migrate!())
        .await
        .map_err(unmigrated)
}
