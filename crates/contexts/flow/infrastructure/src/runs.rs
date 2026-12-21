// SPDX-License-Identifier: Apache-2.0
//! The cards' due times: made due as the engine follows the feed, kept as a step decides, and read by a time.

use std::num::NonZeroU16;

use flow_ports::Failure;
use pg::{Database, Transaction};
use uuid::Uuid;
use wire::Time;
use wire::board::{CardId, Seq};

use crate::columns::{card_id, time, uuid, written};
use crate::failures::{of, read};
use crate::fleet::follow_to;
use crate::steps::fenced;

/// Makes each of `cards` due at `at`, where it is due at no earlier time, and moves the engine's place on to `through`, as the port's `mark_due` says.
///
/// # Errors
///
/// [`Failure::Misused`] before the fence, where `through` is not past the place, or where `at` is before the least time that the store keeps; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn mark(
    mut unit: Transaction,
    cards: &[CardId],
    at: Time,
    through: Seq,
) -> Result<Transaction, Failure> {
    fenced(&unit, "`mark_due` came in a unit that was not fenced.")?;
    let ids = cards
        .iter()
        .map(|card| uuid(*card))
        .collect::<Result<Vec<Uuid>, Failure>>()?;
    let at = written(at)?;
    follow_to(&mut unit, through).await?;
    // A card named twice is inserted once: Postgres refuses an insert that updates one
    // row twice.
    sqlx::query!(
        "INSERT INTO runs (card, due_at)
        SELECT card, timestamptz 'epoch' + $2::bigint * interval '1 second' + $3::bigint * interval '1 microsecond'
        FROM (SELECT DISTINCT unnest($1::uuid[]) AS card) AS marked
        ORDER BY card
        ON CONFLICT (card) DO UPDATE SET due_at = LEAST(runs.due_at, EXCLUDED.due_at)",
        &ids,
        at.seconds,
        at.micros
    )
    .execute(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    Ok(unit)
}

/// Returns when `card` is next due, as the port's `due_at` says.
///
/// # Errors
///
/// [`Failure::Misused`] before the fence; [`Failure::Corrupt`] where the time kept is past what a time holds; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn due_at(
    mut unit: Transaction,
    card: CardId,
) -> Result<(Transaction, Option<Time>), Failure> {
    fenced(&unit, "`due_at` came in a unit that was not fenced.")?;
    let due = sqlx::query_scalar!(
        "SELECT (extract(epoch FROM due_at) * 1000000)::bigint FROM runs WHERE card = $1",
        uuid(card)?
    )
    .fetch_optional(unit.connection())
    .await
    .map_err(|error| of(&error))?
    .flatten()
    .map(time)
    .transpose()?;
    Ok((unit, due))
}

/// Keeps `due` as when `card` is next due, as the port's `keep_due` says.
///
/// # Errors
///
/// [`Failure::Misused`] before the fence, or where `due` is before the least time that the store keeps; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn keep(
    mut unit: Transaction,
    card: CardId,
    due: Option<Time>,
) -> Result<Transaction, Failure> {
    fenced(&unit, "`keep_due` came in a unit that was not fenced.")?;
    let due = due.map(written).transpose()?;
    sqlx::query!(
        "INSERT INTO runs (card, due_at)
        VALUES ($1, timestamptz 'epoch' + $2::bigint * interval '1 second' + $3::bigint * interval '1 microsecond')
        ON CONFLICT (card) DO UPDATE SET due_at = EXCLUDED.due_at",
        uuid(card)?,
        due.map(|due| due.seconds),
        due.map(|due| due.micros)
    )
    .execute(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    Ok(unit)
}

/// Returns the cards due by `at`, at most `limit` of them, as the port's `due` says, on a connection of its own.
///
/// # Errors
///
/// [`Failure::Misused`] where `at` is before the least time that the store keeps; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn due(
    database: &Database,
    at: Time,
    limit: NonZeroU16,
) -> Result<Vec<CardId>, Failure> {
    let at = written(at)?;
    let mut reading = database.begin().await.map_err(|failure| read(&failure))?;
    let ids = sqlx::query_scalar!(
        "SELECT card FROM runs
        WHERE due_at <= timestamptz 'epoch' + $1::bigint * interval '1 second' + $2::bigint * interval '1 microsecond'
        ORDER BY due_at, card LIMIT $3",
        at.seconds,
        at.micros,
        i64::from(limit.get())
    )
    .fetch_all(reading.connection())
    .await
    .map_err(|error| of(&error))?;
    reading.finish().await.map_err(|failure| read(&failure))?;
    ids.into_iter().map(card_id).collect()
}
