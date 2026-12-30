// SPDX-License-Identifier: Apache-2.0
//! The engine's place in an organisation: how far it followed the log, read under its row's lock, and moved on, or made, by one statement; how far it took the arrivals, moved on by another, and how often it failed to take the next, counted by a third; and every organisation's place, read bound to none.

use std::num::NonZeroU64;

use flow_ports::{Failure, Place, Taken};
use pg::Transaction;
use wire::access::OrganisationId;
use wire::board::Seq;

use crate::columns::{arrival, organisation, place};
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

/// Returns the engine's place in each organisation where it has followed a line or taken an arrival, by ascending id, as the cell's `places` says, in `reading`, which is bound to no organisation, so that it gives every organisation's row to the platform's database role, by the row rule's read across organisations, and to the tables' owner, which no row rule binds. A row at 0 in both, which is no place, is left out.
///
/// # Errors
///
/// [`Failure::Corrupt`] where a place is no line's number or no arrival's, or a row's organisation is no organisation's id; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn every(
    reading: &mut Transaction,
) -> Result<Vec<(OrganisationId, Place)>, Failure> {
    let rows = sqlx::query!("SELECT org, followed, taken FROM places ORDER BY org")
        .fetch_all(reading.connection())
        .await
        .map_err(|error| of(&error))?;
    let mut every = Vec::new();
    for row in rows {
        let stands = Place {
            followed: place(row.followed)?,
            taken: arrival(row.taken)?,
        };
        if stands != Place::default() {
            every.push((organisation(&row.org)?, stands));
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

/// Returns the last arrival that the engine took, or set aside, in the organisation `org`, as the port's `taken` says, and locks nothing. An organisation that has no row has taken none.
///
/// # Errors
///
/// [`Failure::Corrupt`] where it is no arrival's number; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn taken(
    mut unit: Transaction,
    org: &str,
) -> Result<(Transaction, Option<Taken>), Failure> {
    let taken = sqlx::query_scalar!("SELECT taken FROM places WHERE org = $1", org)
        .fetch_optional(unit.connection())
        .await
        .map_err(|error| of(&error))?
        .unwrap_or(0);
    let taken = arrival(taken)?;
    Ok((unit, taken))
}

/// Keeps `last` as the last arrival that the engine took, or set aside, in the organisation `org`, as the port's `take_to` says, and makes the row where there is none, at no line followed.
///
/// # Errors
///
/// [`Failure::Misused`] before the fence, or where `last` is not past the last taken; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn take_to(
    mut unit: Transaction,
    org: &str,
    last: Taken,
) -> Result<Transaction, Failure> {
    fenced(&unit, "`take_to` came in a unit that was not fenced.")?;
    let last = column(
        last.get(),
        "`take_to` came with a number past those that the store keeps.",
    )?;
    let moved = sqlx::query_scalar!(
        "INSERT INTO places AS kept (org, followed, taken) VALUES ($1, 0, $2)
        ON CONFLICT (org) DO UPDATE SET taken = EXCLUDED.taken
        WHERE kept.taken < EXCLUDED.taken
        RETURNING taken",
        org,
        last
    )
    .fetch_optional(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    moved.map(|_| unit).ok_or(Failure::Misused(
        "`take_to` would leave the last arrival taken where it is, or move it back.",
    ))
}

/// Counts one more failure of the taking of the arrival numbered `arrival` in the organisation `org`, as the port's `count_failure` says, and makes the row where there is none, at no line followed; returns the count.
///
/// # Errors
///
/// [`Failure::Misused`] before the fence; [`Failure::Corrupt`] where the count is below 0; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn count_failure(
    mut unit: Transaction,
    org: &str,
    arrival: NonZeroU64,
) -> Result<(Transaction, u32), Failure> {
    fenced(&unit, "`count_failure` came in a unit that was not fenced.")?;
    let arrival = column(
        arrival,
        "`count_failure` came with a number past those that the store keeps.",
    )?;
    let failures = sqlx::query_scalar!(
        "INSERT INTO places AS kept (org, followed, failing, failures) VALUES ($1, 0, $2, 1)
        ON CONFLICT (org) DO UPDATE SET failing = EXCLUDED.failing,
            failures = CASE WHEN kept.failing = EXCLUDED.failing THEN kept.failures + 1 ELSE 1 END
        RETURNING failures",
        org,
        arrival
    )
    .fetch_one(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    let failures = u32::try_from(failures).map_err(|_| {
        Failure::Corrupt(format!(
            "An arrival's failures are counted as {failures}, which counts none."
        ))
    })?;
    Ok((unit, failures))
}

/// Returns `number`, an arrival's, as a column keeps it, and [`Failure::Misused`] with `misused` where it is past what one keeps.
fn column(number: NonZeroU64, misused: &'static str) -> Result<i64, Failure> {
    i64::try_from(number.get()).map_err(|_| Failure::Misused(misused))
}
