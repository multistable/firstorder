// SPDX-License-Identifier: Apache-2.0
//! The numbers, the ids and the times as Postgres holds them, and as the store reads them back.

use std::num::NonZeroU64;
use std::str::FromStr;

use flow_domain::LeaseNumber;
use flow_ports::Failure;
use jiff::Timestamp;
use uuid::Uuid;
use wire::Time;
use wire::board::{CardId, Seq};

/// The least time that the store keeps, 24 November 4714 BC, 00:00:00 UTC, Postgres's least, in microseconds since the Unix epoch. The greatest that it keeps is past every time that a time holds.
const LEAST: i64 = -210_866_803_200_000_000;

/// What a caller is told of a time before [`LEAST`].
const BEFORE_THE_LEAST: &str =
    "A time before 24 November 4714 BC, 00:00:00 UTC, which the store cannot keep.";

/// A time as the store writes it, to the microsecond: the whole seconds since the Unix epoch, and the microseconds past them. The database multiplies an interval by a float, and each of the two numbers, and each product, is exact there, so that every time that the store keeps is kept exactly, which one number of microseconds past 2^53 would not be.
#[derive(Clone, Copy)]
pub(crate) struct Written {
    /// The whole seconds since the Unix epoch.
    pub(crate) seconds: i64,
    /// The microseconds past them, from 0 to 999 999.
    pub(crate) micros: i64,
}

/// Returns `at` as the store writes it, what is finer than a microsecond dropped.
///
/// # Errors
///
/// [`Failure::Misused`] where `at` is before the least time that the store keeps.
pub(crate) fn written(at: Time) -> Result<Written, Failure> {
    let micros = i64::try_from(Timestamp::from(at).as_nanosecond().div_euclid(1_000))
        .map_err(|_| Failure::Misused(BEFORE_THE_LEAST))?;
    if micros < LEAST {
        return Err(Failure::Misused(BEFORE_THE_LEAST));
    }
    Ok(Written {
        seconds: micros.div_euclid(1_000_000),
        micros: micros.rem_euclid(1_000_000),
    })
}

/// Returns the time that a column holds, read in microseconds since the Unix epoch.
///
/// # Errors
///
/// [`Failure::Corrupt`] where it is past the times that a time holds.
pub(crate) fn time(micros: i64) -> Result<Time, Failure> {
    Timestamp::from_microsecond(micros)
        .map(Time::from)
        .map_err(|_| {
            Failure::Corrupt(format!(
                "A time that the store keeps, {micros} µs since 1970, is past what a time holds."
            ))
        })
}

/// Returns the engine's place that the fleet's row holds: none where it is 0.
///
/// # Errors
///
/// [`Failure::Corrupt`] where it is no line's number: below 0, or past 2^53 − 1.
pub(crate) fn place(followed: i64) -> Result<Option<Seq>, Failure> {
    if followed == 0 {
        return Ok(None);
    }
    u64::try_from(followed)
        .ok()
        .and_then(Seq::new)
        .map(Some)
        .ok_or_else(|| {
            Failure::Corrupt(format!(
                "The engine's place, {followed}, is no line's number."
            ))
        })
}

/// Returns `seq` as a column holds it. A `seq` is at most 2^53 − 1, so every one fits.
pub(crate) fn seq_column(seq: Seq) -> i64 {
    i64::try_from(seq.get().get()).unwrap_or(i64::MAX)
}

/// Returns the number of the lease that a claim drew, as the fleet's row keeps it.
///
/// # Errors
///
/// [`Failure::Corrupt`] where it is no lease's number: below 1.
pub(crate) fn lease_number(engine: i64) -> Result<LeaseNumber, Failure> {
    u64::try_from(engine)
        .ok()
        .and_then(NonZeroU64::new)
        .map(LeaseNumber::new)
        .ok_or_else(|| {
            Failure::Corrupt(format!(
                "The lease claimed was numbered {engine}, which numbers no lease."
            ))
        })
}

/// Returns `number` as the fleet's row keeps it: none where it is past what the column holds, which the sequence never draws.
pub(crate) fn lease_column(number: LeaseNumber) -> Option<i64> {
    i64::try_from(number.get().get()).ok()
}

/// Returns the UUID that `card`'s id is written as.
///
/// # Errors
///
/// [`Failure::Corrupt`] where it is written as none.
pub(crate) fn uuid(card: CardId) -> Result<Uuid, Failure> {
    let written = card.to_string();
    Uuid::from_str(&written)
        .map_err(|_| Failure::Corrupt(format!("The card's id `{written}` is no UUID.")))
}

/// Returns the id of the card that a column holds as `id`.
///
/// # Errors
///
/// [`Failure::Corrupt`] where it reads as no card's id.
pub(crate) fn card_id(id: Uuid) -> Result<CardId, Failure> {
    CardId::from_str(&id.to_string())
        .map_err(|_| Failure::Corrupt(format!("The id `{id}` is no card's id.")))
}
