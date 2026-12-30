// SPDX-License-Identifier: Apache-2.0
//! A database whose password is asked again on a timer: the port that gives the password, the opening of a database with it, and the task that asks.
//!
//! A server reads a password only as a connection opens, and the driver asks nobody for one then: it sends the one that the pool's options hold. So the answer of each ask goes into those options, for the connections that the pool opens afterwards, and a connection that is open already stays as it is.

use std::error::Error;
use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use sqlx::PgPool;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use tokio::task::JoinSet;
use tokio::time::{Interval, MissedTickBehavior, interval, timeout};

use super::Database;
use crate::{Address, Failure};

/// How long passes from one ask to the next: five minutes, so that a password that lives for fifteen still opens connections after two asks in a row that gave none.
const EVERY: Duration = Duration::from_mins(5);

/// Where a database's connections get a password that does not last: a port, since the source stands outside the program and this crate knows none. Whoever opens the database hands one in.
pub trait PasswordSource: Send + Sync + 'static {
    /// Returns the password with which a connection that is opened from now on logs in.
    ///
    /// # Errors
    ///
    /// [`NoPassword`] where it has none to give.
    fn password(&self) -> impl Future<Output = Result<Password, NoPassword>> + Send;
}

/// A password that a [`PasswordSource`] gave. It is a secret: it has no `Display`, and its `Debug` writes nothing of it.
pub struct Password(String);

impl Password {
    /// Returns `text` as a password.
    #[must_use]
    pub const fn new(text: String) -> Self {
        Self(text)
    }
}

impl fmt::Debug for Password {
    /// Writes that it is a password, and nothing of it.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Password(..)")
    }
}

/// Why a [`PasswordSource`] gave no password.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoPassword {
    /// The word that names why, which a log line and a refusal hold: a constant of the program's, as `no_credentials`, and never a text that came from outside, which may hold a secret or an address.
    pub code: &'static str,
}

impl NoPassword {
    /// The source did not answer before the next ask was due.
    const LATE: Self = Self { code: "late" };
}

/// Why [`Database::open_asking`] did not open a database.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unopened {
    /// The address asks for no server that is checked, and the driver sends a password in clear to a server that asks for it so. Neither the source nor the server was asked anything.
    Unchecked,
    /// The source gave no first password. The server was asked nothing.
    NoPassword(NoPassword),
    /// The database was not opened with the password that the source gave.
    Failed(Failure),
}

impl fmt::Display for Unopened {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unchecked => formatter.write_str(
                "The database's address does not ask for a server that is checked, by an `sslmode` of `verify-full` and an `sslrootcert`, and a password that is asked again is sent to no other.",
            ),
            Self::NoPassword(NoPassword { code }) => write!(
                formatter,
                "The source of the database's password gave none: `{code}`."
            ),
            Self::Failed(failure) => write!(formatter, "{failure}"),
        }
    }
}

impl Error for Unopened {}

impl Database {
    /// Connects to the database at `address` as [`Database::open`] does, with the password that `source` gives in the place of any that the address or the environment holds, and asks `source` again every five minutes, for the connections that are opened afterwards. A connection that is open already stays.
    ///
    /// The first password is asked before any connection is opened. A later ask that gives none leaves the last password in use, and is one log line, `database.password`, with the source's code; the next ask tries again. The asking is a task of the runtime that this is called on, and ends as the last handle on the connections is dropped, though a transaction may still run on one of them.
    ///
    /// # Errors
    ///
    /// - [`Unopened::Unchecked`] where `address` asks for no server that is checked.
    /// - [`Unopened::NoPassword`] where `source` gave no first password, or did not answer in five minutes.
    /// - [`Unopened::Failed`] where no connection was opened with it, as [`Database::open`] says.
    pub async fn open_asking(
        address: &Address,
        source: impl PasswordSource,
    ) -> Result<Self, Unopened> {
        if !address.checks_its_server() {
            return Err(Unopened::Unchecked);
        }
        let mut asks = interval(EVERY);
        asks.set_missed_tick_behavior(MissedTickBehavior::Delay);
        // The first is due at once: it is the opening's own.
        asks.tick().await;
        let Password(first) = ask(&source).await.map_err(Unopened::NoPassword)?;
        let options = address.options().clone().password(&first);
        let mut database = Self::connect(options, PgPoolOptions::new())
            .await
            .map_err(Unopened::Failed)?;
        let mut asking = JoinSet::new();
        asking.spawn(ask_again(database.pool.clone(), source, asks));
        database.asking = Some(Arc::new(asking));
        Ok(database)
    }
}

/// Asks `source` each time that `asks` says, for the connections that `pool` opens from then on, until the pool is closed, which ends an ask that waits for its answer too.
async fn ask_again(pool: PgPool, source: impl PasswordSource, mut asks: Interval) {
    let mut closed = pool.close_event();
    while closed
        .do_until(renew(&pool, &source, &mut asks))
        .await
        .is_ok()
    {}
}

/// Waits until `asks` says that an ask is due, and puts the password that `source` then gives in the options of `pool`; where it gives none, the last one stays there, and a log line says why.
async fn renew(pool: &PgPool, source: &impl PasswordSource, asks: &mut Interval) {
    asks.tick().await;
    match ask(source).await {
        Ok(Password(given)) => {
            let options = PgConnectOptions::clone(&pool.connect_options());
            pool.set_connect_options(options.password(&given));
        }
        Err(NoPassword { code }) => {
            tracing::warn!(event = "database.password", outcome = "failed", code);
        }
    }
}

/// Asks `source` for a password, and reads one that does not answer before the next ask is due as one that gave none.
async fn ask(source: &impl PasswordSource) -> Result<Password, NoPassword> {
    timeout(EVERY, source.password())
        .await
        .unwrap_or(Err(NoPassword::LATE))
}

#[cfg(test)]
mod tests;
