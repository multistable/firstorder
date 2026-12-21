// SPDX-License-Identifier: Apache-2.0
//! A fresh database of the board's shape, and what the suite asks of a store's tests.

use std::future::Future;
use std::time::Duration;

use board_ports::suite::{ByHand, Stores};
use firstorder_board_infrastructure::{PostgresStore, migrate};
use jiff::Timestamp;
use pg::{TestDatabase, Timeouts};
use wire::Time;

/// How long a unit waits for a lock, and how long it may sit idle: a wait long enough to see another unit end on a loaded machine, and short enough that a test that waits it out ends within its time.
const TIMEOUTS: Timeouts = Timeouts {
    lock: Duration::from_secs(1),
    idle: Duration::from_secs(10),
};

/// How often [`Fresh::waiting`] asks whether a unit waits, at most, a pause of 5 ms between two asks.
const ASKS: u32 = 400;

/// An empty database of its own on the tests' server, brought to the board's shape.
pub(crate) struct Fresh {
    /// The database.
    test: TestDatabase,
}

impl Fresh {
    /// Makes the database, and runs the board's migrations on it.
    pub(crate) async fn create() -> Self {
        let fresh = Self::unshaped().await;
        migrate(fresh.test.database()).await.unwrap();
        fresh
    }

    /// Makes the database, and runs none of the board's migrations on it.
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
    pub(crate) const fn database(&self) -> &pg::Database {
        self.test.database()
    }
}

impl Stores for Fresh {
    type Store<'a> = PostgresStore;

    fn store(&self) -> PostgresStore {
        PostgresStore::new(self.test.database().clone())
    }

    fn fixed(&self, at: Time) -> PostgresStore {
        let micros = Timestamp::from(at).as_microsecond();
        PostgresStore::new(self.test.database().fixed(micros))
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

    async fn write_by_hand(&self, row: ByHand) {
        let mut transaction = self.test.database().begin().await.unwrap();
        let connection = transaction.connection();
        match row {
            ByHand::Head(seq) => sqlx::query("UPDATE head SET seq = $1")
                .bind(i64::try_from(seq).unwrap())
                .execute(connection),
            ByHand::NextNumber(board, next) => {
                sqlx::query("UPDATE boards SET next_number = $2 WHERE id = $1")
                    .bind(board.to_string())
                    .bind(i64::try_from(next).unwrap())
                    .execute(connection)
            }
            ByHand::Revision(card, revision) => {
                sqlx::query("UPDATE cards SET revision = $2 WHERE id = $1::uuid")
                    .bind(card.to_string())
                    .bind(i64::try_from(revision).unwrap())
                    .execute(connection)
            }
            ByHand::Board(card, board) => {
                sqlx::query("UPDATE cards SET board = $2 WHERE id = $1::uuid")
                    .bind(card.to_string())
                    .bind(board.to_string())
                    .execute(connection)
            }
            ByHand::Number(card, number) => {
                sqlx::query("UPDATE cards SET number = $2 WHERE id = $1::uuid")
                    .bind(card.to_string())
                    .bind(i64::try_from(number).unwrap())
                    .execute(connection)
            }
            ByHand::Kept {
                actor,
                key,
                card,
                command,
                receipt,
            } => sqlx::query(
                "INSERT INTO keys (actor, key, card, command, receipt, at)
                VALUES ($1::uuid, $2, $3::uuid, $4, $5, now())",
            )
            .bind(actor.to_string())
            .bind(key.as_str().to_owned())
            .bind(card.to_string())
            .bind(command)
            .bind(receipt)
            .execute(connection),
            ByHand::Line { card, kind, v } => sqlx::query(
                "WITH head AS (UPDATE head SET seq = seq + 1 RETURNING seq),
                card AS (UPDATE cards SET revision = revision + 1 WHERE id = $1::uuid
                    RETURNING id, revision)
                INSERT INTO events (seq, card, revision, at, actor, via, kind, v, body, policy, cause)
                SELECT head.seq, card.id, card.revision, now(), card.id, 'engine', $2, $3, '{}', 1, NULL
                FROM head, card",
            )
            .bind(card.to_string())
            .bind(kind)
            .bind(i32::from(v.get()))
            .execute(connection),
        }
        .await
        .unwrap();
        transaction.finish().await.unwrap();
    }
}
