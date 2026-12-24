// SPDX-License-Identifier: Apache-2.0
//! The flow's history of migrations, which brings a database to the shape that the store's queries were described against.

use flow_ports::Failure;
use pg::{Database, Unmigrated};

use crate::failures::read;

/// The table that keeps which of the flow's migrations a database has run: the flow's own, so that it numbers its migrations from 1, and named so since its first migration. The board's is `board_migrations`, and the flow's tables name none of the board's, so either history may run first.
const HISTORY: &str = "flow_migrations";

/// Runs each migration of the flow, from the crate's folder `migrations`, that `database` has not run, in one transaction, and keeps them together, as `firstorder-pg`'s `migrate` says: two runs at once take turns, and the second runs nothing again; a history that holds later migrations than these, which a newer release ran, is left as it is.
///
/// # Errors
///
/// [`Failure::Busy`] where the lock or a connection was not given in time, and [`Failure::Lost`] as anywhere; [`Failure::Corrupt`] where a migration fails, with Postgres's code, or where the history that the database keeps does not fit the flow's migrations, as one that was run and has since changed.
pub async fn migrate(database: &Database) -> Result<(), Failure> {
    pg::migrate(database, HISTORY, sqlx::migrate!(), &[])
        .await
        .map_err(|unmigrated| match unmigrated {
            Unmigrated::Failed(failure) => read(failure),
            Unmigrated::Unfit(words) => Failure::Corrupt(format!(
                "The flow's history of migrations does not fit its migrations: {words}."
            )),
        })
}
