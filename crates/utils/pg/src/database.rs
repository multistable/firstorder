// SPDX-License-Identifier: Apache-2.0
//! A database, and the connections that its transactions take.

use sqlx::PgPool;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use tracing::Instrument as _;

use crate::transaction::TransactionSpan;
use crate::{Address, Failure, Key, Timeouts, Transaction};

/// A Postgres database, and the connections that its transactions take: each connection is in UTC, as the driver sets it, and waits for a lock and lets a transaction sit idle as its user's own settings say, or as the [`Timeouts`] that it was opened with say over them. It is bound to no key: its transactions set none, so a table's row rule gives them none of its rows where the rule binds their role, one that owns no table under it, is a member of no role that does, is no superuser and may not pass it by, but where a policy of the table lets that role read across keys, as [`Across`](crate::Across) says; the table's owner, a member of its role and a superuser read every row. [`Bound`](crate::Bound) is the same database bound to one.
///
/// A clone is another handle on the same connections, with the same clock.
#[derive(Clone)]
pub struct Database {
    /// The connections, which the driver opens as they are needed.
    pool: PgPool,
    /// Where each transaction's one time comes from.
    clock: Clock,
}

/// Where a transaction's one time comes from.
#[derive(Clone, Copy)]
enum Clock {
    /// The server's clock, read at the transaction's first ask.
    Server,
    /// A time that a test fixed, in microseconds since the Unix epoch.
    Fixed(i64),
}

impl Database {
    /// Connects to the database that `address` names, through connections that `pool` bounds, each set as the address and its user's own settings say, and answers once one connection is open.
    pub(crate) async fn connect(
        address: PgConnectOptions,
        pool: PgPoolOptions,
    ) -> Result<Self, Failure> {
        let pool = pool
            .connect_with(address)
            .await
            .map_err(|error| Failure::of(&error))?;
        Ok(Self {
            pool,
            clock: Clock::Server,
        })
    }

    /// Returns a handle on the database that `address` names, which opens no connection until its first transaction, so that a handle that a test never takes costs the server nothing.
    pub(crate) fn lazy(address: PgConnectOptions) -> Self {
        Self {
            pool: PgPoolOptions::new().connect_lazy_with(address),
            clock: Clock::Server,
        }
    }

    /// Connects to the database at `address`, each connection set as `timeouts` says, over its user's own settings, and answers once one connection is open.
    ///
    /// # Errors
    ///
    /// [`Failure::Busy`] where no connection was made before the pool's wait ended, 30 s by the driver's default, as where the server refuses each one; [`Failure::Lost`] where none could be made in another way, as where the host or the socket is not found; [`Failure::Unbelieved`] where the server's certificate was refused; [`Failure::Reported`] where the server refused it, as with Postgres's code for a password that fails, `28P01`.
    pub async fn open(address: &Address, timeouts: Timeouts) -> Result<Self, Failure> {
        let address = address.options().clone().options(timeouts.settings());
        Self::connect(address, PgPoolOptions::new()).await
    }

    /// Returns another handle on the same connections, whose transactions each answer `micros`, in microseconds since the Unix epoch, as their one time, and never read the server's clock: the clock of a test, which fixes the time that it writes.
    #[must_use]
    pub fn fixed(&self, micros: i64) -> Self {
        Self {
            pool: self.pool.clone(),
            clock: Clock::Fixed(micros),
        }
    }

    /// Returns the name of the role that its connections log in as, as its address gives it, or Postgres's own variables where the address names none, and as the driver takes it: a caller that tells its migrations the roles to grant to names its own so.
    #[must_use]
    pub fn role(&self) -> String {
        self.pool.connect_options().get_username().to_owned()
    }

    /// Begins a transaction, on a connection of its own until it ends.
    ///
    /// # Errors
    ///
    /// [`Failure::Busy`] where no connection is free in time: a server that refuses a connection is tried again until the pool's wait ends, 30 s by the driver's default, which nothing here sets, and is then `Busy`. [`Failure::Lost`] where a connection fails in another way, [`Failure::Unbelieved`] where the certificate of the server that a new one reached was refused, and [`Failure::Reported`] where the server fails otherwise.
    pub async fn begin(&self) -> Result<Transaction, Failure> {
        self.begin_for(None).await
    }

    /// Begins a transaction as [`Database::begin`] does, which its caller binds to `key` next where it gives one: the transaction's span says the key from its opening, so that one that could not be begun says whose it was. The span opens before the wait for a connection, and closes when the transaction is finished or dropped.
    pub(crate) async fn begin_for(&self, key: Option<&Key>) -> Result<Transaction, Failure> {
        let time = match self.clock {
            Clock::Server => None,
            Clock::Fixed(micros) => Some(micros),
        };
        let mut span = TransactionSpan::open(&self.pool.connect_options(), key);
        match self.pool.begin().instrument(span.span()).await {
            Ok(inner) => Ok(Transaction::new(inner, time, span)),
            Err(error) => Err(span.failed(&error)),
        }
    }
}
