// SPDX-License-Identifier: Apache-2.0
//! Access's history of migrations, which brings a database to the shape that the store's queries were described against.

use access_ports::Failure;
use pg::Database;

use crate::failures::unmigrated;

/// The table that keeps which of access's migrations a database has run: access's own, so that it numbers its migrations from 1, and named so since its first migration.
const HISTORY: &str = "access_migrations";

/// The names of the two database roles that access's migrations grant what each may do of access's tables, as access's page states them: the callers', and the platform's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DatabaseRoles<'a> {
    /// The callers' database role.
    pub callers: &'a str,
    /// The platform's database role.
    pub platform: &'a str,
}

/// Runs each migration of access, from the crate's folder `migrations`, that `database` has not run, in one transaction, and keeps them together, as `firstorder-pg`'s `migrate` says: two runs at once take turns, and the second runs nothing again. The migrations grant the database roles of `roles` what they may do; with none, as where a deployment runs its server as the migrations' role, they grant it to the role that runs them, which owns the tables already.
///
/// # Errors
///
/// [`Failure::Busy`] where the lock or a connection was not given in time, and [`Failure::Lost`] as anywhere; [`Failure::Corrupt`] where a migration fails, with Postgres's code, or where the history that the database keeps does not fit access's migrations, as one that was run and has since changed, or failed partway.
pub async fn migrate(database: &Database, roles: Option<DatabaseRoles<'_>>) -> Result<(), Failure> {
    let told = roles.map_or_else(Vec::new, |DatabaseRoles { callers, platform }| {
        vec![("callers", callers), ("platform", platform)]
    });
    pg::migrate(database, HISTORY, sqlx::migrate!(), &told)
        .await
        .map_err(unmigrated)
}
