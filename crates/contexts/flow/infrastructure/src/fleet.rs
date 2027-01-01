// SPDX-License-Identifier: Apache-2.0
//! The fleet's row: the lease, claimed, renewed, given back and fenced under its lock, with how many of its engine's beats failed, one after another, and since when the oldest work of the cell is due, which each renewal writes after it; and read with no lock for the front. It is no organisation's: the engine's place in each organisation's log is a row of that organisation's (`places`).

use flow_domain::{EffectKind, LEASE_SECONDS, Lease, LeaseNumber};
use flow_ports::Failure;
use pg::Transaction;
use wire::Time;

use crate::columns::{lease_column, lease_number, time, written};
use crate::failures::{of, read};
use crate::steps::{FENCED, FLEET};

/// What the front reads of the fleet's row, all of one moment. Each time is in whole seconds since the start of 1970 in UTC, what is finer than a second dropped, by the database's clock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fleet {
    /// When the last lease that an engine claimed runs out, or ran out; none where no engine ever had one.
    pub runs_out: Option<i64>,
    /// How many of the engine's beats failed, one after another, as the last renewal of its lease wrote it, or 0 where it was claimed since.
    pub failed_beats: i64,
    /// Since when the card that has been due longest is due, of every organisation's, as the last renewal found it; none where none was due.
    pub oldest_due_card: Option<i64>,
    /// Since when the effect (an act owed outside) that has been due longest could be tried, of every organisation's, as the last renewal found it; none where none was due.
    pub oldest_due_effect: Option<i64>,
}

