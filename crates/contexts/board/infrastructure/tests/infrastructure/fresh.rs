// SPDX-License-Identifier: Apache-2.0
//! A fresh database of the board's shape, and what the suite asks of a store's tests.

use std::future::Future;

use board_ports::suite::{ByHand, Stores};
use firstorder_board_infrastructure::PostgresStore;
use firstorder_board_infrastructure::testing::{Empty, TIMEOUTS};
use jiff::Timestamp;
use pg::Timeouts;
use wire::Time;

/// An empty database of its own on the tests' server, brought to the board's shape, as the store's feature `testing` makes it.
pub(crate) struct Fresh {
    /// The database.
    empty: Empty,
}

impl Fresh {
    /// Makes the database, and runs the board's migrations on it.
    pub(crate) async fn create() -> Self {
        Self {
            empty: Empty::create().await.unwrap(),
        }
    }

    /// Makes the database, and runs none of the board's migrations on it.
    pub(crate) async fn unshaped() -> Self {
        Self::unshaped_with(TIMEOUTS).await
    }

    /// Makes the database, whose units wait and sit idle as `timeouts` say, and runs none of the board's migrations on it.
    pub(crate) async fn unshaped_with(timeouts: Timeouts) -> Self {
        Self {
            empty: Empty::unshaped(timeouts).await.unwrap(),
        }
    }

    /// Drops the database from the server.
    pub(crate) async fn remove(self) {
        self.empty.remove().await.unwrap();
    }

    /// Runs `statements` in one transaction, and keeps it.
    pub(crate) async fn kept(&self, statements: &'static str) {
        let mut transaction = self.database().begin().await.unwrap();
        sqlx::raw_sql(statements)
            .execute(transaction.connection())
            .await
            .unwrap();
        transaction.finish().await.unwrap();
    }

    /// Returns the database, for what only Postgres shows.
    pub(crate) const fn database(&self) -> &pg::Database {
        self.empty.database()
    }

    /// Begins a transaction that passes the tables' references, since a write by hand stands for what a store that lost a row would hold.
    async fn by_hand(&self) -> pg::Transaction {
        let mut transaction = self.database().begin().await.unwrap();
        sqlx::raw_sql("SET LOCAL session_replication_role = replica")
            .execute(transaction.connection())
            .await
            .unwrap();
        transaction
    }
}

impl Stores for Fresh {
    type Store<'a> = PostgresStore;

    fn store(&self) -> PostgresStore {
        self.empty.store()
    }

    fn fixed(&self, at: Time) -> PostgresStore {
        let micros = Timestamp::from(at).as_microsecond();
        PostgresStore::new(self.empty.bound().fixed(micros))
    }

    async fn both<A: Future, B: Future>(&self, first: A, second: B) -> (A::Output, B::Output) {
        tokio::join!(first, second)
    }

    /// Asks Postgres whether a session of the database waits for a lock, as the store's feature `testing` asks it, until one does.
    async fn waiting(&self) {
        let waiter = self.empty.waiter().await.unwrap();
        assert!(
            waiter.is_some(),
            "No unit of the store came to wait for a lock."
        );
    }

    /// Writes `row` in a transaction that passes the tables' references, as [`Fresh::by_hand`] begins it.
    async fn write_by_hand(&self, row: ByHand) {
        let mut transaction = self.by_hand().await;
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
            ByHand::Locator(card, locator) => {
                sqlx::query("UPDATE links SET locator = $2 WHERE card = $1::uuid")
                    .bind(card.to_string())
                    .bind(locator)
                    .execute(connection)
            }
            ByHand::Unlinked(card) => sqlx::query("DELETE FROM links WHERE card = $1::uuid")
                .bind(card.to_string())
                .execute(connection),
            ByHand::Unkept(card) => sqlx::query(
                "WITH unlinked AS (DELETE FROM links WHERE card = $1::uuid)
                DELETE FROM cards WHERE id = $1::uuid",
            )
            .bind(card.to_string())
            .execute(connection),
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
