// SPDX-License-Identifier: Apache-2.0
//! A context's history of migrations: each context runs its own through one function, and keeps their history in a table of its own, so that each numbers its migrations from 1.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use sqlx::AssertSqlSafe;
use sqlx::migrate::{Migrate, MigrateError, Migrator};

use crate::{Bound, Database, Failure, Reading, Timeouts, Transaction};

/// The start of each setting under which a run of migrations tells them a role's name: the caller's key follows it.
pub const TOLD: &str = "firstorder.";

/// The names of the callers' database role and of the platform's, which a run of migrations is told together, each as [`TOLD`] and its key, under the keys that [`DatabaseRoles::told`] says. What each role may do is its caller's to say, except the reading of the history, which a run gives each role that it is told.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DatabaseRoles<'a> {
    /// The callers' database role: the role under which a request for one key runs.
    pub callers: &'a str,
    /// The platform's database role: the role under which a program's own work runs, which may read across keys where it is bound to none.
    pub platform: &'a str,
}

impl<'a> DatabaseRoles<'a> {
    /// Returns each name under its key, `callers` and `platform`, as [`migrate`] tells them: the one home of the two keys. A crate whose migrations grant to both declares the same keys as `told` under `[package.metadata.migrations]`, and its migrations read each as [`TOLD`] and its key; its test holds both to these, by [`told_declared`] and [`told_read`].
    #[must_use]
    pub const fn told(self) -> [(&'static str, &'a str); 2] {
        [("callers", self.callers), ("platform", self.platform)]
    }
}

/// Makes the role that the transaction's setting `firstorder.made` names, where the server holds none: one that may log in, with no password and no right, whose own two timeouts are those of the settings `firstorder.made_lock` and `firstorder.made_idle`. One that the server holds and that may not log in is made so, with the same two, where the role that asks may alter it, and is left as it is where it may not. A maker that comes second waits for the first's transaction to end, and then finds the role a duplicate, which is no fault.
const MADE: &str = "DO $$ DECLARE
    made text := current_setting('firstorder.made');
    missing boolean := NOT EXISTS (SELECT FROM pg_roles WHERE rolname = made);
BEGIN
    IF missing THEN
        BEGIN
            EXECUTE format('CREATE ROLE %I NOLOGIN', made);
        EXCEPTION WHEN duplicate_object OR unique_violation THEN missing := false;
        END;
    END IF;
    IF EXISTS (SELECT FROM pg_roles WHERE rolname = made AND NOT rolcanlogin) THEN
        EXECUTE format('ALTER ROLE %I LOGIN', made);
        EXECUTE format('ALTER ROLE %I SET lock_timeout = %L', made, current_setting('firstorder.made_lock'));
        EXECUTE format('ALTER ROLE %I SET idle_in_transaction_session_timeout = %L', made, current_setting('firstorder.made_idle'));
    END IF;
EXCEPTION WHEN insufficient_privilege THEN
    IF missing THEN RAISE; END IF;
END $$";

/// Makes each of the two roles of `roles` that the server of `database` does not hold, the callers' first, both in one transaction, so that a run of migrations can be told them and a program can log in as each: each may log in, waits as `timeouts` say by its own settings, and has no password and no right, but what a run of the migrations then grants it. A role that the server holds already and that may log in is left as it is, with its rights and its settings, and asks no right of the role that `database` logs in as; one that may not is let log in and given `timeouts`, where that role may alter it, and is left as it is where it may not. Two makers of a missing role at once both end well, since the second waits for the first's transaction, as long as its connection waits for a lock; of two that at once let one role log in, Postgres may refuse the second, which ends well when it is run again.
///
/// # Errors
///
/// [`Failure::Reported`] with Postgres's code `42501` where a role is missing and the role that `database` logs in as may make none; [`Failure::Busy`] where another maker held a role past the connection's wait; and the [`Failure`] of Postgres otherwise. Neither role is made then, but that a connection lost as the transaction is being kept, [`Failure::Lost`], leaves it unknown whether the two were.
pub async fn made_roles(
    database: &Database,
    roles: DatabaseRoles<'_>,
    timeouts: Timeouts,
) -> Result<(), Failure> {
    let mut transaction = database.begin().await?;
    let [(_, lock), (_, idle)] = timeouts.settings();
    for (_, name) in roles.told() {
        sqlx::query("SELECT set_config('firstorder.made', $1, true), set_config('firstorder.made_lock', $2, true), set_config('firstorder.made_idle', $3, true)")
            .bind(name)
            .bind(&lock)
            .bind(&idle)
            .execute(transaction.connection())
            .await
            .map_err(|error| Failure::of(&error))?;
        sqlx::raw_sql(MADE)
            .execute(transaction.connection())
            .await
            .map_err(|error| Failure::of(&error))?;
    }
    transaction.finish().await
}

