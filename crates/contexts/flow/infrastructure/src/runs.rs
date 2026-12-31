// SPDX-License-Identifier: Apache-2.0
//! The cards' due times, each in its organisation: made due by a time, as the engine follows the organisation's feed or alone, kept as a step decides, with when its offer found no pool where it waits for one, or when a pause kept it back where it waits for a resuming, or, where the step failed, with since when it has, and read by a time; and which organisations hold cards due, read bound to none.

use std::num::NonZeroU16;

use flow_ports::Failure;
use pg::{Bound, Transaction};
use uuid::Uuid;
use wire::Time;
use wire::access::OrganisationId;
use wire::board::{CardId, Seq};

use crate::columns::{Written, organisation, time, written};
use crate::failures::{of, read};
use crate::places::follow_to;
use crate::steps::fenced;

/// Makes each of `cards` of the organisation `org` due at `at`, where it is due at no earlier time, as the port's `make_due` says.
///
/// # Errors
///
/// [`Failure::Misused`] before the fence, or where `at` is before the least time that the store keeps; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn make_due(
    mut unit: Transaction,
    org: &str,
    cards: &[CardId],
    at: Time,
) -> Result<Transaction, Failure> {
    fenced(&unit, "`make_due` came in a unit that was not fenced.")?;
    due_by(&mut unit, org, cards, written(at)?).await?;
    Ok(unit)
}

/// Makes each of `cards` of the organisation `org` due at `at`, as [`make_due`] does, and moves the engine's place in that organisation's log on to `through`, as the port's `mark_due` says.
///
/// # Errors
///
/// [`Failure::Misused`] before the fence, where `through` is not past the place, or where `at` is before the least time that the store keeps; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn mark(
    mut unit: Transaction,
    org: &str,
    cards: &[CardId],
    at: Time,
    through: Seq,
) -> Result<Transaction, Failure> {
    fenced(&unit, "`mark_due` came in a unit that was not fenced.")?;
    let at = written(at)?;
    follow_to(&mut unit, org, through).await?;
    due_by(&mut unit, org, cards, at).await?;
    Ok(unit)
}

/// Makes each of `cards` of the organisation `org` due at `at`, where it is due at no earlier time, in a fenced unit, and leaves since when its step has failed as it was.
///
/// # Errors
///
/// [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
async fn due_by(
    unit: &mut Transaction,
    org: &str,
    cards: &[CardId],
    at: Written,
) -> Result<(), Failure> {
    let ids: Vec<Uuid> = cards.iter().map(|card| card.as_uuid()).collect();
    // A card named twice is inserted once: Postgres refuses an insert that updates one
    // row twice.
    sqlx::query!(
        "INSERT INTO runs (org, card, due_at)
        SELECT $1, card, timestamptz 'epoch' + $3::bigint * interval '1 second' + $4::bigint * interval '1 microsecond'
        FROM (SELECT DISTINCT unnest($2::uuid[]) AS card) AS marked
        ORDER BY card
        ON CONFLICT (org, card) DO UPDATE SET due_at = LEAST(runs.due_at, EXCLUDED.due_at)",
        org,
        &ids,
        at.seconds,
        at.micros
    )
    .execute(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    Ok(())
}

/// Makes each card of the organisation `org` that has an attempt due at `at`, where it is due at no earlier time, as the port's `make_attempted_due` says.
///
/// # Errors
///
/// [`Failure::Misused`] before the fence, or where `at` is before the least time that the store keeps; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn make_attempted_due(
    mut unit: Transaction,
    org: &str,
    at: Time,
) -> Result<Transaction, Failure> {
    fenced(
        &unit,
        "`make_attempted_due` came in a unit that was not fenced.",
    )?;
    let at = written(at)?;
    // A card may have an attempt of each of two turns, and Postgres refuses an insert that
    // updates one row twice.
    sqlx::query!(
        "INSERT INTO runs (org, card, due_at)
        SELECT DISTINCT org, card, timestamptz 'epoch' + $2::bigint * interval '1 second' + $3::bigint * interval '1 microsecond'
        FROM attempts WHERE org = $1
        ORDER BY card
        ON CONFLICT (org, card) DO UPDATE SET due_at = LEAST(runs.due_at, EXCLUDED.due_at)",
        org,
        at.seconds,
        at.micros
    )
    .execute(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    Ok(unit)
}

/// Makes each card of the organisation `org` that a pause kept back due at `at`, where it is due at no earlier time, and waiting for no resuming, as the port's `make_resumed_due` says.
///
/// # Errors
///
/// [`Failure::Misused`] before the fence, or where `at` is before the least time that the store keeps; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn make_resumed_due(
    mut unit: Transaction,
    org: &str,
    at: Time,
) -> Result<Transaction, Failure> {
    fenced(
        &unit,
        "`make_resumed_due` came in a unit that was not fenced.",
    )?;
    let at = written(at)?;
    sqlx::query!(
        "UPDATE runs
        SET due_at = LEAST(due_at, timestamptz 'epoch' + $2::bigint * interval '1 second' + $3::bigint * interval '1 microsecond'),
            held_back_at = NULL
        WHERE org = $1 AND held_back_at IS NOT NULL",
        org,
        at.seconds,
        at.micros
    )
    .execute(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    Ok(unit)
}

/// Returns when `card` of the organisation `org` is next due, as the port's `due_at` says.
///
/// # Errors
///
/// [`Failure::Misused`] before the fence; [`Failure::Corrupt`] where the time kept is past what a time holds; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn due_at(
    mut unit: Transaction,
    org: &str,
    card: CardId,
) -> Result<(Transaction, Option<Time>), Failure> {
    fenced(&unit, "`due_at` came in a unit that was not fenced.")?;
    let due = sqlx::query_scalar!(
        "SELECT (extract(epoch FROM due_at) * 1000000)::bigint FROM runs WHERE org = $1 AND card = $2",
        org,
        card.as_uuid()
    )
    .fetch_optional(unit.connection())
    .await
    .map_err(|error| of(&error))?
    .flatten()
    .map(time)
    .transpose()?;
    Ok((unit, due))
}

