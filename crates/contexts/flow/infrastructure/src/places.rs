// SPDX-License-Identifier: Apache-2.0
//! The engine's place in an organisation's log: read under its row's lock, and moved on, or made, by one statement; and every organisation's, read bound to none.

use flow_ports::Failure;
use pg::Transaction;
use wire::access::OrganisationId;
use wire::board::Seq;

use crate::columns::{organisation, place};
use crate::failures::of;
use crate::steps::fenced;

/// Makes the row of the engine's place in the log of the organisation `org` at 0, which is no place, as the port's `make_place` says; a row that is there already is left as it is.
///
/// # Errors
///
/// [`Failure::Busy`], [`Failure::Lost`] or [`Failure::Corrupt`] as anywhere.
pub(crate) async fn make(mut unit: Transaction, org: &str) -> Result<Transaction, Failure> {
    sqlx::query!(
        "INSERT INTO places (org, followed) VALUES ($1, 0) ON CONFLICT (org) DO NOTHING",
        org
    )
    .execute(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    Ok(unit)
}

/// Returns the engine's place in the log of the organisation `org`, as the port's `place` says, and locks its row until the unit ends. An organisation that has no row stands at 0, which is no place, and has no row to lock: the statement that moves its place makes the row, as [`follow_to`] says.
///
/// # Errors
///
/// [`Failure::Misused`] before the fence; [`Failure::Corrupt`] where the place is no line's number; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn followed(
    mut unit: Transaction,
    org: &str,
) -> Result<(Transaction, Option<Seq>), Failure> {
    fenced(&unit, "`place` came in a unit that was not fenced.")?;
    let followed =
        sqlx::query_scalar!("SELECT followed FROM places WHERE org = $1 FOR UPDATE", org)
            .fetch_optional(unit.connection())
            .await
            .map_err(|error| of(&error))?
            .unwrap_or(0);
    let place = place(followed)?;
    Ok((unit, place))
}

/// Returns the engine's place in each organisation's log where it has followed a line there, by ascending id, as the cell's `places` says, in `reading`, which is bound to no organisation, so that it gives every organisation's row to the platform's database role, by the row rule's read across organisations, and to the tables' owner, which no row rule binds. A row at 0, which is no place, is left out.
///
/// # Errors
///
/// [`Failure::Corrupt`] where a place is no line's number, or a row's organisation is no organisation's id; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn every(
    reading: &mut Transaction,
) -> Result<Vec<(OrganisationId, Seq)>, Failure> {
    let rows = sqlx::query!("SELECT org, followed FROM places ORDER BY org")
        .fetch_all(reading.connection())
        .await
        .map_err(|error| of(&error))?;
    let mut every = Vec::new();
    for row in rows {
        if let Some(followed) = place(row.followed)? {
            every.push((organisation(&row.org)?, followed));
        }
    }
    Ok(every)
}

/// Moves the engine's place in the log of the organisation `org` on to `through`, in a fenced unit. An organisation that has no row stands at 0, and the statement that moves its place makes its row, under the row's lock, as it moves one that is there; of two units that make one organisation's row at once, the second waits for the first and then moves the row that the first kept.
///
/// # Errors
///
/// [`Failure::Misused`] where `through` is not past the place; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn follow_to(
    unit: &mut Transaction,
    org: &str,
    through: Seq,
) -> Result<(), Failure> {
    let moved = sqlx::query_scalar!(
        "INSERT INTO places AS kept (org, followed) VALUES ($1, $2)
        ON CONFLICT (org) DO UPDATE SET followed = EXCLUDED.followed
        WHERE kept.followed < EXCLUDED.followed
        RETURNING followed",
        org,
        i64::from(through)
    )
    .fetch_optional(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    moved.map(|_| ()).ok_or(Failure::Misused(
        "`mark_due` would leave the engine's place where it is, or move it back.",
    ))
}
