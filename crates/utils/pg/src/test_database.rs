// SPDX-License-Identifier: Apache-2.0
//! An empty database of its own for each test, on the server that `cargo xtask verify` names, which the migrations' database role owns, and which each role that a test names when it is made reaches.

use std::env;
use std::ffi::OsString;
use std::future::Future;
use std::num::NonZeroU32;
use std::process::Command;
use std::str::FromStr;
use std::time::Duration;

use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use sqlx::{AssertSqlSafe, ConnectOptions, Connection, PgConnection};
use uuid::Uuid;

use crate::{Bound, Database, DatabaseRoles, Failure, Key, Timeouts, Transaction, migrations};

mod not_made;

pub use not_made::{NotMade, Unmade};

/// The variable that names the tests' server: its maintenance database, as a superuser.
const VARIABLE: &str = "FIRSTORDER_TEST_POSTGRES_URL";

/// What every test database's name opens with, so that one that a failed test left is known by it.
const PREFIX: &str = "firstorder_test_";

/// The lock that a maker of a test database holds on the tests' server while it makes the tests' roles where they are not, and sets their password and their settings: two makers that changed one role's row at once would fail the second. Each takes it on the server's maintenance database, in the one transaction of its statements, since an advisory lock is its database's own.
const ROLES_LOCK: &str = "SELECT pg_advisory_xact_lock(hashtext('firstorder_test_roles'))";

/// The migrations' database role, which every test database of the server shares, and which owns each test database and every table in it.
const OWNER: &str = "firstorder_test_owner";

/// Makes the migrations' database role, where the server holds none, and gives it the two rights that [`TestDatabase`] says, once.
const MADE: &str = "DO $$ BEGIN
    IF NOT EXISTS (SELECT FROM pg_roles WHERE rolname = 'firstorder_test_owner') THEN
        CREATE ROLE firstorder_test_owner LOGIN;
        GRANT SET ON PARAMETER session_replication_role TO firstorder_test_owner;
        GRANT pg_read_all_stats TO firstorder_test_owner;
    END IF;
END $$";

/// When [`TestDatabase::waiter`] and [`TestDatabase::ended`] stop asking the server, as they read it first, as the server writes a time: two seconds on by its own clock, half the time that the tests' runner gives a test (`.config/nextest.toml`), so that a session that never comes to wait, or never ends, fails its test in the test's own words and not by the runner's time limit, however loaded the machine.
const UNTIL: &str = "SELECT (clock_timestamp() + interval '2 seconds')::text";

/// The pause between two asks of [`TestDatabase::waiter`] and [`TestDatabase::ended`], which answers whether the server's clock is still before `$1`, a time that [`UNTIL`] read.
const PAUSE: &str = "SELECT clock_timestamp() < $1::timestamptz FROM pg_sleep(0.005)";

/// An empty database of its own, for one test, on the server that `FIRSTORDER_TEST_POSTGRES_URL` names, which the migrations' database role owns, and which each role that a test names when it is made, by [`TestDatabase::create_with`], reaches, by [`TestDatabase::as_role`]. Its name is new for each, so that two tests at once never meet, and [`TestDatabase::remove`] drops it. A test that fails before it leaves the database to the server.
///
/// The roles are made once for the server and never dropped, so that a store whose database was removed meets a database that is gone, as a deployment's would, and not a role that is gone. They take the password of the server's address, which every process of the tests reads, so that each reaches the roles that another made. In each test database, each role, and the tests' superuser, waits for a lock and lets a transaction sit idle as its own settings there say, which the server keeps and no connection sends. The migrations' database role is no superuser and may not pass a row rule by. A role that a test names, where the server holds none, is made so that it is neither, owns nothing and is a member of no role; a role that the server already holds keeps its rights and its memberships, and who it stands for is the caller's to say. Each named role is given the server's password, as the migrations' database role is, so that a server whose password changed still lets every process reach it. The roles are made before the database is handed out, so that no statement of a test, a grant among them, comes before them. The migrations' database role owns each test database, and may set `session_replication_role` and read every session's activity, which the tests that write past the tables' references or wait for another process's session take of it until they take the superuser's handle.
pub struct TestDatabase {
    /// The database, as the migrations' database role takes it.
    owner: Database,
    /// The database, as the tests' superuser takes it.
    superuser: Database,
    /// The roles that it was made with, in order.
    roles: Vec<String>,
    /// Its name.
    name: String,
    /// Its whole address, as the migrations' database role, with its password, which no text of this crate holds.
    address: PgConnectOptions,
    /// The tests' server, as the variable names it, which no text of this crate holds.
    server: PgConnectOptions,
}