/// Claims the lease in a unit of the claim's own, where the last ran out by the unit's time, as the cell's `claim` says, and begins the count of the failed beats at 0. Its number is drawn from the sequence `leases` only where the row is updated, so a claim that gives no lease draws none; a unit that is not kept does not give back the number that it drew.
///
/// # Errors
///
/// [`Failure::Misused`] where the unit's time is before the least that the store keeps, or where the unit took a step before; [`Failure::Corrupt`] where the fleet's row is missing; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn claim(mut unit: Transaction) -> Result<(Transaction, Option<Lease>), Failure> {
    lock(&mut unit, "`claim` came after another step of its unit.").await?;
    let (now, until) = lasts(&mut unit).await?;
    let (from, to) = (written(now)?, written(until)?);
    let claimed = sqlx::query_scalar!(
        "UPDATE fleet SET engine = nextval('leases'), failed_beats = 0,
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

/// Renews the lease numbered `number` in a unit of the renewal's own, where it still stands by the unit's time, as the cell's `renew` says, and keeps `failed_beats` beside its end, by one statement, so that a lease that no longer stands has neither.
///
/// # Errors
///
/// [`Failure::Misused`] where the unit's time is before the least that the store keeps, or where the unit took a step before; [`Failure::Corrupt`] where the fleet's row is missing; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn renew(
    mut unit: Transaction,
    number: LeaseNumber,
    failed_beats: u32,
) -> Result<(Transaction, Option<Time>), Failure> {
    lock(&mut unit, "`renew` came after another step of its unit.").await?;
    let (now, until) = lasts(&mut unit).await?;
    let (from, to) = (written(now)?, written(until)?);
    let Some(engine) = lease_column(number) else {
        return Ok((unit, None));
    };
    let renewed = sqlx::query_scalar!(
        "UPDATE fleet SET failed_beats = $6, until = timestamptz 'epoch' + $4::bigint * interval '1 second' + $5::bigint * interval '1 microsecond'
        WHERE engine = $1 AND until > timestamptz 'epoch' + $2::bigint * interval '1 second' + $3::bigint * interval '1 microsecond'
        RETURNING engine",
        engine,
        from.seconds,
        from.micros,
        to.seconds,
        to.micros,
        i64::from(failed_beats)
    )
    .fetch_optional(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    Ok((unit, renewed.map(|_| until)))
}

/// Keeps beside the lease numbered `number`, where it is the last that a kept unit claimed, since when the oldest work of the cell is due by the unit's time: the least time since when a card is due, and the least time at which an effect's next try could begin, each over every organisation and none where nothing is due. A card is due since its due time. One that waited for a pool that its organisation has now is due since the later of when its offer last found none and when that organisation's first was made, and since its due time where that came sooner: never since the first of the two alone, which would tell its wait for a pool as the engine's being late. The unit is its own and bound to no organisation, so that both reads reach every organisation's rows, to the platform's database role by the row rule's read across organisations. What counts as due is what the engine itself reads as due: a card as `runs::due` reads it, and an effect as `due_effects` does, of the kinds that this program knows.
///
/// It is one statement, which reads before it locks the fleet's row, so that no other engine's claim waits for the reads.
///
/// # Errors
///
/// [`Failure::Misused`] where the unit's time is before the least that the store keeps, or where the unit took a step before; [`Failure::Corrupt`] where the clock reads past what a time holds; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn keep_oldest_due(
    mut unit: Transaction,
    number: LeaseNumber,
) -> Result<Transaction, Failure> {
    unit.take(FLEET, &[])
        .map_err(|_| Failure::Misused("The oldest due came after another step of its unit."))?;
    let at = written(now(&mut unit).await?)?;
    let Some(engine) = lease_column(number) else {
        return Ok(unit);
    };
    let kinds = EffectKind::ALL.map(EffectKind::number);
    sqlx::query!(
        "UPDATE fleet SET
            oldest_due_card = LEAST(
                (
                    SELECT min(due_at) FROM runs
                    WHERE due_at <= timestamptz 'epoch' + $2::bigint * interval '1 second' + $3::bigint * interval '1 microsecond'
                ),
                (
                    SELECT min(GREATEST(runs.no_pool_at, pooled.made_at))
                    FROM runs JOIN pooled ON pooled.org = runs.org
                    WHERE runs.no_pool_at IS NOT NULL
                )
            ),
            oldest_due_effect = (
                SELECT min(GREATEST(due_at, try_ends_at)) FROM effects
                WHERE kind = ANY($4)
                AND GREATEST(due_at, try_ends_at) <= timestamptz 'epoch' + $2::bigint * interval '1 second' + $3::bigint * interval '1 microsecond'
            )
        WHERE engine = $1",
        engine,
        at.seconds,
        at.micros,
        kinds.as_slice()
    )
    .execute(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    Ok(unit)
}

/// Gives back the lease numbered `number` in a unit of the give-back's own, as the cell's `give_back` says: where it is the last claimed and still stands by the unit's time, it runs out at that time, and the row keeps its number.
///
/// # Errors
///
/// [`Failure::Misused`] where the unit's time is before the least that the store keeps, or where the unit took a step before; [`Failure::Corrupt`] where the fleet's row is missing; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn give_back(
    mut unit: Transaction,
    number: LeaseNumber,
) -> Result<Transaction, Failure> {
    lock(
        &mut unit,
        "`give_back` came after another step of its unit.",
    )
    .await?;
    let at = written(now(&mut unit).await?)?;
    let Some(engine) = lease_column(number) else {
        return Ok(unit);
    };
    sqlx::query!(
        "UPDATE fleet SET until = timestamptz 'epoch' + $2::bigint * interval '1 second' + $3::bigint * interval '1 microsecond'
        WHERE engine = $1 AND until > timestamptz 'epoch' + $2::bigint * interval '1 second' + $3::bigint * interval '1 microsecond'",
        engine,
        at.seconds,
        at.micros
    )
    .execute(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    Ok(unit)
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

/// Returns what the front reads of the row, as [`PostgresFleet::read`](crate::PostgresFleet::read) says; where no engine ever had a lease, the row keeps one that ran out before every time. It reads four columns of the row, `until`, `failed_beats`, `oldest_due_card` and `oldest_due_effect`, which are all that the front's database role may read of it, by one statement, so that they are of one moment, and takes no lock.
///
/// # Errors
///
/// [`Failure::Corrupt`] where the fleet's row is missing; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn stands(reading: &mut Transaction) -> Result<Fleet, Failure> {
    sqlx::query_as!(
        Fleet,
        "SELECT CASE WHEN until <> '-infinity' THEN floor(extract(epoch FROM until))::bigint END AS runs_out,
            failed_beats,
            floor(extract(epoch FROM oldest_due_card))::bigint AS oldest_due_card,
            floor(extract(epoch FROM oldest_due_effect))::bigint AS oldest_due_effect
        FROM fleet"
    )
    .fetch_optional(reading.connection())
    .await
    .map_err(|error| of(&error))?
    .ok_or_else(missing)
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
    let now = now(unit).await?;
    Ok((now, now.plus_seconds(LEASE_SECONDS)))
}

/// Returns the unit's time, read after the fleet's lock, or, for the oldest due, before what it reads.
///
/// # Errors
///
/// [`Failure::Corrupt`] where the clock reads past what a time holds; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
async fn now(unit: &mut Transaction) -> Result<Time, Failure> {
    time(unit.time().await.map_err(read)?)
}

/// Says that the fleet's row is missing.
pub(crate) fn missing() -> Failure {
    Failure::Corrupt("The fleet's row is missing.".to_owned())
}
