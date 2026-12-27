// SPDX-License-Identifier: Apache-2.0
//! The flow's history of migrations, which brings a database to the shape that the store's queries were described against.

use flow_ports::Failure;
use pg::{Database, DatabaseRoles, Fit};

use crate::failures::unmigrated;

/// The table that keeps which of the flow's migrations a database has run: the flow's own, so that it numbers its migrations from 1, and named so since its first migration. The board's is `board_migrations`, and the flow's tables name none of the board's, so either history may run first. A run of the migrations takes the lock of this name first, which the store's tests hold by it.
pub const HISTORY: &str = "flow_migrations";

/// Reads whether the history that `database` keeps fits the flow's migrations, in a transaction that only reads, and writes nothing, as `firstorder-pg`'s `fits` says.
///
/// # Errors
///
/// [`Failure::Busy`] where a lock or a connection was not given in time, and [`Failure::Lost`] as anywhere; [`Failure::Corrupt`] where Postgres reports any other failure, with its code, or where the history does not fit the flow's migrations, as [`migrate`] reads it.
pub async fn fits(database: &Database) -> Result<Fit, Failure> {
    pg::fits(database, HISTORY, sqlx::migrate!())
        .await
        .map_err(unmigrated)
}

/// Runs each migration of the flow, from the crate's folder `migrations`, that `database` has not run, in one transaction, and keeps them together, as `firstorder-pg`'s `migrate` says: two runs at once take turns, and the second runs nothing again; a history that holds later migrations than these, which a newer release ran, is left as it is. The migrations put a row rule on the flow's tables that carry an organisation, for the database roles of `roles`, the callers' and the platform's, and grant the platform's what it may do of the flow's tables, and the callers' nothing, as the flow's page states it. A server that runs as one role, as the migrations' database role, names that role for both, as the role that its database names.
///
/// # Errors
///
/// [`Failure::Busy`] where the lock or a connection was not given in time, and [`Failure::Lost`] as anywhere; [`Failure::Corrupt`] where a migration fails, with Postgres's code, as one that grants does where `roles` names an empty name, or where the history that the database keeps does not fit the flow's migrations, as one that was run and has since changed.
pub async fn migrate(database: &Database, roles: DatabaseRoles<'_>) -> Result<(), Failure> {
    pg::migrate(database, HISTORY, sqlx::migrate!(), &roles.told())
        .await
        .map_err(unmigrated)
}
