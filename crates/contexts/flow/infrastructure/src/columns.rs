// SPDX-License-Identifier: Apache-2.0
//! The numbers and the times as Postgres holds them, and as the store reads them back.

use std::num::NonZeroU64;
use std::str::FromStr;

use flow_domain::{LeaseNumber, Queued};
use flow_ports::{Failure, Taken};
use jiff::Timestamp;
use wire::Time;
use wire::access::OrganisationId;
use wire::board::{Priority, Seq};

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

/// Returns what an offer (of an attempt) is ordered by, as its row holds it: its card's priority, `priority`, and when its turn asked, `asked`, in microseconds since the Unix epoch.
///
/// # Errors
///
/// [`Failure::Corrupt`] where `priority` is none, from 0 to 4, or `asked` is past the times that a time holds.
pub(crate) fn queued(priority: i16, asked: i64) -> Result<Queued, Failure> {
    let read = u8::try_from(priority).ok();
    let read = read.and_then(|number| Priority::try_from(number).ok());
    Ok(Queued {
        priority: read.ok_or_else(|| {
            Failure::Corrupt(format!(
                "An offer keeps its card's priority as {priority}, which is no priority."
            ))
        })?,
        asked: time(asked)?,
    })
}

/// Returns the engine's place that an organisation's row of the places holds: none where it is 0.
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

/// Returns the line (of the log) that paused an organisation, whose number the organisation's row holds.
///
/// # Errors
///
/// [`Failure::Corrupt`] where it is no line's number: below 1, or past 2^53 − 1.
pub(crate) fn pause_line(number: i64) -> Result<Seq, Failure> {
    u64::try_from(number)
        .ok()
        .and_then(Seq::new)
        .ok_or_else(|| {
            Failure::Corrupt(format!(
                "The line of the organisation's pause, {number}, is no line's number."
            ))
        })
}

/// Returns the last arrival taken that an organisation's row of the places holds: none where it is 0.
///
/// # Errors
///
/// [`Failure::Corrupt`] where it numbers no arrival: below 0.
pub(crate) fn arrival(taken: i64) -> Result<Option<Taken>, Failure> {
    let number = u64::try_from(taken).map_err(|_| {
        Failure::Corrupt(format!(
            "The last arrival taken, {taken}, is no arrival's number."
        ))
    })?;
    Ok(NonZeroU64::new(number).map(Taken::new))
}

/// Returns the slots of a kind of session that the row of a pool holds as `count`. The pool is not named, since what is read of it is told of a card, or is of a card's offer (of an attempt).
///
/// # Errors
///
/// [`Failure::Corrupt`] where it is no count of slots: below 0, or past what a count holds.
pub(crate) fn slots(count: i32) -> Result<u16, Failure> {
    u16::try_from(count).map_err(|_| {
        Failure::Corrupt(format!(
            "A pool keeps {count} slots of a kind, which is no count of slots."
        ))
    })
}

/// Returns the organisation's id that a row's key holds.
///
/// # Errors
///
/// [`Failure::Corrupt`] where it is no organisation's id.
pub(crate) fn organisation(org: &str) -> Result<OrganisationId, Failure> {
    OrganisationId::from_str(org).map_err(|refusal| Failure::Corrupt(refusal.to_string()))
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