impl TestDatabase {
    /// How long a test's role waits for a lock, and how long one of its transactions may sit idle: a wait long enough to see another unit end on a loaded machine, and short enough that a test that waits it out ends within its time.
    pub const TIMEOUTS: Timeouts = Timeouts {
        lock: Duration::from_secs(1),
        idle: Duration::from_secs(10),
    };

    /// The names of the callers' database role and of the platform's that the tests tell a run of migrations, under the keys of [`DatabaseRoles::told`], which a test names to [`TestDatabase::create_with`] and so reaches by [`TestDatabase::as_role`]: one home for the tests of every crate whose migrations are told both, so that each test names the roles that another made.
    pub const ROLES: DatabaseRoles<'static> = DatabaseRoles {
        callers: "firstorder_test_callers",
        platform: "firstorder_test_platform",
    };

    /// Makes an empty database on the tests' server, which the migrations' database role and the tests' superuser reach, each of which waits and lets a transaction sit idle there as `timeouts` say, and connects to it as the migrations' database role: [`TestDatabase::create_with`], naming no role.
    ///
    /// # Errors
    ///
    /// As [`TestDatabase::create_with`]'s.
    pub async fn create(timeouts: Timeouts) -> Result<Self, NotMade> {
        Self::create_with(timeouts, &[]).await
    }

    /// Makes an empty database on the tests' server and each role of `roles` that the server does not hold, as [`TestDatabase`] says, all of which, with the migrations' database role and the tests' superuser, wait and let a transaction sit idle there as `timeouts` say, and connects to it as the migrations' database role. It reads `FIRSTORDER_TEST_POSTGRES_URL` each time that it is called.
    ///
    /// # Errors
    ///
    /// [`NotMade::Unset`] where `FIRSTORDER_TEST_POSTGRES_URL` is not set or is empty, [`NotMade::Unreadable`] where it holds no Postgres address, and [`NotMade::Failed`] where the server fails, as where it refuses a role.
    pub async fn create_with(timeouts: Timeouts, roles: &[&str]) -> Result<Self, NotMade> {
        Self::create_on(server()?, timeouts, roles).await
    }

    /// Makes an empty database on `server`, which the tests' roles and `roles` reach, each set as `timeouts` says, and connects to it.
    async fn create_on(
        server: PgConnectOptions,
        timeouts: Timeouts,
        roles: &[&str],
    ) -> Result<Self, NotMade> {
        Self::create_named(
            server,
            format!("{PREFIX}{}", Uuid::new_v4().simple()),
            timeouts,
            roles,
        )
        .await
    }

    /// Makes an empty database of the name `name` on `server`, which the tests' roles and `roles` reach, each waiting as `timeouts` say, and connects to it as the migrations' database role. Where the server refuses a step, or the role cannot connect, it drops the database.
    async fn create_named(
        server: PgConnectOptions,
        name: String,
        timeouts: Timeouts,
        roles: &[&str],
    ) -> Result<Self, NotMade> {
        let failed = |error: sqlx::Error| NotMade::Failed(Failure::of(&error));
        let mut maintenance = PgConnection::connect_with(&server).await.map_err(failed)?;
        let made = sqlx::raw_sql(AssertSqlSafe(format!("CREATE DATABASE {name}")))
            .execute(&mut maintenance)
            .await;
        made.map_err(failed)?;
        let word = server.to_url_lossy().password().map(str::to_owned);
        let as_role = |role: &str| {
            let address = server.clone().username(role).database(&name);
            match &word {
                Some(word) => address.password(word),
                None => address,
            }
        };
        let owner = as_role(OWNER);
        let connected =
            match reached(&mut maintenance, &name, word.as_deref(), timeouts, roles).await {
                Ok(()) => Database::connect(owner.clone(), PgPoolOptions::new()).await,
                Err(error) => Err(Failure::of(&error)),
            };
        let database = match connected {
            Ok(database) => database,
            Err(failure) => {
                // The test is told why it was not made; where the drop fails too, the database stays, known by its prefix.
                let _ = sqlx::raw_sql(AssertSqlSafe(format!("DROP DATABASE {name}")))
                    .execute(&mut maintenance)
                    .await;
                return Err(NotMade::Failed(failure));
            }
        };
        maintenance.close().await.map_err(failed)?;
        let superuser = server.clone().database(&name);
        Ok(Self {
            owner: database,
            superuser: Database::lazy(superuser),
            roles: roles.iter().map(|&role| role.to_owned()).collect(),
            name,
            address: owner,
            server,
        })
    }

    /// Returns the database as the migrations' database role takes it, which owns it and every table in it: the handle that a test takes where it names none.
    #[must_use]
    pub const fn database(&self) -> &Database {
        &self.owner
    }

    /// Returns the database as the migrations' database role takes it, bound to [`TestDatabase::key`]: the handle that a test hands a store that is built from a bound database.
    #[must_use]
    pub fn bound(&self) -> Bound {
        Bound::new(self.owner.clone(), Self::key())
    }

    /// Returns the key that a test's bound database is bound to, `test`, the same for every test, so that a process of the tests that opens another's database, by [`TestDatabase::open`], binds it as its maker did.
    #[must_use]
    pub fn key() -> Key {
        Key::of_tests()
    }

    /// Returns the database as the role `role` takes it, one that the test database was made with, which [`TestDatabase`] says; none for a role that it was not made with, since a role that came after it could come after a test's grant. Each call connects again, a connection at its first use.
    #[must_use]
    pub fn as_role(&self, role: &str) -> Option<Database> {
        if !self.roles.iter().any(|made| made == role) {
            return None;
        }
        let address = self.server.clone().username(role).database(&self.name);
        Some(Database::lazy(
            match self.server.to_url_lossy().password() {
                Some(word) => address.password(word),
                None => address,
            },
        ))
    }

    /// Returns the database as the tests' superuser takes it, whom no rule binds, each connection set at its start as the test database's timeouts say: for a fault that a test plants, and for nothing that a store does.
    #[must_use]
    pub const fn superuser(&self) -> &Database {
        &self.superuser
    }

    /// Begins a transaction that takes the lock that a run of the migrations of `history` takes first, as [`migrate`](crate::migrate) says, and holds it until the transaction ends, so that a test sees a run wait for it.
    ///
    /// # Errors
    ///
    /// The [`Failure`] of the server, [`Failure::Busy`] among them where another session holds the lock past the connection's wait.
    pub async fn hold(&self, history: &str) -> Result<Transaction, Failure> {
        let mut transaction = self.owner.begin().await?;
        migrations::lock(&mut transaction, history).await?;
        Ok(transaction)
    }

    /// Returns its name, by which another process of the tests opens it with [`TestDatabase::open`].
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Connects to the test database `name`, which another process of the tests made, on the tests' server, as its superuser, each connection set at its start as `timeouts` says. It reads `FIRSTORDER_TEST_POSTGRES_URL` each time that it is called, and never drops the database, which stays its maker's to remove.
    ///
    /// # Errors
    ///
    /// [`NotMade::Unset`] where `FIRSTORDER_TEST_POSTGRES_URL` is not set or is empty, [`NotMade::Unreadable`] where it holds no Postgres address, and [`NotMade::Failed`] where the server fails, as where it holds no database of that name.
    pub async fn open(name: &str, timeouts: Timeouts) -> Result<Database, NotMade> {
        let address = server()?.database(name).options(timeouts.settings());
        Database::connect(address, PgPoolOptions::new())
            .await
            .map_err(NotMade::Failed)
    }

    /// Connects to it again as the migrations' database role, through a handle whose connections are its own, none of [`TestDatabase::database`]'s, and at most `connections`, each set at its start as `timeouts` says, over the role's own settings: a test that must know which session a transaction runs on states how many there may be, and leaves no bound to the driver's default.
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
        let address = self.address.clone().options(timeouts.settings());
        Database::connect(address, pool).await
    }

    /// Runs `statements`, the test's own, in one transaction of the migrations' database role, and keeps it: what a test writes by hand that no store writes.
    ///
    /// # Errors
    ///
    /// The [`Failure`] of the server, where a statement failed or the transaction was not kept.
    pub async fn kept(&self, statements: &'static str) -> Result<(), Failure> {
        let mut transaction = self.owner.begin().await?;
        sqlx::raw_sql(statements)
            .execute(transaction.connection())
            .await
            .map_err(|error| Failure::of(&error))?;
        transaction.finish().await
    }

    /// Returns the names of the tables of the schema `public`, in order, as a new transaction of the migrations' database role reads them.
    ///
    /// # Errors
    ///
    /// The [`Failure`] of the server, where it could not be asked.
    pub async fn tables(&self) -> Result<Vec<String>, Failure> {
        let mut transaction = self.owner.begin().await?;
        sqlx::query_scalar(
            "SELECT tablename::text FROM pg_tables WHERE schemaname = 'public' ORDER BY tablename",
        )
        .fetch_all(transaction.connection())
        .await
        .map_err(|error| Failure::of(&error))
    }

    /// Returns the process id that the server gives a session of this database that waits for a lock, once one does, whichever role it runs as: none where none came to wait within two seconds of asks by the server's clock, a pause of 5 ms between two. Postgres tells nobody when a session starts to wait, so the superuser, who sees every session, asks it, from a transaction of its own each time.
    ///
    /// # Errors
    ///
    /// The [`Failure`] of the server, where it could not be asked.
    pub async fn waiter(&self) -> Result<Option<i32>, Failure> {
        self.asked(
            "SELECT pid FROM pg_stat_activity
            WHERE datname = current_database() AND wait_event_type = 'Lock' LIMIT 1",
            None,
        )
        .await
    }

    /// Returns whether the server holds no session of the process id `pid`, once it holds none: true once it has ended that session, and at once for a process id that no session of it has, since the server keeps no record of the sessions that were; false where the session still lived after two seconds of asks by the server's clock, a pause of 5 ms between two. So a caller asks of a process id that it read from a living session, as [`TestDatabase::waiter`] or `pg_backend_pid()` gives it. A session whose program was ended lives until the server next speaks to it, as when the lock that it waited for is let go, and Postgres tells nobody when it ends, so the superuser asks it, as [`TestDatabase::waiter`] does.
    ///
    /// # Errors
    ///
    /// The [`Failure`] of the server, where it could not be asked.
    pub async fn ended(&self, pid: i32) -> Result<bool, Failure> {
        let gone = self
            .asked(
                "SELECT 1 WHERE NOT EXISTS (SELECT FROM pg_stat_activity WHERE pid = $1)",
                Some(pid),
            )
            .await?;
        Ok(gone.is_some())
    }

    /// Returns whether a session waits for a lock that `holding` holds, as the server shows it to `holding` itself: so a test sees that a run waits for the lock that [`TestDatabase::hold`] took, and not for another, as two runs of one history's migrations wait for each other. It asks once, so a caller asks once a session has come to wait, as [`TestDatabase::waiter`] says.
    ///
    /// # Errors
    ///
    /// The [`Failure`] of the server, where it could not be asked.
    pub async fn holds_a_waiter(holding: &mut Transaction) -> Result<bool, Failure> {
        sqlx::query_scalar(
            "SELECT EXISTS (SELECT FROM pg_locks WHERE NOT granted AND pg_backend_pid() = ANY (pg_blocking_pids(pid)))",
        )
        .fetch_one(holding.connection())
        .await
        .map_err(|error| Failure::of(&error))
    }

    /// Runs `first` and `second` at once, on the task that awaits it, until both end, and returns what each answered: so that a test has two units meet, as the suites of the stores ask of a store's tests.
    pub async fn both<A: Future, B: Future>(first: A, second: B) -> (A::Output, B::Output) {
        tokio::join!(first, second)
    }

    /// Returns once a session of this database waits for a lock, as [`TestDatabase::waiter`] asks it: what the suites of the stores ask of a store's tests, whose clause has no failure of its own to give.
    ///
    /// # Panics
    ///
    /// Where the server could not be asked, or no session came to wait within the waiter's time, so that the test that asked fails where it stands, in its own words.
    #[expect(
        clippy::expect_used,
        reason = "a test that asks fails where the server under it fails"
    )]
    pub async fn waiting(&self) {
        let waiter = self.waiter().await.expect("The server could not be asked.");
        assert!(
            waiter.is_some(),
            "No session of the database came to wait for a lock within the waiter's time."
        );
    }

    /// Asks the server `query` as the superuser, with `pid` as its one value where one is given, from a transaction of its own each time, until it answers a row, and no later than the time that [`UNTIL`] reads, by the server's clock; returns the first column of that row, or none.
    async fn asked(&self, query: &'static str, pid: Option<i32>) -> Result<Option<i32>, Failure> {
        let failed = |error: sqlx::Error| Failure::of(&error);
        let mut clock = self.superuser.begin().await?;
        let until: String = sqlx::query_scalar(UNTIL)
            .fetch_one(clock.connection())
            .await
            .map_err(failed)?;
        drop(clock);
        loop {
            let mut probe = self.superuser.begin().await?;
            let mut asking = sqlx::query_scalar(query);
            if let Some(pid) = pid {
                asking = asking.bind(pid);
            }
            let found: Option<i32> = asking
                .fetch_optional(probe.connection())
                .await
                .map_err(failed)?;
            if found.is_some() {
                return Ok(found);
            }
            let going: bool = sqlx::query_scalar(PAUSE)
                .bind(until.as_str())
                .fetch_one(probe.connection())
                .await
                .map_err(failed)?;
            if !going {
                return Ok(None);
            }
        }
    }

    /// Returns when each migration that the history `history` holds was installed, in microseconds since the Unix epoch, by its version: a run's migrations share the time that its transaction began, so that a test sees in what order a program ran its contexts' migrations.
    ///
    /// # Errors
    ///
    /// The [`Failure`] of the server, as where the database holds no such history.
    pub async fn installed(&self, history: &str) -> Result<Vec<i64>, Failure> {
        let mut transaction = self.owner.begin().await?;
        let installed = sqlx::query_scalar(AssertSqlSafe(format!(
            "SELECT (extract(epoch FROM installed_on) * 1000000)::bigint FROM {history} ORDER BY version"
        )))
        .fetch_all(transaction.connection())
        .await
        .map_err(|error| Failure::of(&error))?;
        transaction.finish().await?;
        Ok(installed)
    }

    /// Returns the version of each migration that the history `history` holds, in order, as a new transaction of the migrations' database role reads them: so that a test sees which migrations a run kept.
    ///
    /// # Errors
    ///
    /// The [`Failure`] of the server, as where the database holds no such history.
    pub async fn versions(&self, history: &str) -> Result<Vec<i64>, Failure> {
        let mut transaction = self.owner.begin().await?;
        let versions = sqlx::query_scalar(AssertSqlSafe(format!(
            "SELECT version FROM {history} ORDER BY version"
        )))
        .fetch_all(transaction.connection())
        .await
        .map_err(|error| Failure::of(&error))?;
        transaction.finish().await?;
        Ok(versions)
    }

    /// Gives `command` this database's whole address, as the migrations' database role, with its password, as the variable `variable` of the program's environment, so that a program that a test starts opens it. The address reaches the program's environment alone: no text of this crate holds it.
    pub fn hand_to(&self, command: &mut Command, variable: &str) {
        command.env(variable, self.address.to_url_lossy().to_string());
    }

    /// Drops it from the server, which ends every connection to it, one that a transaction of the test still holds among them, so that none is waited for; then lets its connections go. The tests' roles stay, as [`TestDatabase`] says.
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

