// SPDX-License-Identifier: Apache-2.0
//! A database, and the connections that its transactions take.

use sqlx::PgPool;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

use crate::{Failure, Timeouts, Transaction};

/// A Postgres database, and the connections that its transactions take: each connection is in UTC, as the driver sets it, and starts as its [`Timeouts`] say.
pub struct Database {
    /// The connections, which the driver opens as they are needed.
    pool: PgPool,
}

impl Database {
    /// Connects to the database that `address` names, each connection set as `timeouts` says, and answers once one connection is open.
    pub(crate) async fn connect(
        address: PgConnectOptions,
        timeouts: Timeouts,
    ) -> Result<Self, Failure> {
        let address = address.options(timeouts.settings());
        let pool = PgPoolOptions::new()
            .connect_with(address)
            .await
            .map_err(|error| Failure::of(&error))?;
        Ok(Self { pool })
    }

    /// Begins a transaction, on a connection of its own until it ends.
    ///
    /// # Errors
    ///
    /// [`Failure::Busy`] where no connection is free in time: a server that refuses a connection is tried again until the pool's wait ends, 30 s by the driver's default, which nothing here sets, and is then `Busy`. [`Failure::Lost`] where a connection fails in another way, and [`Failure::Reported`] where the server fails otherwise.
    pub async fn begin(&self) -> Result<Transaction, Failure> {
        self.pool
            .begin()
            .await
            .map(Transaction::new)
            .map_err(|error| Failure::of(&error))
    }

    /// Closes every connection, once each that a transaction holds is given back.
    pub(crate) async fn close(&self) {
        self.pool.close().await;
    }
}
