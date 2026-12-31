// SPDX-License-Identifier: Apache-2.0
//! The cell's side of the store on Postgres: the port's calls of the cell, each in a transaction of its own, but a renewal, which is two, on a database bound to no organisation; and beside it what the front reads of the fleet's row, which is no call of the port.

use std::collections::BTreeSet;

use flow_domain::{Lease, LeaseNumber};
use flow_ports::{Cell, Failure, Place};
use pg::{Database, Transaction};
use wire::Time;
use wire::access::OrganisationId;

use crate::failures::read;
use crate::fleet::{self, Fleet};
use crate::{effects, places, runs};

/// The cell's side of the flow's store on a Postgres database whose shape [`migrate`](crate::migrate) made: each call a transaction of its own on the database, which is bound to no organisation, and a renewal a second, once the first is kept, which writes since when the oldest work of the cell is due. The program runs it as the platform's database role, whose reads bound to none reach every organisation's places, due times and effects by the row rule's read across organisations; the migrations' database role reaches them as the tables' owner, which no row rule binds. Its claim, its renewal and its give-back reach the fleet's row, which no organisation owns. Its reads are transactions that write nothing.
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
}

/// Begins on `database`, which is bound to no organisation, a transaction that writes nothing.
///
/// # Errors
///
/// [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
async fn reading(database: &Database) -> Result<Transaction, Failure> {
    let mut reading = database.begin().await.map_err(read)?;
    reading.read_only().await.map_err(read)?;
    Ok(reading)
}

impl Cell for PostgresCell {
    async fn claim(&self) -> Result<Option<Lease>, Failure> {
        let (unit, lease) = fleet::claim(self.begin().await?).await?;
        unit.finish().await.map_err(read)?;
        Ok(lease)
    }

    async fn renew(&self, number: LeaseNumber, failed_beats: u32) -> Result<Option<Time>, Failure> {
        let (unit, until) = fleet::renew(self.begin().await?, number, failed_beats).await?;
        unit.finish().await.map_err(read)?;
        if until.is_some() {
            // Only once the renewal is kept: a read that is slow, but no slower than the lease
            // lasts, or that fails, then takes no lease with it.
            let unit = fleet::keep_oldest_due(self.begin().await?, number).await?;
            unit.finish().await.map_err(read)?;
        }
        Ok(until)
    }

    async fn give_back(&self, number: LeaseNumber) -> Result<(), Failure> {
        let unit = fleet::give_back(self.begin().await?, number).await?;
        unit.finish().await.map_err(read)
    }

    async fn places(&self) -> Result<Vec<(OrganisationId, Place)>, Failure> {
        let mut reading = reading(&self.database).await?;
        let every = places::every(&mut reading).await?;
        reading.finish().await.map_err(read)?;
        Ok(every)
    }

    async fn organisations_due(&self, rest: Option<Time>) -> Result<Vec<OrganisationId>, Failure> {
        let mut reading = reading(&self.database).await?;
        let mut due = BTreeSet::from_iter(runs::organisations_due(&mut reading).await?);
        due.extend(effects::organisations_due(&mut reading, rest).await?);
        reading.finish().await.map_err(read)?;
        Ok(due.into_iter().collect())
    }
}

/// The front's read of the fleet's row, on a Postgres database whose shape [`migrate`](crate::migrate) made: when the engine's lease runs out, how many of its beats failed, one after another, and since when the card and the effect that have been due longest are due, and nothing else of it. It is no call of the port [`Cell`], whose every call the engine makes, and it writes nothing. The program runs it as the callers' database role, which the migrations grant the read of those four columns of the row, so that the front can say how the engine stands, which nothing can ask of the engine itself.
pub struct PostgresFleet {
    /// The database, bound to no organisation, as the fleet's row is no organisation's.
    database: Database,
}

impl PostgresFleet {
    /// Returns what reads the fleet's row on `database`, which is bound to no organisation.
    #[must_use]
    pub const fn new(database: Database) -> Self {
        Self { database }
    }

    /// Returns what the front reads of the row, as it stands now. It takes no lock, so it waits for no engine and keeps none waiting.
    ///
    /// # Errors
    ///
    /// [`Failure::Corrupt`] where the fleet's row is missing; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    pub async fn read(&self) -> Result<Fleet, Failure> {
        let mut reading = reading(&self.database).await?;
        let fleet = fleet::stands(&mut reading).await?;
        reading.finish().await.map_err(read)?;
        Ok(fleet)
    }
}
