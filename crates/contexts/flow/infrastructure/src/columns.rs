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

/// Returns `at` in microseconds since the Unix epoch, as a column of the store is written from it.
pub(crate) fn micros(at: Time) -> i64 {
    Timestamp::from(at).as_microsecond()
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

/// Returns the lease's number that the fleet's row holds as the last taken.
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
                "The fleet's row holds {engine} as the last lease's number, which numbers no lease."
            ))
        })
}

/// Returns `number` as the fleet's row holds it: none where it is past what the column holds, which no lease taken reaches.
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
