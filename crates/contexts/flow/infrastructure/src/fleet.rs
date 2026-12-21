// SPDX-License-Identifier: Apache-2.0
//! The fleet's row: the lease, claimed, renewed and fenced under its lock, and the engine's place in the feed.

use flow_domain::{LEASE_SECONDS, Lease, LeaseNumber};
use flow_ports::Failure;
use pg::Transaction;
use wire::Time;
use wire::board::Seq;

use crate::columns::{lease_column, lease_number, place, seq_column, time, written};
use crate::failures::{of, read};
use crate::steps::{FENCED, FLEET, fenced};

/// Claims the lease where the last ran out by the unit's time, as the port's `claim` says. Its number is drawn from the sequence `leases` only where the row is updated, so a claim that gives no lease draws none; a unit that is not kept does not give back the number that it drew.
///
/// # Errors
///
/// [`Failure::Misused`] after the fence, after the board's time or head, or where the unit's time is before the least that the store keeps; [`Failure::Corrupt`] where the fleet's row is missing; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn claim(mut unit: Transaction) -> Result<(Transaction, Option<Lease>), Failure> {
    lock(
        &mut unit,
        "`claim` came after the fence, after the board's time, or after the board's head.",
    )
    .await?;
    let (now, until) = lasts(&mut unit).await?;
    let (from, to) = (written(now)?, written(until)?);
    let claimed = sqlx::query_scalar!(
        "UPDATE fleet SET engine = nextval('leases'),
            until = timestamptz 'epoch' + $3::bigint * interval '1 second' + $4::bigint * interval '1 microsecond'
        WHERE until <= timestamptz 'epoch' + $1::bigint * interval '1 second' + $2::bigint * interval '1 microsecond'
        RETURNING engine",
        from.seconds,
        from.micros,
        to.seconds,
        to.micros
    )
    .fetch_optional(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    let Some(engine) = claimed else {
        return Ok((unit, None));
    };
    let number = lease_number(engine)?;
    Ok((unit, Some(Lease { number, until })))
}

/// Renews the lease numbered `number` where it still stands by the unit's time, as the port's `renew` says.
///
/// # Errors
///
/// [`Failure::Misused`] after the fence, after the board's time or head, or where the unit's time is before the least that the store keeps; [`Failure::Corrupt`] where the fleet's row is missing; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn renew(
    mut unit: Transaction,
    number: LeaseNumber,
) -> Result<(Transaction, Option<Time>), Failure> {
    lock(
        &mut unit,
        "`renew` came after the fence, after the board's time, or after the board's head.",
    )
    .await?;
    let (now, until) = lasts(&mut unit).await?;
    let (from, to) = (written(now)?, written(until)?);
    let Some(engine) = lease_column(number) else {
        return Ok((unit, None));
    };
    let renewed = sqlx::query_scalar!(
        "UPDATE fleet SET until = timestamptz 'epoch' + $4::bigint * interval '1 second' + $5::bigint * interval '1 microsecond'
        WHERE engine = $1 AND until > timestamptz 'epoch' + $2::bigint * interval '1 second' + $3::bigint * interval '1 microsecond'
        RETURNING engine",
        engine,
        from.seconds,
        from.micros,
        to.seconds,
        to.micros
    )
    .fetch_optional(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    Ok((unit, renewed.map(|_| until)))
}

/// Fences the unit where the lease numbered `number` is the last that a kept unit claimed, as the port's `fence` says: it compares the number with the one that the fleet's row keeps, never with what the sequence last drew, which counts the numbers of claims that were not kept.
///
/// # Errors
///
/// [`Failure::Superseded`] where it is not; [`Failure::Misused`] for a second fence, or after the board's time or head; [`Failure::Corrupt`] where the fleet's row is missing; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn fence(
    mut unit: Transaction,
    number: LeaseNumber,
) -> Result<Transaction, Failure> {
    let last = lock(
        &mut unit,
        "`fence` came twice, after the board's time, or after the board's head.",
    )
    .await?;
    if lease_column(number) != Some(last) {
        return Err(Failure::Superseded);
    }
    unit.take(FENCED, &[])
        .map_err(|_| Failure::Misused("The fence came out of the unit's order."))?;
    Ok(unit)
}

/// Returns the engine's place, as the port's `place` says.
///
/// # Errors
///
/// [`Failure::Misused`] before the fence; [`Failure::Corrupt`] where the place is no line's number, or the fleet's row is missing; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn followed(mut unit: Transaction) -> Result<(Transaction, Option<Seq>), Failure> {
    fenced(&unit, "`place` came in a unit that was not fenced.")?;
    let followed = sqlx::query_scalar!("SELECT followed FROM fleet")
        .fetch_optional(unit.connection())
        .await
        .map_err(|error| of(&error))?
        .ok_or_else(missing)?;
    let place = place(followed)?;
    Ok((unit, place))
}

/// Moves the engine's place on to `through`, in a fenced unit.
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

/// Takes the fleet's step, then locks its row until the unit ends, and returns the number of the last lease that a kept unit claimed, 0 where none was.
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

/// Returns the unit's time, read after the fleet's lock, and the time until which a lease claimed or renewed then lasts.
///
/// # Errors
///
/// [`Failure::Corrupt`] where the clock reads past what a time holds; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
async fn lasts(unit: &mut Transaction) -> Result<(Time, Time), Failure> {
    let now = time(unit.time().await.map_err(|failure| read(&failure))?)?;
    Ok((now, now.plus_seconds(LEASE_SECONDS)))
}

/// Says that the fleet's row is missing.
fn missing() -> Failure {
    Failure::Corrupt("The fleet's row is missing.".to_owned())
}
