// SPDX-License-Identifier: Apache-2.0
//! The fleet's row: the lease, taken, renewed and held under its lock, and the engine's place in the feed.

use flow_domain::{LEASE_SECONDS, Lease, LeaseNumber};
use flow_ports::Failure;
use pg::Transaction;
use wire::Time;
use wire::board::Seq;

use crate::columns::{lease_column, lease_number, micros, place, seq_column, time};
use crate::failures::{of, read};
use crate::steps::{FLEET, HELD, held};

/// Takes the lease where the last ran out by the unit's time, as the port's `take` says.
///
/// # Errors
///
/// [`Failure::Misused`] after the lease's hold or the time; [`Failure::Corrupt`] where the fleet's row is missing; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn take(mut unit: Transaction) -> Result<(Transaction, Option<Lease>), Failure> {
    lock(
        &mut unit,
        "`take` came after the lease's hold, after the time, or after the board's head.",
    )
    .await?;
    let (now, until) = lasts(&mut unit).await?;
    let taken = sqlx::query_scalar!(
        "UPDATE fleet SET engine = engine + 1,
            until = timestamptz 'epoch' + $2::bigint * interval '1 microsecond'
        WHERE until <= timestamptz 'epoch' + $1::bigint * interval '1 microsecond'
        RETURNING engine",
        now,
        micros(until)
    )
    .fetch_optional(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    let Some(engine) = taken else {
        return Ok((unit, None));
    };
    let number = lease_number(engine)?;
    Ok((unit, Some(Lease { number, until })))
}

/// Renews the lease numbered `number` where it still holds by the unit's time, as the port's `renew` says.
///
/// # Errors
///
/// [`Failure::Misused`] after the lease's hold or the time; [`Failure::Corrupt`] where the fleet's row is missing; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn renew(
    mut unit: Transaction,
    number: LeaseNumber,
) -> Result<(Transaction, Option<Time>), Failure> {
    lock(
        &mut unit,
        "`renew` came after the lease's hold, after the time, or after the board's head.",
    )
    .await?;
    let (now, until) = lasts(&mut unit).await?;
    let Some(engine) = lease_column(number) else {
        return Ok((unit, None));
    };
    let renewed = sqlx::query_scalar!(
        "UPDATE fleet SET until = timestamptz 'epoch' + $3::bigint * interval '1 microsecond'
        WHERE engine = $1 AND until > timestamptz 'epoch' + $2::bigint * interval '1 microsecond'
        RETURNING engine",
        engine,
        now,
        micros(until)
    )
    .fetch_optional(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    Ok((unit, renewed.map(|_| until)))
}

/// Locks the fleet's row where the lease numbered `number` is the last taken, as the port's `hold` says.
///
/// # Errors
///
/// [`Failure::Superseded`] where it is not; [`Failure::Misused`] for a second hold, after the time or after the board's head; [`Failure::Corrupt`] where the fleet's row is missing; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn hold(
    mut unit: Transaction,
    number: LeaseNumber,
) -> Result<Transaction, Failure> {
    let last = lock(
        &mut unit,
        "`hold` came twice, after the time, or after the board's head.",
    )
    .await?;
    if lease_column(number) != Some(last) {
        return Err(Failure::Superseded);
    }
    unit.take(HELD, &[])
        .map_err(|_| Failure::Misused("The lease's check came out of the unit's order."))?;
    Ok(unit)
}

/// Returns the engine's place, as the port's `place` says.
///
/// # Errors
///
/// [`Failure::Misused`] before the lease's hold; [`Failure::Corrupt`] where the place is no line's number, or the fleet's row is missing; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn followed(mut unit: Transaction) -> Result<(Transaction, Option<Seq>), Failure> {
    held(&unit, "`place` came in a unit that did not hold the lease.")?;
    let followed = sqlx::query_scalar!("SELECT followed FROM fleet")
        .fetch_optional(unit.connection())
        .await
        .map_err(|error| of(&error))?
        .ok_or_else(missing)?;
    let place = place(followed)?;
    Ok((unit, place))
}

/// Moves the engine's place on to `through`, in a unit that holds the lease.
///
/// # Errors
///
/// [`Failure::Misused`] where `through` is not past the place; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn follow_to(unit: &mut Transaction, through: Seq) -> Result<(), Failure> {
    let moved = sqlx::query_scalar!(
        "UPDATE fleet SET followed = $1 WHERE followed < $1 RETURNING followed",
        seq_column(through)
    )
    .fetch_optional(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    moved.map(|_| ()).ok_or(Failure::Misused(
        "`mark_due` would leave the engine's place where it is, or move it back.",
    ))
}

/// Takes the fleet's step, then locks its row until the unit ends, and returns the last lease's number, 0 where none was taken.
///
/// # Errors
///
/// [`Failure::Misused`] with `misused` where the step comes out of the unit's order; [`Failure::Corrupt`] where the row is missing; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
async fn lock(unit: &mut Transaction, misused: &'static str) -> Result<i64, Failure> {
    unit.take(FLEET, &[])
        .map_err(|_| Failure::Misused(misused))?;
    sqlx::query_scalar!("SELECT engine FROM fleet FOR UPDATE")
        .fetch_optional(unit.connection())
        .await
        .map_err(|error| of(&error))?
        .ok_or_else(missing)
}

/// Returns the unit's time, read after the fleet's lock, in microseconds since the Unix epoch, and the time until which a lease taken or renewed then holds.
///
/// # Errors
///
/// [`Failure::Corrupt`] where the clock reads past what a time holds; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
async fn lasts(unit: &mut Transaction) -> Result<(i64, Time), Failure> {
    let now = unit.time().await.map_err(|failure| read(&failure))?;
    Ok((now, time(now)?.plus_seconds(LEASE_SECONDS)))
}

/// Says that the fleet's row is missing.
fn missing() -> Failure {
    Failure::Corrupt("The fleet's row is missing.".to_owned())
}