/// Lets the migrations' database role and each of `roles` reach the test database `name`, in one transaction of the server's maintenance database, which takes [`ROLES_LOCK`] first: makes the migrations' database role, and each of `roles`, where the server holds none, sets each one's password to `word`, the server's own, or to none, gives the migrations' database role the database, and sets the two settings of each in it, and the superuser's, as `timeouts` says.
async fn reached(
    maintenance: &mut PgConnection,
    name: &str,
    word: Option<&str>,
    timeouts: Timeouts,
    roles: &[&str],
) -> Result<(), sqlx::Error> {
    let password = word.map_or_else(|| "NULL".to_owned(), quoted);
    let mut statements = vec![
        ROLES_LOCK.to_owned(),
        MADE.to_owned(),
        format!("ALTER DATABASE {name} OWNER TO {OWNER}"),
        format!("ALTER ROLE {OWNER} PASSWORD {password}"),
    ];
    let named: Vec<String> = roles.iter().map(|role| identifier(role)).collect();
    for (role, named) in roles.iter().zip(&named) {
        statements.push(format!(
            "DO $$ BEGIN
                IF NOT EXISTS (SELECT FROM pg_roles WHERE rolname = {literal}) THEN
                    CREATE ROLE {named} LOGIN;
                END IF;
            END $$",
            literal = quoted(role),
        ));
        statements.push(format!("ALTER ROLE {named} PASSWORD {password}"));
    }
    for role in [OWNER, "CURRENT_USER"]
        .into_iter()
        .chain(named.iter().map(String::as_str))
    {
        for (setting, value) in timeouts.settings() {
            statements.push(format!(
                "ALTER ROLE {role} IN DATABASE {name} SET {setting} = '{value}'"
            ));
        }
    }
    sqlx::raw_sql(AssertSqlSafe(statements.join(";\n")))
        .execute(maintenance)
        .await?;
    Ok(())
}

/// Returns `role` as an identifier of SQL, quoted, its quotes doubled.
fn identifier(role: &str) -> String {
    format!("\"{}\"", role.replace('"', "\"\""))
}

/// Returns `text` as a literal of SQL, its quotes doubled.
fn quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', "''"))
}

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
