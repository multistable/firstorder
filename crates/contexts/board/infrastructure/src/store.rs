// SPDX-License-Identifier: Apache-2.0
//! The store on Postgres: its units, its locks and its time.

use std::collections::BTreeMap;
use std::num::{NonZeroU16, NonZeroU32};

use board_ports::{
    CardNamed, Chained, Facts, Failure, Followed, KeptObject, KeptPolicy, KeptReceipt, Line,
    ListReader, ListedAsks, ListedCards, Locking, NOT_ITS_ORGANISATIONS, Paged, PolicyAndObject,
    PolicyAndObjects, Read, Replay, Store, Wanted, WithLines,
};
use pg::{Bound, Transaction};
use wire::Time;
use wire::board::{
    ActorId, BoardId, CardFilter, CardId, Command, CommandKey, PolicyNumber, Receipt, Seq,
};
use wire::log::Entry;
use wire::object::Id;

use crate::failures::{of, read};
use crate::lines::{Readable, fold, number, of_card, readable, time};
use crate::log::Salts;
use crate::steps::{self, BOARD, CARD, TIME};
use crate::{facts, keys, links, log, policies, reads};

/// The board's store on a Postgres database whose shape [`migrate`](crate::migrate) made, of the one organisation that its database is bound to: each unit a transaction bound to that organisation, and each read outside a unit one of its own, bound to it too. Every statement names the organisation as well, so that a database role that owns the tables, which no row rule binds, still reaches no other's rows. A clone is the same store: it takes its connections from the same database.
#[derive(Clone)]
pub struct PostgresStore {
    /// The database, bound to the store's organisation by its id as its key, whose connections the units take, and whose clock gives each unit its time.
    database: Bound,
    /// Where the salt of each line that it writes comes from.
    salts: Salts,
}

impl PostgresStore {
    /// Returns the store of the organisation that `database` is bound to, by its id as its key, so that each of its units and reads sets that key first. It is built from a bound database alone: one bound to none is refused as it is built. Of these two, the first compiles, since it binds the database first, and the second, which does not, is refused:
    ///
    /// ```
    /// fn built(database: pg::Database) -> firstorder_board_infrastructure::PostgresStore {
    ///     let database = pg::Bound::new(database, pg::Key::read("acme").unwrap());
    ///     firstorder_board_infrastructure::PostgresStore::new(database)
    /// }
    /// ```
    ///
    /// ```compile_fail,E0308
    /// fn built(database: pg::Database) -> firstorder_board_infrastructure::PostgresStore {
    ///     firstorder_board_infrastructure::PostgresStore::new(database)
    /// }
    /// ```
    #[must_use]
    pub const fn new(database: Bound) -> Self {
        Self {
            database,
            salts: Salts::Drawn,
        }
    }

    /// Returns the store with the salts of its lines taken from `salts`, for a test whose digests are the same at each run.
    #[cfg(feature = "testing")]
    pub(crate) fn salted(self, salts: Salts) -> Self {
        Self { salts, ..self }
    }

    /// Returns the store's organisation's id, as its key, where `unit` is bound to it.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] of [`NOT_ITS_ORGANISATIONS`] where `unit` is bound to no organisation, or to another.
    pub(crate) fn ours(&self, unit: &Transaction) -> Result<&str, Failure> {
        if !self.database.binds(unit) {
            return Err(Failure::Misused(NOT_ITS_ORGANISATIONS));
        }
        Ok(self.database.key().as_str())
    }
}

impl Store for PostgresStore {
    type Unit = Transaction;

    async fn begin(&self) -> Result<Transaction, Failure> {
        self.database.begin().await.map_err(read)
    }

    async fn finish(&self, unit: Transaction) -> Result<(), Failure> {
        self.ours(&unit)?;
        unit.finish().await.map_err(read)
    }

    async fn receipt(
        &self,
        unit: Transaction,
        actor: ActorId,
        key: &CommandKey,
    ) -> Result<(Transaction, Option<KeptReceipt>), Failure> {
        let org = self.ours(&unit)?;
        keys::receipt(unit, org, actor, key).await
    }

