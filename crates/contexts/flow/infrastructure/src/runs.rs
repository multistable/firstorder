// SPDX-License-Identifier: Apache-2.0
//! The cards' due times, each in its organisation: made due by a time, as the engine follows the organisation's feed or alone, kept as a step decides, or, where the step failed, with since when it has, and read by a time; and which organisations hold cards due, read bound to none.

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
        ON CONFLICT (org, card) DO UPDATE SET due_at = EXCLUDED.due_at, failing_since = EXCLUDED.failing_since",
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

/// Keeps `due` as when `card` of the organisation `org` is next due, and clears since when it has failed, as the port's `keep_due` says.
///
/// # Errors
///
/// [`Failure::Misused`] before the fence, or where `due` is before the least time that the store keeps; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn keep(
    mut unit: Transaction,
    org: &str,
    card: CardId,
    due: Option<Time>,
) -> Result<Transaction, Failure> {
    fenced(&unit, "`keep_due` came in a unit that was not fenced.")?;
    let due = due.map(written).transpose()?;
    sqlx::query!(
        "INSERT INTO runs (org, card, due_at)
        VALUES ($1, $2, timestamptz 'epoch' + $3::bigint * interval '1 second' + $4::bigint * interval '1 microsecond')
        ON CONFLICT (org, card) DO UPDATE SET due_at = EXCLUDED.due_at, failing_since = NULL",
        org,
        card.as_uuid(),
        due.map(|due| due.seconds),
        due.map(|due| due.micros)
    )
    .execute(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    Ok(unit)
}

/// Returns each organisation that holds a card due by the time of `reading`, once, by ascending id, which the cell's `organisations_due` answers beside those that owe an effect: `reading` is bound to no organisation, so that it gives every organisation's due times to the platform's database role, by the row rule's read across organisations, and to the tables' owner, which no row rule binds.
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
        ORDER BY org",
        at.seconds,
        at.micros
    )
    .fetch_all(reading.connection())
    .await
    .map_err(|error| of(&error))?;
    orgs.iter().map(|org| organisation(org)).collect()
}

/// Returns the cards of the organisation that `database` is bound to that are due by `at`, at most `limit` of them, as the port's `due` says, in a transaction of its own, bound to that organisation.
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
        AND due_at <= timestamptz 'epoch' + $2::bigint * interval '1 second' + $3::bigint * interval '1 microsecond'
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
