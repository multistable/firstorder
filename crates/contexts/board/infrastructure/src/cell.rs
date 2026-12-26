// SPDX-License-Identifier: Apache-2.0
//! The cell's side of the store on Postgres: every organisation's head, read in a transaction of its own on a database bound to no organisation.

use std::str::FromStr;

use board_ports::{Cell, Failure};
use pg::Database;
use wire::access::OrganisationId;
use wire::board::Seq;

use crate::failures::{of, read};
use crate::lines::seq;

/// The cell's side of the board's store on a Postgres database whose shape [`migrate`](crate::migrate) made: its call is a transaction of its own on the database, which is bound to no organisation, and writes nothing. It is designed to run as the platform's database role, whose read of the heads bound to none reaches every organisation's by the row rule's read across organisations; the migrations' role, as which `serve` runs the store of an organisation today, reaches them as the tables' owner, which no row rule binds. No program runs it yet.
pub struct PostgresCell {
    /// The database, bound to no organisation, whose connections its transactions take.
    database: Database,
}

impl PostgresCell {
    /// Returns the cell's side of the store on `database`, which is bound to no organisation. It is built from such a database alone: a bound one is refused as it is built.
    ///
    /// ```compile_fail,E0308
    /// fn built(database: pg::Bound) -> firstorder_board_infrastructure::PostgresCell {
    ///     firstorder_board_infrastructure::PostgresCell::new(database)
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
            .map(|row| Ok((organisation(&row.org)?, head(row.seq)?)))
            .collect()
    }
}

/// Returns the organisation whose id a row's column `org` holds.
///
/// # Errors
///
/// [`Failure::Corrupt`] where it is no organisation's id.
fn organisation(org: &str) -> Result<OrganisationId, Failure> {
    OrganisationId::from_str(org).map_err(|_| {
        Failure::Corrupt(format!(
            "A row's organisation, {org:?}, is no organisation's id."
        ))
    })
}

/// Returns the head that a row's column `seq` holds: none where it is 0, the head of a log that holds no line.
///
/// # Errors
///
/// [`Failure::Corrupt`] where it is neither 0 nor a line's number.
fn head(number: i64) -> Result<Option<Seq>, Failure> {
    match number {
        0 => Ok(None),
        number => seq(number).map(Some),
    }
}
