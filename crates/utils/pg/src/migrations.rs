// SPDX-License-Identifier: Apache-2.0
//! A context's history of migrations: each context runs its own through one function, and keeps their history in a table of its own, so that each numbers its migrations from 1.

use std::collections::BTreeMap;

use sqlx::migrate::{Migrate, MigrateError, Migrator};

use crate::{Database, Failure, Transaction};

/// Why a context's migrations did not run, or why [`fits`] could not say whether they fit, from a closed set. A run that did not end well kept nothing: no migration, and no history of one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unmigrated {
    /// Postgres failed, as [`Failure`] tells its cases apart: a migration's statement, the lock that a run takes first, or the connection.
    Failed(Failure),
    /// The history that the database keeps does not fit the migrations: one of them ran and has since changed, in the driver's words. A history that holds later migrations than these, which a newer release ran, fits them.
    Unfit(String),
}

/// Runs each of `migrations` that `database` has not run, in one transaction, and keeps them together with their history, in the table `history`.
///
/// Two runs at once take turns: each first takes a lock of the transaction's own, named by `history`, which it holds until the transaction ends, whether it ends well or not. The second then finds the first's history, and runs nothing again.
///
/// A history may hold migrations that `migrations` does not: later ones, which a newer release ran, as a release rolled back finds them. The run leaves them as they are, and runs those of `migrations` that the history lacks. Each migration leaves the schema readable by the release before it, so that such a release still reads it.
///
/// `history` is the context's own, and it names it from its first migration on. Called with another name for a history that a database keeps already, a run reads no history, and runs each migration again.
///
/// # Errors
///
/// [`Unmigrated::Failed`] where Postgres fails, and [`Unmigrated::Unfit`] where the history that the database keeps does not fit `migrations`: one of them ran and has since changed.
pub async fn migrate(
    database: &Database,
    history: &'static str,
    mut migrations: Migrator,
) -> Result<(), Unmigrated> {
    // The call is dangerous where a database keeps its history under the name that the
    // call replaces: the history would read as empty, and each migration would run again.
    // A context names its history from its first migration on, as the doc says.
    migrations.dangerous_set_table_name(history);
    // The driver's own lock is the session's, and is let go when a run ends, before the
    // transaction is kept: a second run would take it, miss the first's history, and run
    // each migration again. After a run that failed, it is never let go, and the
    // connection back in the pool keeps it. The transaction's lock below ends with it.
    migrations.set_locking(false);
    // A history that holds a later migration than these, which a newer release ran, is left
    // as it is: a release rolled back meets one. A migration of these that has changed since
    // it ran is still unfit.
    migrations.set_ignore_missing(true);
    let mut transaction = database.begin().await.map_err(Unmigrated::Failed)?;
    lock(&mut transaction, history)
        .await
        .map_err(Unmigrated::Failed)?;
    migrations
        .run(transaction.connection())
        .await
        .map_err(|error| unmigrated(&error))?;
    transaction.finish().await.map_err(Unmigrated::Failed)
}

/// What a database's history of migrations says of a context's migrations, as [`fits`] reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fit {
    /// Each of them ran, as it is now. The history may hold later ones, which a newer release ran.
    Fits,
    /// Some of them have not run, though the database keeps the history: its tables are older than the migrations, and a run of them would bring them there.
    Behind {
        /// The versions of the migrations that have not run, in order.
        versions: Vec<i64>,
    },
    /// The database keeps no such history, so none of them has run: no run of them ever reached it.
    Unkept {
        /// The versions of the migrations, each of which has not run, in order.
        versions: Vec<i64>,
    },
}

/// Reads whether the history `history` that `database` keeps fits `migrations`, in a transaction that only reads, and writes nothing: no migration, and no history where the database keeps none. It judges as [`migrate`] does before it runs anything, of a history that stands where a run keeps it, in the first schema of the search path, since the reading finds one anywhere on the path: a migration that ran and has since changed does not fit, nor does one that failed partway, and later migrations, which a newer release ran, do.
///
/// The history is read by the driver's own reading, which takes its name and makes no table. Whether the database keeps it at all is read by hand first, since the driver's only way to ask is to make the table.
///
/// # Errors
///
/// [`Unmigrated::Failed`] where Postgres fails, and [`Unmigrated::Unfit`] where one of `migrations` ran and has since changed, or failed partway, in the driver's words.
pub async fn fits(
    database: &Database,
    history: &'static str,
    migrations: Migrator,
) -> Result<Fit, Unmigrated> {
    let failed = |error: sqlx::Error| Unmigrated::Failed(Failure::of(&error));
    let mut reading = database.begin().await.map_err(Unmigrated::Failed)?;
    sqlx::raw_sql("SET TRANSACTION READ ONLY")
        .execute(reading.connection())
        .await
        .map_err(failed)?;
    let kept: bool = sqlx::query_scalar("SELECT to_regclass($1) IS NOT NULL")
        .bind(history)
        .fetch_one(reading.connection())
        .await
        .map_err(failed)?;
    let mut applied = BTreeMap::new();
    if kept {
        let connection = reading.connection();
        let dirty = connection
            .dirty_version(history)
            .await
            .map_err(|error| unmigrated(&error))?;
        if let Some(version) = dirty {
            return Err(unmigrated(&MigrateError::Dirty(version)));
        }
        for ran in connection
            .list_applied_migrations(history)
            .await
            .map_err(|error| unmigrated(&error))?
        {
            applied.insert(ran.version, ran.checksum);
        }
    }
    // Dropped, the transaction ends, and keeps nothing.
    drop(reading);
    let mut versions = Vec::new();
    for migration in migrations.iter() {
        if migration.migration_type.is_down_migration() {
            continue;
        }
        match applied.get(&migration.version) {
            Some(checksum) if *checksum != migration.checksum => {
                return Err(unmigrated(&MigrateError::VersionMismatch(
                    migration.version,
                )));
            }
            Some(_) => {}
            None => versions.push(migration.version),
        }
    }
    if !kept {
        return Ok(Fit::Unkept { versions });
    }
    if versions.is_empty() {
        return Ok(Fit::Fits);
    }
    Ok(Fit::Behind { versions })
}

/// Takes, in `transaction`, the lock that a run of the migrations of `history` takes first, and holds it until the transaction ends, waiting for it as long as the connection's wait for a lock.
///
/// # Errors
///
/// [`Failure::Busy`] where the lock was not given in time, and the [`Failure`] of Postgres otherwise.
pub(crate) async fn lock(transaction: &mut Transaction, history: &str) -> Result<(), Failure> {
    sqlx::query("SELECT FROM pg_advisory_xact_lock(hashtext($1))")
        .bind(history)
        .execute(transaction.connection())
        .await
        .map(|_| ())
        .map_err(|error| Failure::of(&error))
}

/// Reads why the migrations did not run: a failure of Postgres, or a history that does not fit them.
fn unmigrated(error: &MigrateError) -> Unmigrated {
    if let MigrateError::Execute(failure) | MigrateError::ExecuteMigration(failure, _) = error {
        return Unmigrated::Failed(Failure::of(failure));
    }
    Unmigrated::Unfit(error.to_string())
}