/// The table of a manifest under which a crate declares the keys that its migrations are told.
const DECLARED: &str = "[package.metadata.migrations]";

/// Returns the keys that `manifest`, a crate's manifest, declares that its migrations are told, in the order of their names: each quoted key of the line `told = [...]` of the table `[package.metadata.migrations]`, where the list stands on that one line; none where the table holds no such line. A key written otherwise, or a list over several lines, reads as another key or as none, so that a test that holds them to [`DatabaseRoles::told`] fails.
#[must_use]
pub fn told_declared(manifest: &str) -> BTreeSet<String> {
    let mut declaring = false;
    for line in manifest.lines().map(str::trim) {
        if line.starts_with('[') {
            declaring = line == DECLARED;
            continue;
        }
        let list = line
            .strip_prefix("told = [")
            .and_then(|rest| rest.strip_suffix(']'));
        if let (true, Some(list)) = (declaring, list) {
            return list
                .split(',')
                .map(|key| key.trim().trim_matches('"').to_owned())
                .filter(|key| !key.is_empty())
                .collect();
        }
    }
    BTreeSet::new()
}

/// Returns the keys under which `migrations` read a told role's name, each once, in the order of their names: the text after [`TOLD`] in each `current_setting('firstorder.` of their statements, up to its quote, but the key's own setting, [`Bound::SETTING`], which a row rule reads and no run is told. A test holds them to [`DatabaseRoles::told`], so that a migration that reads another key is named by its key, and not only by its failure as it runs.
#[must_use]
pub fn told_read(migrations: &Migrator) -> BTreeSet<String> {
    let opening = format!("current_setting('{TOLD}");
    migrations
        .iter()
        .flat_map(|migration| migration.sql.as_str().split(opening.as_str()).skip(1))
        .filter_map(|after| after.split_once('\'').map(|(key, _)| key))
        .filter(|key| format!("{TOLD}{key}") != Bound::SETTING)
        .map(str::to_owned)
        .collect()
}

/// Why a context's migrations did not run, or why [`fits`] could not say whether they fit, from a closed set. A run that did not end well kept nothing: no migration, and no history of one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unmigrated {
    /// Postgres failed, as [`Failure`] tells its cases apart: a migration's statement, the lock that a run takes first, or the connection. A failure of the driver's own that is none of [`Unfit`]'s is [`Failure::Reported`], with no code.
    Failed(Failure),
    /// The history that the database keeps does not fit the migrations: one of them ran and has since changed, or failed partway. A history that holds later migrations than these, which a newer release ran, fits them.
    Unfit(Unfit),
}

/// A history that does not fit a context's migrations: which history, which of its migrations, and how.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unfit {
    /// The history's table.
    pub history: &'static str,
    /// The migration's version.
    pub version: i64,
    /// How the history does not fit it.
    pub misfit: Misfit,
}

/// How a history does not fit one of a context's migrations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Misfit {
    /// The migration ran, and has changed since: the checksum that the history keeps of it is not its own.
    Changed,
    /// The migration failed partway, as the history marks it.
    Partway,
}

impl fmt::Display for Unfit {
    /// Writes which migration of which history does not fit, and how: that the migration 2 of the history `access_migrations` ran and has since changed, say.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            history,
            version,
            misfit,
        } = self;
        let how = match misfit {
            Misfit::Changed => "ran and has since changed",
            Misfit::Partway => "failed partway",
        };
        write!(
            formatter,
            "migration {version} of the history `{history}` {how}"
        )
    }
}

impl From<Unmigrated> for Reading {
    /// Reads a run that did not end well as a store reads it: a failure of Postgres as [`Reading`] reads one, and a history that does not fit as [`Reading::Corrupt`], with a sentence that says which migration of which history.
    fn from(unmigrated: Unmigrated) -> Self {
        match unmigrated {
            Unmigrated::Failed(failure) => Self::from(failure),
            Unmigrated::Unfit(unfit) => Self::Corrupt(format!(
                "A history of migrations does not fit them: {unfit}."
            )),
        }
    }
}

