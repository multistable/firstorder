// SPDX-License-Identifier: Apache-2.0
//! The cell's side of the store on Postgres: the port's calls of the cell, each in a transaction of its own on a database bound to no organisation.

use std::collections::BTreeSet;

use flow_domain::{Lease, LeaseNumber};
use flow_ports::{Cell, Failure, Place};
use pg::{Database, Transaction};
use wire::Time;
use wire::access::OrganisationId;

use crate::failures::read;
use crate::{effects, fleet, places, runs};

/// The cell's side of the flow's store on a Postgres database whose shape [`migrate`](crate::migrate) made: each call a transaction of its own on the database, which is bound to no organisation. The program runs it as the platform's database role, whose reads bound to none reach every organisation's places, due times and effects by the row rule's read across organisations; the migrations' database role reaches them as the tables' owner, which no row rule binds. Its claim, its renewal and its give-back reach the fleet's row, which no organisation owns. Its reads are transactions that write nothing.
pub struct PostgresCell {
    /// The database, bound to no organisation, whose connections and clock its transactions take.
    database: Database,
}

impl PostgresCell {
    /// Returns the cell's side of the store on `database`, which is bound to no organisation. It is built from such a database alone: a bound one is refused as it is built. Of these two, the first compiles, since it gives the database that is bound to none, and the second, which gives the bound one, is refused:
    ///
    /// ```
    /// fn built(bound: pg::Bound, database: pg::Database) -> firstorder_flow_infrastructure::PostgresCell {
    ///     firstorder_flow_infrastructure::PostgresCell::new(database)
    /// }
    /// ```
    ///
    /// ```compile_fail,E0308
    /// fn built(bound: pg::Bound, database: pg::Database) -> firstorder_flow_infrastructure::PostgresCell {
    ///     firstorder_flow_infrastructure::PostgresCell::new(bound)
    /// }
    /// ```
    #[must_use]
    pub const fn new(database: Database) -> Self {
        Self { database }
    }

    /// Begins a transaction of its own, bound to no organisation.
    ///
    /// # Errors
    ///
    /// [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    async fn begin(&self) -> Result<Transaction, Failure> {
        self.database.begin().await.map_err(read)
    }

    /// Begins a transaction of its own, bound to no organisation, that writes nothing.
    ///
    /// # Errors
    ///
    /// [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    async fn reading(&self) -> Result<Transaction, Failure> {
        let mut reading = self.begin().await?;
        reading.read_only().await.map_err(read)?;
        Ok(reading)
    }
}

impl Cell for PostgresCell {
    async fn claim(&self) -> Result<Option<Lease>, Failure> {
        let (unit, lease) = fleet::claim(self.begin().await?).await?;
        unit.finish().await.map_err(read)?;
        Ok(lease)
    }

    async fn renew(&self, number: LeaseNumber) -> Result<Option<Time>, Failure> {
        let (unit, until) = fleet::renew(self.begin().await?, number).await?;
        unit.finish().await.map_err(read)?;
        Ok(until)
    }

    async fn give_back(&self, number: LeaseNumber) -> Result<(), Failure> {
        let unit = fleet::give_back(self.begin().await?, number).await?;
        unit.finish().await.map_err(read)
    }

    async fn places(&self) -> Result<Vec<(OrganisationId, Place)>, Failure> {
        let mut reading = self.reading().await?;
        let every = places::every(&mut reading).await?;
        reading.finish().await.map_err(read)?;
        Ok(every)
    }

    async fn organisations_due(&self, rest: Option<Time>) -> Result<Vec<OrganisationId>, Failure> {
        let mut reading = self.reading().await?;
        let mut due = BTreeSet::from_iter(runs::organisations_due(&mut reading).await?);
        due.extend(effects::organisations_due(&mut reading, rest).await?);
        reading.finish().await.map_err(read)?;
        Ok(due.into_iter().collect())
    }
}