    async fn lock_board(
        &self,
        mut unit: Transaction,
        board: &BoardId,
    ) -> Result<(Transaction, NonZeroU32), Failure> {
        let org = self.ours(&unit)?;
        unit.take(BOARD, steps::board(board)).map_err(|_| {
            Failure::Misused(
                "`lock_board` came after a card's lock, after the time was read, or after a board of a greater id.",
            )
        })?;
        // Not `FOR UPDATE`, which bars a check that a card's board is there. Postgres makes that
        // check again of a kept card whose row one unit writes twice, and by then the unit holds
        // the log's head, for which a unit that holds this lock may be waiting.
        let next = sqlx::query_scalar!(
            "SELECT next_number FROM boards WHERE org = $1 AND id = $2 FOR NO KEY UPDATE",
            org,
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
        let org = self.ours(&unit)?;
        unit.take(CARD, &steps::card(card)).map_err(|_| {
            Failure::Misused(
                "`lock` came after a card of a greater id, after the time was read, or after the head.",
            )
        })?;
        let id = card.as_uuid();
        let kept = sqlx::query_scalar!(
            "SELECT board FROM cards WHERE org = $1 AND id = $2 FOR UPDATE",
            org,
            id
        )
        .fetch_optional(unit.connection())
        .await
        .map_err(|error| of(&error))?;
        let Some(board) = kept else {
            return Ok((unit, None));
        };
        // The lines are read in a statement after the lock's, so that a unit that waited
        // for the lock reads the lines that the unit before it kept.
        let rows = of_card(&mut unit, org, id).await?;
        let folded = fold(id, &board, rows)?;
        Ok((unit, Some(folded)))
    }

    async fn lock_if_free(
        &self,
        mut unit: Transaction,
        card: CardId,
    ) -> Result<Locking<Transaction>, Failure> {
        let org = self.ours(&unit)?;
        if unit.taken(CARD, &steps::skipped(card)) {
            return Err(Failure::Misused(
                "`lock_if_free` came again for a card that the unit skipped.",
            ));
        }
        let id = card.as_uuid();
        // One statement, so one snapshot: whether the card is kept, and whether the unit
        // locked it, skipping a row that another unit holds rather than waiting for it.
        let found = sqlx::query!(
            r#"SELECT EXISTS (SELECT 1 FROM cards WHERE org = $1 AND id = $2) AS "kept!",
                      (SELECT board FROM cards WHERE org = $1 AND id = $2 FOR UPDATE SKIP LOCKED) AS mine"#,
            org,
            id
        )
        .fetch_one(unit.connection())
        .await
        .map_err(|error| of(&error))?;
        // Which step the unit takes hangs on what it found, so the order is checked after the
        // statement, which waited for nothing: a unit out of order is dropped with its failure,
        // and the lock that it took with it.
        let step = if found.kept && found.mine.is_none() {
            steps::skipped(card)
        } else {
            steps::card(card)
        };
        unit.take(CARD, &step).map_err(|_| {
            Failure::Misused(
                "`lock_if_free` came after a card of a greater id, after the time was read, or after the head.",
            )
        })?;
        let Some(board) = found.mine else {
            return Ok(if found.kept {
                Locking::Elsewhere(unit)
            } else {
                Locking::NoCard(unit)
            });
        };
        let rows = of_card(&mut unit, org, id).await?;
        let folded = fold(id, &board, rows)?;
        Ok(Locking::Locked(unit, folded))
    }

    async fn lines(
        &self,
        mut unit: Transaction,
        card: CardId,
    ) -> Result<(Transaction, Vec<Entry>), Failure> {
        let org = self.ours(&unit)?;
        if !unit.taken(CARD, &steps::card(card)) {
            return Err(Failure::Misused(
                "`lines` came for a card that the unit has not locked.",
            ));
        }
        let rows = of_card(&mut unit, org, card.as_uuid()).await?;
        let mut entries = Vec::with_capacity(rows.len());
        for row in rows {
            match readable(row)? {
                Readable::Entry(entry) => entries.push(*entry),
                Readable::Newer { kind: _, v: _ } => {
                    return Err(Failure::Misused(
                        "`lines` came for a card that holds a line that a newer program wrote, which its lock read as newer.",
                    ));
                }
            }
        }
        Ok((unit, entries))
    }

    async fn turn_begun(&self, mut unit: Transaction) -> Result<(Transaction, bool), Failure> {
        let org = self.ours(&unit)?;
        // The kind is written here as the index of the starts writes it: a statement planned
        // once for every kind that a parameter may hold is not read by that index. And it asks
        // for the first start, since asked for any, Postgres may read the log until it meets
        // one, and all of it where this organisation began none.
        let begun = sqlx::query_scalar!(
            r#"SELECT (SELECT seq FROM events WHERE org = $1 AND kind = 'turn.started'
                ORDER BY seq LIMIT 1) IS NOT NULL AS "begun!""#,
            org
        )
        .fetch_one(unit.connection())
        .await
        .map_err(|error| of(&error))?;
        Ok((unit, begun))
    }