/// Returns since when the step of `card` of the organisation `org` has failed, as the port's `failing_since` says.
///
/// # Errors
///
/// [`Failure::Misused`] before the fence; [`Failure::Corrupt`] where the time kept is past what a time holds; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn failing_since(
    mut unit: Transaction,
    org: &str,
    card: CardId,
) -> Result<(Transaction, Option<Time>), Failure> {
    fenced(&unit, "`failing_since` came in a unit that was not fenced.")?;
    let since = sqlx::query_scalar!(
        "SELECT (extract(epoch FROM failing_since) * 1000000)::bigint FROM runs WHERE org = $1 AND card = $2",
        org,
        card.as_uuid()
    )
    .fetch_optional(unit.connection())
    .await
    .map_err(|error| of(&error))?
    .flatten()
    .map(time)
    .transpose()?;
    Ok((unit, since))
}

/// Keeps `since` as when the step of `card` of the organisation `org` began to fail, and `due` as when it is next due, as the port's `keep_failing` says.
///
/// # Errors
///
/// [`Failure::Misused`] before the fence, or where `since` or `due` is before the least time that the store keeps; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn keep_failing(
    mut unit: Transaction,
    org: &str,
    card: CardId,
    since: Time,
    due: Time,
) -> Result<Transaction, Failure> {
    fenced(&unit, "`keep_failing` came in a unit that was not fenced.")?;
    let (since, due) = (written(since)?, written(due)?);
    sqlx::query!(
        "INSERT INTO runs (org, card, due_at, failing_since)
        VALUES ($1, $2,
            timestamptz 'epoch' + $3::bigint * interval '1 second' + $4::bigint * interval '1 microsecond',
            timestamptz 'epoch' + $5::bigint * interval '1 second' + $6::bigint * interval '1 microsecond')
        ON CONFLICT (org, card) DO UPDATE
        SET due_at = EXCLUDED.due_at, failing_since = EXCLUDED.failing_since, no_pool_at = NULL, held_back_at = NULL",
        org,
        card.as_uuid(),
        due.seconds,
        due.micros,
        since.seconds,
        since.micros
    )
    .execute(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    Ok(unit)
}

/// Keeps `due` as when `card` of the organisation `org` is next due, and clears since when it has failed and that it waits for a pool or for a resuming, as the port's `keep_due` says.
///
/// # Errors
///
/// [`Failure::Misused`] before the fence, or where `due` is before the least time that the store keeps; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn keep(
    unit: Transaction,
    org: &str,
    card: CardId,
    due: Option<Time>,
) -> Result<Transaction, Failure> {
    fenced(&unit, "`keep_due` came in a unit that was not fenced.")?;
    keep_stepped(unit, org, card, due, Waits::Nothing).await
}

/// Keeps that the offer of `card` of the organisation `org` found no pool at `at`, and `due` as when the card is next due, and clears since when it has failed, as the port's `await_pool` says.
///
/// # Errors
///
/// [`Failure::Misused`] before the fence, or where `at` or `due` is before the least time that the store keeps; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn await_pool(
    unit: Transaction,
    org: &str,
    card: CardId,
    at: Time,
    due: Option<Time>,
) -> Result<Transaction, Failure> {
    fenced(&unit, "`await_pool` came in a unit that was not fenced.")?;
    keep_stepped(unit, org, card, due, Waits::Pool(at)).await
}

/// Keeps that the pause of the organisation `org` kept back the offer of `card` at `at`, and `due` as when the card is next due, and clears since when it has failed, as the port's `await_resume` says.
///
/// # Errors
///
/// [`Failure::Misused`] before the fence, or where `at` or `due` is before the least time that the store keeps; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn await_resume(
    unit: Transaction,
    org: &str,
    card: CardId,
    at: Time,
    due: Option<Time>,
) -> Result<Transaction, Failure> {
    fenced(&unit, "`await_resume` came in a unit that was not fenced.")?;
    keep_stepped(unit, org, card, due, Waits::Resume(at)).await
}

