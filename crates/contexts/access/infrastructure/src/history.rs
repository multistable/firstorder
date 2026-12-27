// SPDX-License-Identifier: Apache-2.0
//! Access's history of migrations, which brings a database to the shape that the store's queries were described against.

use access_ports::Failure;
use pg::{Database, DatabaseRoles, Fit};

use crate::failures::unmigrated;

/// The table that keeps which of access's migrations a database has run: access's own, so that it numbers its migrations from 1, and named so since its first migration. A run of the migrations takes the lock of this name first, and the store's tests name the table by it.
pub const HISTORY: &str = "access_migrations";

/// The id of the organisation whose rows a release before this one kept, which named no organisation: the one organisation that each such release served. The migration that gave access's tables the key gives each of those rows this id.
pub const LOCAL: &str = "local";

/// Reads whether the history that `database` keeps fits access's migrations, in a transaction that only reads, and writes nothing, as `firstorder-pg`'s `fits` says.
///
/// # Errors
///
/// [`Failure::Busy`] where a lock or a connection was not given in time, and [`Failure::Lost`] as anywhere; [`Failure::Corrupt`] where Postgres reports any other failure, with its code, or where the history does not fit access's migrations, as [`migrate`] reads it.
pub async fn fits(database: &Database) -> Result<Fit, Failure> {
    pg::fits(database, HISTORY, sqlx::migrate!())
        .await
        .map_err(unmigrated)
}

/// Runs each migration of access, from the crate's folder `migrations`, that `database` has not run, in one transaction, and keeps them together, as `firstorder-pg`'s `migrate` says: two runs at once take turns, and the second runs nothing again. The migrations grant the database roles of `roles`, the callers' and the platform's, what each may do of access's tables, as access's page states it. A server that runs as one role, as the migrations' database role, names that role for both, as the role that its database names.
///
/// # Errors
///
/// [`Failure::Busy`] where the lock or a connection was not given in time, and [`Failure::Lost`] as anywhere; [`Failure::Corrupt`] where a migration fails, with Postgres's code, as one that grants does where `roles` names an empty name, or where the history that the database keeps does not fit access's migrations, as one that was run and has since changed, or failed partway.
pub async fn migrate(database: &Database, roles: DatabaseRoles<'_>) -> Result<(), Failure> {
    pg::migrate(database, HISTORY, sqlx::migrate!(), &roles.told())
        .await
        .map_err(unmigrated)
}