    async fn now(&self, mut unit: Transaction) -> Result<(Transaction, Time), Failure> {
        self.ours(&unit)?;
        if !unit.taken(TIME, &[]) {
            unit.take(TIME, &[]).map_err(|_| {
                Failure::Misused("The time was first read after an arrival or after the head.")
            })?;
        }
        let micros = unit.time().await.map_err(read)?;
        Ok((unit, time(micros)?))
    }

    async fn facts(
        &self,
        unit: Transaction,
        wanted: &Wanted,
    ) -> Result<(Transaction, Facts), Failure> {
        let org = self.ours(&unit)?;
        facts::facts(unit, org, wanted).await
    }

    async fn append(
        &self,
        unit: Transaction,
        lines: &[Line],
    ) -> Result<(Transaction, Vec<Entry>), Failure> {
        let org = self.ours(&unit)?;
        log::append(unit, org, &self.salts, lines).await
    }

    async fn keep_receipt(
        &self,
        unit: Transaction,
        actor: ActorId,
        key: &CommandKey,
        card: CardId,
        command: &Command,
        receipt: &Receipt,
    ) -> Result<Transaction, Failure> {
        let org = self.ours(&unit)?;
        keys::keep(unit, org, actor, key, card, command, receipt).await
    }

    async fn lock_policy(&self, unit: Transaction) -> Result<Transaction, Failure> {
        let org = self.ours(&unit)?;
        policies::lock(unit, org).await
    }

    async fn keep_policy(
        &self,
        unit: Transaction,
        files: &BTreeMap<String, String>,
    ) -> Result<(Transaction, PolicyNumber), Failure> {
        let org = self.ours(&unit)?;
        policies::keep(unit, org, files).await
    }

    async fn policy(
        &self,
        unit: Transaction,
    ) -> Result<(Transaction, Option<KeptPolicy>), Failure> {
        let org = self.ours(&unit)?;
        policies::last(unit, org).await
    }

    async fn policy_and_object(
        &self,
        unit: Transaction,
        collection: &str,
        id: &Id,
    ) -> Result<(Transaction, Option<PolicyAndObject>), Failure> {
        let org = self.ours(&unit)?;
        policies::last_with(unit, org, collection, id).await
    }

    async fn policy_and_objects(
        &self,
        unit: Transaction,
        collection: &str,
    ) -> Result<(Transaction, Option<PolicyAndObjects>), Failure> {
        let org = self.ours(&unit)?;
        policies::last_with_all(unit, org, collection).await
    }

    async fn keep_object(
        &self,
        unit: Transaction,
        collection: &str,
        id: &Id,
        object: &KeptObject,
    ) -> Result<Transaction, Failure> {
        let org = self.ours(&unit)?;
        policies::keep_object(unit, org, collection, id, object).await
    }

    async fn begin_on(
        &self,
        named: &CardNamed,
    ) -> Result<(Transaction, Option<WithLines>), Failure> {
        reads::begin_on(&self.database, named).await
    }

    async fn read_card(&self, card: CardId) -> Result<Option<Read>, Failure> {
        reads::card(&self.database, card).await
    }

    async fn read_numbered(
        &self,
        board: &BoardId,
        number: NonZeroU32,
    ) -> Result<Option<Read>, Failure> {
        reads::numbered(&self.database, board, number).await
    }

    async fn linked(&self, address: &str) -> Result<Vec<CardId>, Failure> {
        links::linked(&self.database, address).await
    }

    async fn listed(
        &self,
        reader: &ListReader,
        filter: &CardFilter,
        after: Option<Seq>,
        limit: NonZeroU16,
    ) -> Result<ListedCards, Failure> {
        reads::listed(&self.database, reader, filter, (after, limit)).await
    }

    async fn asks(
        &self,
        reader: &ListReader,
        card: Option<CardId>,
        after: Option<Seq>,
        limit: NonZeroU16,
    ) -> Result<ListedAsks, Failure> {
        reads::asks(&self.database, reader, card, (after, limit)).await
    }

    async fn follow(&self, after: Option<Seq>, limit: NonZeroU16) -> Result<Followed, Failure> {
        reads::follow(&self.database, after, limit).await
    }

    async fn page(
        &self,
        after: Option<Seq>,
        card: Option<CardId>,
        limit: NonZeroU16,
    ) -> Result<Vec<Paged>, Failure> {
        reads::page(&self.database, after, card, limit).await
    }

    async fn chained(&self, after: Option<Seq>, limit: NonZeroU16) -> Result<Chained, Failure> {
        reads::chained(&self.database, after, limit).await
    }

    async fn replay(&self) -> Result<Replay, Failure> {
        reads::replay(&self.database).await
    }
}