/// Runs each of `migrations` that `database` has not run, in one transaction, and keeps them together with their history, in the table `history`. The transaction is told the roles of `told`, each a key of the caller's and a role's name, as the setting `firstorder.` and the key, for itself alone, so that a migration reads a name with Postgres's `current_setting` and writes its policies and its grants for that role with `format('%I', …)`. No migration makes a role: the roles, the database and the right to connect to it are the administrator's, or [`made_roles`] makes the two roles first. Each role that is told may then read `history`, and write nothing of it, so that a program that logs in as it finds whether the tables fit, as [`fits`] reads them: the run grants that, and no migration, since the run makes that table.
///
/// Two runs at once take turns: each first takes a lock of the transaction's own, named by `history`, which it holds until the transaction ends, whether it ends well or not. The second then finds the first's history, and runs nothing again.
///
/// A history may hold migrations that `migrations` does not: later ones, which a newer release ran, as a release rolled back finds them. The run leaves them as they are, so that a release rolled back still starts, and runs those of `migrations` that the history lacks. Each migration leaves the schema readable by the release before it, so that such a release still reads it.
///
/// `history` is the context's own, and it names it from its first migration on. Called with another name for a history that a database keeps already, a run reads no history, and runs each migration again.
///
/// # Errors
///
/// [`Unmigrated::Failed`] where Postgres fails, and [`Unmigrated::Unfit`] where the history that the database keeps does not fit `migrations`: one of them ran and has since changed, or failed partway.
pub async fn migrate(
    database: &Database,
    history: &'static str,
    mut migrations: Migrator,
    told: &[(&str, &str)],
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
    let (keys, names): (Vec<String>, Vec<&str>) = told
        .iter()
        .map(|&(key, name)| (format!("{TOLD}{key}"), name))
        .unzip();
    sqlx::query("SELECT set_config(key, name, true) FROM unnest($1::text[], $2::text[]) AS told (key, name)")
        .bind(keys)
        .bind(&names)
        .execute(transaction.connection())
        .await
        .map_err(|error| Unmigrated::Failed(Failure::of(&error)))?;
    migrations
        .run(transaction.connection())
        .await
        .map_err(|error| unmigrated(history, &error))?;
    read_by(&mut transaction, history, &names)
        .await
        .map_err(Unmigrated::Failed)?;
    transaction.finish().await.map_err(Unmigrated::Failed)
}

/// Grants each role of `names` the reading of the history `history`, and nothing where there is none.
async fn read_by(
    transaction: &mut Transaction,
    history: &str,
    names: &[&str],
) -> Result<(), Failure> {
    let grant: Option<String> = sqlx::query_scalar(
        "SELECT format('GRANT SELECT ON %I TO ', $1::text) || string_agg(format('%I', name), ', ') FROM unnest($2::text[]) AS told (name)",
    )
    .bind(history)
    .bind(names)
    .fetch_one(transaction.connection())
    .await
    .map_err(|error| Failure::of(&error))?;
    let Some(grant) = grant else {
        return Ok(());
    };
    sqlx::raw_sql(AssertSqlSafe(grant))
        .execute(transaction.connection())
        .await
        .map(|_| ())
        .map_err(|error| Failure::of(&error))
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
/// [`Unmigrated::Failed`] where Postgres fails, and [`Unmigrated::Unfit`] where one of `migrations` ran and has since changed, or failed partway.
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
            .map_err(|error| unmigrated(history, &error))?;
        if let Some(version) = dirty {
            return Err(unfit(history, version, Misfit::Partway));
        }
        for ran in connection
            .list_applied_migrations(history)
            .await
            .map_err(|error| unmigrated(history, &error))?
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
                return Err(unfit(history, migration.version, Misfit::Changed));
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

/// Reads why the migrations of `history` did not run: a failure of Postgres; a history that does not fit them, as the driver finds it; or a failure of the driver's own, which none of these migrations meets, as one that it reports with no code.
#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "the driver's set is not closed, and every case past these is read alike"
)]
fn unmigrated(history: &'static str, error: &MigrateError) -> Unmigrated {
    match error {
        MigrateError::Execute(failure) | MigrateError::ExecuteMigration(failure, _) => {
            Unmigrated::Failed(Failure::of(failure))
        }
        MigrateError::VersionMismatch(version) => unfit(history, *version, Misfit::Changed),
        MigrateError::Dirty(version) => unfit(history, *version, Misfit::Partway),
        // The rest are the driver's own: no run of these migrations meets one, and a later
        // driver may add more.
        other => driven(other),
    }
}

/// Returns the driver's own failure `error`, which Postgres gave no code for.
fn driven(error: &MigrateError) -> Unmigrated {
    Unmigrated::Failed(Failure::Reported {
        code: None,
        words: error.to_string(),
    })
}

/// Returns that the migration `version` of `history` does not fit, as `misfit` says.
const fn unfit(history: &'static str, version: i64, misfit: Misfit) -> Unmigrated {
    Unmigrated::Unfit(Unfit {
        history,
        version,
        misfit,
    })
}
