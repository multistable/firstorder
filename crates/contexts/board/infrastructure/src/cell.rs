// SPDX-License-Identifier: Apache-2.0
//! The cell's side of the store on Postgres: every organisation's head, and the newest number of its inbox, each read in a transaction of its own on a database bound to no organisation.

use std::str::FromStr;

use board_ports::{ArrivalNumber, Cell, Failure};
use pg::Database;
use wire::access::OrganisationId;
use wire::board::Seq;

use crate::failures::{of, read};
use crate::inbox;
use crate::lines::head;

/// The cell's side of the board's store on a Postgres database whose shape [`migrate`](crate::migrate) made: each call is a transaction of its own on the database, which is bound to no organisation, and writes nothing. It is designed to run as the platform's database role, whose reads bound to none reach every organisation's by the row rule's read across organisations; the migrations' database role reaches them as the tables' owner, which no row rule binds.
pub struct PostgresCell {
    /// The database, bound to no organisation, whose connections its transactions take.
    database: Database,
}

impl PostgresCell {
    /// Returns the cell's side of the store on `database`, which is bound to no organisation. It is built from such a database alone: a bound one is refused as it is built. Of these two, the first compiles, since it gives the database that is bound to none, and the second, which gives the bound one, is refused:
    ///
    /// ```
    /// fn built(bound: pg::Bound, database: pg::Database) -> firstorder_board_infrastructure::PostgresCell {
    ///     firstorder_board_infrastructure::PostgresCell::new(database)
    /// }
    /// ```
    ///
    /// ```compile_fail,E0308
    /// fn built(bound: pg::Bound, database: pg::Database) -> firstorder_board_infrastructure::PostgresCell {
    ///     firstorder_board_infrastructure::PostgresCell::new(bound)
    /// }
    /// ```
    #[must_use]
    pub const fn new(database: Database) -> Self {
        Self { database }
    }
}

impl Cell for PostgresCell {
    async fn heads(&self) -> Result<Vec<(OrganisationId, Option<Seq>)>, Failure> {
        let mut reading = self.database.begin().await.map_err(read)?;
        reading.read_only().await.map_err(read)?;
        let rows = sqlx::query!("SELECT org, seq FROM head ORDER BY org")
            .fetch_all(reading.connection())
            .await
            .map_err(|error| of(&error))?;
        reading.finish().await.map_err(read)?;
        rows.into_iter()
            .map(|row| {
                let id = id(&row.org)?;
                Ok((id, head(row.seq)?))
            })
            .collect()
    }

    async fn newest_arrivals(&self) -> Result<Vec<(OrganisationId, ArrivalNumber)>, Failure> {
        let mut reading = self.database.begin().await.map_err(read)?;
        reading.read_only().await.map_err(read)?;
        let rows = sqlx::query!("SELECT org, number FROM arrivals ORDER BY org")
            .fetch_all(reading.connection())
            .await
            .map_err(|error| of(&error))?;
        reading.finish().await.map_err(read)?;
        rows.into_iter()
            .map(|row| Ok((id(&row.org)?, inbox::number(row.number)?)))
            .collect()
    }
}

/// Reads an organisation's id from its column.
fn id(org: &str) -> Result<OrganisationId, Failure> {
    OrganisationId::from_str(org).map_err(|refusal| Failure::Corrupt(refusal.to_string()))
}
