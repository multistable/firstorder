// SPDX-License-Identifier: Apache-2.0
//! A fresh database of the flow's shape, and what the suite asks of a store's tests.

use std::future::Future;
use std::num::NonZeroU32;
use std::time::Duration;

use firstorder_flow_infrastructure::{PostgresStore, migrate};
use flow_ports::suite::Stores;
use jiff::Timestamp;
use pg::{Database, TestDatabase, Timeouts, Transaction};
use wire::Time;

/// How long a unit waits for a lock, and how long it may sit idle: a wait long enough to see another unit end on a loaded machine, and short enough that a test that waits it out ends within its time.
const TIMEOUTS: Timeouts = Timeouts {
    lock: Duration::from_secs(1),
    idle: Duration::from_secs(10),
};

/// How often [`Fresh::waiting`] asks whether a unit waits, at most, a pause of 5 ms between two asks.
const ASKS: u32 = 400;

/// An empty database of its own on the tests' server, brought to the flow's shape.
pub(crate) struct Fresh {
    /// The database.
    test: TestDatabase,
}

impl Fresh {
    /// Makes the database, and runs the flow's migrations on it.
    pub(crate) async fn create() -> Self {
        let fresh = Self::unshaped().await;
        migrate(fresh.test.database()).await.unwrap();
        fresh
    }

    /// Makes the database, and runs none of the flow's migrations on it.
    pub(crate) async fn unshaped() -> Self {
        Self {
            test: TestDatabase::create(TIMEOUTS).await.unwrap(),
        }
    }

    /// Drops the database from the server.
    pub(crate) async fn remove(self) {
        self.test.remove().await.unwrap();
    }

    /// Runs `statements` in one transaction, and keeps it.
    pub(crate) async fn kept(&self, statements: &'static str) {
        let mut transaction = self.test.database().begin().await.unwrap();
        sqlx::raw_sql(statements)
            .execute(transaction.connection())
            .await
            .unwrap();
        transaction.finish().await.unwrap();
    }

    /// Returns the database, for what only Postgres shows.
    pub(crate) const fn database(&self) -> &Database {
        self.test.database()
    }

    /// Returns another handle on the database, of one connection of its own: each of its units runs on one session, and none on a session of [`Fresh::database`]'s.
    pub(crate) async fn alone(&self) -> Database {
        self.test
            .connected(NonZeroU32::MIN, TIMEOUTS)
            .await
            .unwrap()
    }
}

impl Stores for Fresh {
    type Store = PostgresStore;

    fn store(&self) -> PostgresStore {
        PostgresStore::new(self.test.database().clone())
    }

    async fn begin(&self, at: Time) -> Transaction {
        let micros = Timestamp::from(at).as_microsecond();
        self.test.database().fixed(micros).begin().await.unwrap()
    }

    async fn finish(&self, unit: Transaction) {
        unit.finish().await.unwrap();
    }

    async fn both<A: Future, B: Future>(&self, first: A, second: B) -> (A::Output, B::Output) {
        tokio::join!(first, second)
    }

    /// Asks Postgres, from a transaction of its own each time, whether a session of the database waits for a lock: Postgres tells nobody when one starts to.
    async fn waiting(&self) {
        for _ in 0..ASKS {
            let mut probe = self.test.database().begin().await.unwrap();
            let waits: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM pg_stat_activity
                WHERE datname = current_database() AND wait_event_type = 'Lock')",
            )
            .fetch_one(probe.connection())
            .await
            .unwrap();
            if waits {
                return;
            }
            sqlx::query("SELECT pg_sleep(0.005)")
                .execute(probe.connection())
                .await
                .unwrap();
        }
        panic!("No unit of the store came to wait for a lock within {ASKS} asks.");
    }
}
