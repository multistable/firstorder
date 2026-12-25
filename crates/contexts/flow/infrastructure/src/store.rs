// SPDX-License-Identifier: Apache-2.0
//! The store on Postgres: the port's calls, each in a unit of the board's store of its organisation or in a transaction of its own, bound to that organisation.

use std::num::NonZeroU16;

use flow_domain::{Lease, LeaseNumber};
use flow_ports::{Failure, Store};
use pg::{Bound, Transaction};
use wire::Time;
use wire::board::{CardId, Seq};

use crate::{fleet, places, runs};

/// The flow's store on a Postgres database whose shape [`migrate`](crate::migrate) made, of the one organisation that its database is bound to: each unit a transaction of the database that the board's store of that organisation begins and finishes, and each read outside a unit one of its own, bound to it too. Every statement on the engine's place or on a card's due time names the organisation as well, so that a database role that owns the tables, which no row rule binds, still reaches no other's rows. The lease is the fleet's, which no organisation owns, and a unit of the store's organisation claims, renews and is fenced for it.
pub struct PostgresStore {
    /// The database, bound to the store's organisation by its id as its key, whose connections the reads outside a unit take.
    database: Bound,
}

impl PostgresStore {
    /// Returns the store of the organisation that `database` is bound to, by its id as its key, so that each of its reads outside a unit sets that key first. It is built from a bound database alone: one bound to none is refused as it is built.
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

    /// Returns the store's organisation's id, as its key, where `unit` is bound to it.
    ///
    /// # Errors
    ///
    /// [`Failure::Misused`] where `unit` is bound to no organisation, or to another.
    fn ours(&self, unit: &Transaction) -> Result<&str, Failure> {
        if !self.database.binds(unit) {
            return Err(Failure::Misused(
                "A unit came that is not bound to the store's organisation: a unit claims, renews and is fenced for the lease, and keeps and reads the engine's place and the cards' due times, of its own organisation alone.",
            ));
        }
        Ok(self.database.key().as_str())
    }
}

impl Store for PostgresStore {
    type Unit = Transaction;

    async fn claim(&self, unit: Transaction) -> Result<(Transaction, Option<Lease>), Failure> {
        self.ours(&unit)?;
        fleet::claim(unit).await
    }

    async fn renew(
        &self,
        unit: Transaction,
        number: LeaseNumber,
    ) -> Result<(Transaction, Option<Time>), Failure> {
        self.ours(&unit)?;
        fleet::renew(unit, number).await
    }

    async fn fence(&self, unit: Transaction, number: LeaseNumber) -> Result<Transaction, Failure> {
        self.ours(&unit)?;
        fleet::fence(unit, number).await
    }

    async fn place(&self, unit: Transaction) -> Result<(Transaction, Option<Seq>), Failure> {
        let org = self.ours(&unit)?;
        places::followed(unit, org).await
    }

    async fn mark_due(
        &self,
        unit: Transaction,
        cards: &[CardId],
        at: Time,
        through: Seq,
    ) -> Result<Transaction, Failure> {
        let org = self.ours(&unit)?;
        runs::mark(unit, org, cards, at, through).await
    }

    async fn due_at(
        &self,
        unit: Transaction,
        card: CardId,
    ) -> Result<(Transaction, Option<Time>), Failure> {
        let org = self.ours(&unit)?;
        runs::due_at(unit, org, card).await
    }

    async fn keep_due(
        &self,
        unit: Transaction,
        card: CardId,
        due: Option<Time>,
    ) -> Result<Transaction, Failure> {
        let org = self.ours(&unit)?;
        runs::keep(unit, org, card, due).await
    }

    async fn due(&self, at: Time, limit: NonZeroU16) -> Result<Vec<CardId>, Failure> {
        runs::due(&self.database, at, limit).await
    }
}
