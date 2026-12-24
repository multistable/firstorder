// SPDX-License-Identifier: Apache-2.0
//! The store on Postgres: the port's calls, each in a unit of the board's store or on a connection of its own.

use std::num::NonZeroU16;

use flow_domain::{Lease, LeaseNumber};
use flow_ports::{Failure, Store};
use pg::{Bound, Transaction};
use wire::Time;
use wire::board::{CardId, Seq};

use crate::{fleet, runs};

/// The flow's store on a Postgres database whose shape [`migrate`](crate::migrate) made, each unit a transaction of the database that the board's store begins and finishes.
pub struct PostgresStore {
    /// The database, bound to one key, whose connections the reads outside a unit take.
    database: Bound,
}

impl PostgresStore {
    /// Returns the store on `database`, bound to one key, so that each of its reads outside a unit sets that key first. It is built from a bound database alone: one bound to none is refused as it is built.
    ///
    /// ```compile_fail,E0308
    /// fn built(database: pg::Database) -> firstorder_flow_infrastructure::PostgresStore {
    ///     firstorder_flow_infrastructure::PostgresStore::new(database)
    /// }
    /// ```
    #[must_use]
    pub const fn new(database: Bound) -> Self {
        Self { database }
    }
}

impl Store for PostgresStore {
    type Unit = Transaction;

    async fn claim(&self, unit: Transaction) -> Result<(Transaction, Option<Lease>), Failure> {
        fleet::claim(unit).await
    }

    async fn renew(
        &self,
        unit: Transaction,
        number: LeaseNumber,
    ) -> Result<(Transaction, Option<Time>), Failure> {
        fleet::renew(unit, number).await
    }

    async fn fence(&self, unit: Transaction, number: LeaseNumber) -> Result<Transaction, Failure> {
        fleet::fence(unit, number).await
    }

    async fn place(&self, unit: Transaction) -> Result<(Transaction, Option<Seq>), Failure> {
        fleet::followed(unit).await
    }

    async fn mark_due(
        &self,
        unit: Transaction,
        cards: &[CardId],
        at: Time,
        through: Seq,
    ) -> Result<Transaction, Failure> {
        runs::mark(unit, cards, at, through).await
    }

    async fn due_at(
        &self,
        unit: Transaction,
        card: CardId,
    ) -> Result<(Transaction, Option<Time>), Failure> {
        runs::due_at(unit, card).await
    }

    async fn keep_due(
        &self,
        unit: Transaction,
        card: CardId,
        due: Option<Time>,
    ) -> Result<Transaction, Failure> {
        runs::keep(unit, card, due).await
    }

    async fn due(&self, at: Time, limit: NonZeroU16) -> Result<Vec<CardId>, Failure> {
        runs::due(&self.database, at, limit).await
    }
}
