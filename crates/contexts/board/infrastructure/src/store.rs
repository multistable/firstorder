// SPDX-License-Identifier: Apache-2.0
//! The store on Postgres: its units, its locks and its time.

use std::collections::BTreeMap;
use std::future::{Future, ready};
use std::num::{NonZeroU16, NonZeroU32};

use board_ports::{Facts, Failure, Followed, KeptPolicy, Line, Read, Replayed, Store, Wanted};
use pg::{Database, Transaction};
use wire::Time;
use wire::board::{BoardId, CardId, PolicyNumber, Seq};
use wire::log::Entry;

use crate::failures::{of, read};
use crate::lines::{Row, fold, number, time, uuid};
use crate::steps::{self, BOARD, CARD, TIME};
use crate::{log, policies};

/// What a read that needs no unit answers until the store's reads are built: none is called yet.
const NOT_YET: &str =
    "The store on Postgres keeps the log, and does not read it outside a unit yet.";

/// The board's store on a Postgres database whose shape [`migrate`](crate::migrate) made, each unit a transaction of the database.
pub struct PostgresStore<'a> {
    /// The database, whose connections the units take.
    database: &'a Database,
}

impl<'a> PostgresStore<'a> {
    /// Returns the store on `database`.
    #[must_use]
    pub const fn new(database: &'a Database) -> Self {
        Self { database }
    }
}

impl Store for PostgresStore<'_> {
    type Unit = Transaction;

    async fn begin(&self) -> Result<Transaction, Failure> {
        self.database.begin().await.map_err(read)
    }

    async fn finish(&self, unit: Transaction) -> Result<(), Failure> {
        unit.finish().await.map_err(read)
    }

    async fn lock_board(
        &self,
        mut unit: Transaction,
        board: &BoardId,
    ) -> Result<(Transaction, NonZeroU32), Failure> {
        unit.take(BOARD, steps::board(board)).map_err(|_| {
            Failure::Misused(
                "`lock_board` came after a card's lock, after the time was read, or after a board of a greater id.",
            )
        })?;
        let next = sqlx::query_scalar!(
            "SELECT next_number FROM boards WHERE id = $1 FOR UPDATE",
            board.as_str()
        )
        .fetch_optional(unit.connection())
        .await
        .map_err(|error| of(&error))?
        .ok_or_else(|| {
            Failure::Corrupt(format!(
                "The store keeps no board `{board}`: no policy that it kept names it."
            ))
        })?;
        let next = number(next).ok_or_else(|| {
            Failure::Corrupt(format!(
                "The board `{board}`'s next number, {next}, is no card's number."
            ))
        })?;
        Ok((unit, next))
    }

    async fn lock(
        &self,
        mut unit: Transaction,
        card: CardId,
    ) -> Result<(Transaction, Option<Read>), Failure> {
        unit.take(CARD, &steps::card(card)).map_err(|_| {
            Failure::Misused(
                "`lock` came after a card of a greater id, after the time was read, or after the head.",
            )
        })?;
        let id = uuid(&card)?;
        let kept = sqlx::query_scalar!("SELECT id FROM cards WHERE id = $1 FOR UPDATE", id)
            .fetch_optional(unit.connection())
            .await
            .map_err(|error| of(&error))?;
        if kept.is_none() {
            return Ok((unit, None));
        }
        // The lines are read in a statement after the lock's, so that a unit that waited
        // for the lock reads the lines that the unit before it kept.
        let rows = sqlx::query_as!(
            Row,
            r#"SELECT seq, card, revision, (extract(epoch FROM at) * 1000000)::bigint AS "at!",
                actor, via, kind, v, body, policy, cause
            FROM events WHERE card = $1 ORDER BY revision"#,
            id
        )
        .fetch_all(unit.connection())
        .await
        .map_err(|error| of(&error))?;
        let folded = fold(id, rows)?;
        Ok((unit, Some(folded)))
    }

    async fn now(&self, mut unit: Transaction) -> Result<(Transaction, Time), Failure> {
        if !unit.taken(TIME, &[]) {
            unit.take(TIME, &[])
                .map_err(|_| Failure::Misused("The time was first read after the head."))?;
        }
        let micros = unit.time().await.map_err(read)?;
        Ok((unit, time(micros)?))
    }

    fn facts(
        &self,
        _unit: Transaction,
        _wanted: &Wanted,
    ) -> impl Future<Output = Result<(Transaction, Facts), Failure>> + Send {
        ready(Err(Failure::Misused(NOT_YET)))
    }

    async fn append(
        &self,
        unit: Transaction,
        lines: &[Line],
    ) -> Result<(Transaction, Vec<Entry>), Failure> {
        log::append(unit, lines).await
    }

    async fn keep_policy(
        &self,
        unit: Transaction,
        files: &BTreeMap<String, String>,
    ) -> Result<(Transaction, PolicyNumber), Failure> {
        policies::keep(unit, files).await
    }

    async fn policy(
        &self,
        unit: Transaction,
    ) -> Result<(Transaction, Option<KeptPolicy>), Failure> {
        policies::last(unit).await
    }

    fn read_card(
        &self,
        _card: CardId,
    ) -> impl Future<Output = Result<Option<Read>, Failure>> + Send {
        ready(Err(Failure::Misused(NOT_YET)))
    }

    fn follow(
        &self,
        _after: Option<Seq>,
        _limit: NonZeroU16,
    ) -> impl Future<Output = Result<Followed, Failure>> + Send {
        ready(Err(Failure::Misused(NOT_YET)))
    }

    fn replay(&self) -> impl Future<Output = Result<Replayed, Failure>> + Send {
        ready(Err(Failure::Misused(NOT_YET)))
    }
}
