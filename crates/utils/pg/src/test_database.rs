// SPDX-License-Identifier: Apache-2.0
//! An empty database of its own for each test, on the server that `cargo xtask verify` names.

use std::env;
use std::ffi::OsString;
use std::fmt;
use std::num::NonZeroU32;
use std::process::Command;
use std::str::FromStr;

use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use sqlx::{AssertSqlSafe, ConnectOptions, Connection, PgConnection};
use uuid::Uuid;

use crate::{Database, Failure, Timeouts, Transaction, migrations};

/// The variable that names the tests' server: its maintenance database, as a user who may make databases.
const VARIABLE: &str = "FIRSTORDER_TEST_POSTGRES_URL";

/// What every test database's name opens with, so that one that a failed test left is known by it.
const PREFIX: &str = "firstorder_test_";

/// An empty database of its own, for one test, on the server that `FIRSTORDER_TEST_POSTGRES_URL` names. Its name is new for each, so that two tests at once never meet, and [`TestDatabase::remove`] drops it. A test that fails before it leaves the database to the server.
pub struct TestDatabase {
    /// The database, as the test takes it.
    database: Database,
    /// Its name.
    name: String,
    /// The tests' server, as the variable names it, which no text of this crate holds.
    server: PgConnectOptions,
}

impl TestDatabase {
    /// Makes an empty database on the tests' server, and connects to it, each connection set as `timeouts` says. It reads `FIRSTORDER_TEST_POSTGRES_URL` each time that it is called.
    ///
    /// # Errors
    ///
    /// [`NotMade::Unset`] where `FIRSTORDER_TEST_POSTGRES_URL` is not set or is empty, [`NotMade::Unreadable`] where it holds no Postgres address, and [`NotMade::Failed`] where the server fails.
    pub async fn create(timeouts: Timeouts) -> Result<Self, NotMade> {
        Self::create_on(server()?, timeouts).await
    }

    /// Makes an empty database on `server`, and connects to it, each connection set as `timeouts` says.
    async fn create_on(server: PgConnectOptions, timeouts: Timeouts) -> Result<Self, NotMade> {
        Self::create_named(
            server,
            format!("{PREFIX}{}", Uuid::new_v4().simple()),
            timeouts,
        )
        .await
    }

    /// Makes an empty database of the name `name` on `server`, and connects to it, each connection set as `timeouts` says. Where it cannot connect, it drops the database that it made.
    async fn create_named(
        server: PgConnectOptions,
        name: String,
        timeouts: Timeouts,
    ) -> Result<Self, NotMade> {
        let failed = |error: sqlx::Error| NotMade::Failed(Failure::of(&error));
        let mut maintenance = PgConnection::connect_with(&server).await.map_err(failed)?;
        let made = sqlx::raw_sql(AssertSqlSafe(format!("CREATE DATABASE {name}")))
            .execute(&mut maintenance)
            .await;
        made.map_err(failed)?;
        let connected = Database::connect(
            server.clone().database(&name),
            timeouts,
            PgPoolOptions::new(),
        )
        .await;
        let database = match connected {
            Ok(database) => database,
            Err(failure) => {
                // The test is told why it could not connect; where the drop fails too, the database stays, known by its prefix.
                let _ = sqlx::raw_sql(AssertSqlSafe(format!("DROP DATABASE {name}")))
                    .execute(&mut maintenance)
                    .await;
                return Err(NotMade::Failed(failure));
            }
        };
        maintenance.close().await.map_err(failed)?;
        Ok(Self {
            database,
            name,
            server,
        })
    }

    /// Returns the database.
    #[must_use]
    pub const fn database(&self) -> &Database {
        &self.database
    }

    /// Begins a transaction that takes the lock that a run of the migrations of `history` takes first, as [`migrate`](crate::migrate) says, and holds it until the transaction ends, so that a test sees a run wait for it.
    ///
    /// # Errors
    ///
    /// The [`Failure`] of the server, [`Failure::Busy`] among them where another session holds the lock past the connection's wait.
    pub async fn hold(&self, history: &str) -> Result<Transaction, Failure> {
        let mut transaction = self.database.begin().await?;
        migrations::lock(&mut transaction, history).await?;
        Ok(transaction)
    }

    /// Returns its name, by which another process of the tests opens it with [`TestDatabase::open`].
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Connects to the test database `name`, which another process of the tests made, on the tests' server, each connection set as `timeouts` says. It reads `FIRSTORDER_TEST_POSTGRES_URL` each time that it is called, and never drops the database, which stays its maker's to remove.
    ///
    /// # Errors
    ///
    /// [`NotMade::Unset`] where `FIRSTORDER_TEST_POSTGRES_URL` is not set or is empty, [`NotMade::Unreadable`] where it holds no Postgres address, and [`NotMade::Failed`] where the server fails, as where it holds no database of that name.
    pub async fn open(name: &str, timeouts: Timeouts) -> Result<Database, NotMade> {
        Database::connect(server()?.database(name), timeouts, PgPoolOptions::new())
            .await
            .map_err(NotMade::Failed)
    }