/// What a card waits for beside its due time once a step of it succeeded, with when its offer was kept back.
#[derive(Clone, Copy)]
enum Waits {
    /// Nothing else.
    Nothing,
    /// A pool of its organisation, which had none at that time.
    Pool(Time),
    /// Its organisation to be resumed, which was paused at that time.
    Resume(Time),
}

/// Keeps, in a fenced unit, what a step that succeeded leaves of `card` of the organisation `org`: `due`, when it is next due, and what else it `waits` for.
///
/// # Errors
///
/// [`Failure::Misused`] where a time of either is before the least that the store keeps; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
async fn keep_stepped(
    mut unit: Transaction,
    org: &str,
    card: CardId,
    due: Option<Time>,
    waits: Waits,
) -> Result<Transaction, Failure> {
    let due = due.map(written).transpose()?;
    let (no_pool, held_back) = match waits {
        Waits::Nothing => (None, None),
        Waits::Pool(at) => (Some(written(at)?), None),
        Waits::Resume(at) => (None, Some(written(at)?)),
    };
    sqlx::query!(
        "INSERT INTO runs (org, card, due_at, no_pool_at, held_back_at)
        VALUES ($1, $2,
            timestamptz 'epoch' + $3::bigint * interval '1 second' + $4::bigint * interval '1 microsecond',
            timestamptz 'epoch' + $5::bigint * interval '1 second' + $6::bigint * interval '1 microsecond',
            timestamptz 'epoch' + $7::bigint * interval '1 second' + $8::bigint * interval '1 microsecond')
        ON CONFLICT (org, card) DO UPDATE
        SET due_at = EXCLUDED.due_at, failing_since = NULL, no_pool_at = EXCLUDED.no_pool_at, held_back_at = EXCLUDED.held_back_at",
        org,
        card.as_uuid(),
        due.map(|due| due.seconds),
        due.map(|due| due.micros),
        no_pool.map(|at| at.seconds),
        no_pool.map(|at| at.micros),
        held_back.map(|at| at.seconds),
        held_back.map(|at| at.micros)
    )
    .execute(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    Ok(unit)
}

/// Returns each organisation that holds a card due by the time of `reading`, or one that waits for a pool where the organisation has one, once, by ascending id, which the cell's `organisations_due` answers beside those that owe an effect: `reading` is bound to no organisation, so that it gives every organisation's due times to the platform's database role, by the row rule's read across organisations, and to the tables' owner, which no row rule binds.
///
/// # Errors
///
/// [`Failure::Misused`] where that time is before the least that the store keeps; [`Failure::Corrupt`] where the clock reads past what a time holds, or a row's organisation is no organisation's id; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn organisations_due(
    reading: &mut Transaction,
) -> Result<Vec<OrganisationId>, Failure> {
    let at = written(time(reading.time().await.map_err(read)?)?)?;
    let orgs = sqlx::query_scalar!(
        "SELECT DISTINCT org FROM runs
        WHERE due_at <= timestamptz 'epoch' + $1::bigint * interval '1 second' + $2::bigint * interval '1 microsecond'
        OR (no_pool_at IS NOT NULL AND org IN (SELECT org FROM pooled))
        ORDER BY org",
        at.seconds,
        at.micros
    )
    .fetch_all(reading.connection())
    .await
    .map_err(|error| of(&error))?;
    orgs.iter().map(|org| organisation(org)).collect()
}

/// Returns the cards of the organisation that `database` is bound to that are due by `at`, or that wait for a pool where it has one, at most `limit` of them, as the port's `due` says, in a transaction of its own, bound to that organisation.
///
/// # Errors
///
/// [`Failure::Misused`] where `at` is before the least time that the store keeps; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn due(
    database: &Bound,
    at: Time,
    limit: NonZeroU16,
) -> Result<Vec<CardId>, Failure> {
    let at = written(at)?;
    let mut reading = database.begin().await.map_err(read)?;
    let ids = sqlx::query_scalar!(
        "SELECT card FROM runs
        WHERE org = $1
        AND (due_at <= timestamptz 'epoch' + $2::bigint * interval '1 second' + $3::bigint * interval '1 microsecond'
            OR (no_pool_at IS NOT NULL AND org IN (SELECT org FROM pooled)))
        ORDER BY due_at, card LIMIT $4",
        database.key().as_str(),
        at.seconds,
        at.micros,
        i64::from(limit.get())
    )
    .fetch_all(reading.connection())
    .await
    .map_err(|error| of(&error))?;
    reading.finish().await.map_err(read)?;
    Ok(ids.into_iter().map(CardId::from_uuid).collect())
}