    /// Connects to it again, through a handle whose connections are its own, none of [`TestDatabase::database`]'s, and at most `connections`, each set as `timeouts` says: a test that must know which session a transaction runs on states how many there may be, and leaves no bound to the driver's default.
    ///
    /// # Errors
    ///
    /// The [`Failure`] of the server, where it could not connect.
    pub async fn connected(
        &self,
        connections: NonZeroU32,
        timeouts: Timeouts,
    ) -> Result<Database, Failure> {
        let pool = PgPoolOptions::new().max_connections(connections.get());
        Database::connect(self.server.clone().database(&self.name), timeouts, pool).await
    }

    /// Returns when each migration that the history `history` holds was installed, in microseconds since the Unix epoch, by its version: a run's migrations share the time that its transaction began, so that a test sees in what order a program ran its contexts' migrations.
    ///
    /// # Errors
    ///
    /// The [`Failure`] of the server, as where the database holds no such history.
    pub async fn installed(&self, history: &str) -> Result<Vec<i64>, Failure> {
        let mut transaction = self.database.begin().await?;
        let installed = sqlx::query_scalar(AssertSqlSafe(format!(
            "SELECT (extract(epoch FROM installed_on) * 1000000)::bigint FROM {history} ORDER BY version"
        )))
        .fetch_all(transaction.connection())
        .await
        .map_err(|error| Failure::of(&error))?;
        transaction.finish().await?;
        Ok(installed)
    }

    /// Gives `command` this database's whole address, its password among it, as the variable `variable` of the program's environment, so that a program that a test starts opens it. The address reaches the program's environment alone: no text of this crate holds it.
    pub fn hand_to(&self, command: &mut Command, variable: &str) {
        let whole = self.server.clone().database(&self.name).to_url_lossy();
        command.env(variable, whole.as_str());
    }

    /// Drops it from the server, which ends every connection to it, one that a transaction of the test still holds among them, so that none is waited for; then lets its connections go.
    ///
    /// # Errors
    ///
    /// The [`Failure`] of the server, where it could not drop it.
    pub async fn remove(self) -> Result<(), Failure> {
        let failed = |error: sqlx::Error| Failure::of(&error);
        let mut maintenance = PgConnection::connect_with(&self.server)
            .await
            .map_err(failed)?;
        let dropped = sqlx::raw_sql(AssertSqlSafe(format!(
            "DROP DATABASE {} WITH (FORCE)",
            self.name
        )))
        .execute(&mut maintenance)
        .await;
        dropped.map_err(failed)?;
        maintenance.close().await.map_err(failed)
    }
}

/// Why a test database was not made: named so, and not a failure, since a failure is Postgres's, and this is the test's want of one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotMade {
    /// `FIRSTORDER_TEST_POSTGRES_URL` is not set, or is empty.
    Unset,
    /// `FIRSTORDER_TEST_POSTGRES_URL` holds no Postgres address.
    Unreadable,
    /// The server that it names failed.
    Failed(Failure),
}

impl fmt::Display for NotMade {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unset => write!(
                formatter,
                "`{VARIABLE}` is not set. Run the tests through `cargo xtask verify`, which starts a Postgres for them, or set it to the address of a Postgres 16 whose user may make databases."
            ),
            Self::Unreadable => write!(
                formatter,
                "`{VARIABLE}` holds no Postgres address. Set it to one, as `postgresql://<user>:<password>@<host>:<port>/<database>`."
            ),
            Self::Failed(failure) => write!(
                formatter,
                "The server that `{VARIABLE}` names failed. {failure}"
            ),
        }
    }
}

impl std::error::Error for NotMade {}

/// Returns the tests' server, as `FIRSTORDER_TEST_POSTGRES_URL` names it: the one place that reads the variable.
fn server() -> Result<PgConnectOptions, NotMade> {
    address(env::var_os(VARIABLE))
}

/// Returns the tests' server from the variable's `value`: an unset or empty one is [`NotMade::Unset`], and one that is no Postgres address [`NotMade::Unreadable`], which keeps nothing of the value.
fn address(value: Option<OsString>) -> Result<PgConnectOptions, NotMade> {
    let value = value
        .filter(|value| !value.is_empty())
        .ok_or(NotMade::Unset)?;
    let text = value.to_str().ok_or(NotMade::Unreadable)?;
    PgConnectOptions::from_str(text).map_err(|_| NotMade::Unreadable)
}

#[cfg(test)]
mod tests;
