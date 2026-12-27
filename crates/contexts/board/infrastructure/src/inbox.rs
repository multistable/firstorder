// SPDX-License-Identifier: Apache-2.0
//! The inbox on Postgres: an arrival kept at its organisation's next number, under the lock of the organisation's row of `arrivals`; the next one that no unit has taken; and one marked taken, with its body emptied.

use board_ports::{Arrival, ArrivalKind, ArrivalNumber, Failure, Inbox, KeptArrival, TraceContext};
use pg::Transaction;
use wire::board::GREATEST_EXACT;

use crate::PostgresStore;
use crate::failures::{of, read};
use crate::steps::{self, ARRIVALS, TAKEN, TIME};

impl Inbox for PostgresStore {
    async fn keep_arrivals(
        &self,
        unit: Transaction,
        arrivals: &[Arrival],
    ) -> Result<Transaction, Failure> {
        let org = self.ours(&unit)?;
        keep(unit, org, arrivals).await
    }

    async fn next_arrival(
        &self,
        unit: Transaction,
        past: Option<ArrivalNumber>,
    ) -> Result<(Transaction, Option<KeptArrival>), Failure> {
        let org = self.ours(&unit)?;
        next(unit, org, past).await
    }

    async fn take_arrival(
        &self,
        unit: Transaction,
        number: ArrivalNumber,
    ) -> Result<Transaction, Failure> {
        let org = self.ours(&unit)?;
        take(unit, org, number).await
    }
}

/// Keeps `arrivals` in the inbox of the organisation `org`, as the port's `keep_arrivals` says. The organisation's row of `arrivals` is locked first, and made at 0 where there is none, and moved on once the new arrivals are in: a unit of the organisation that waited for it numbers on from what this one keeps.
async fn keep(
    mut unit: Transaction,
    org: &str,
    arrivals: &[Arrival],
) -> Result<Transaction, Failure> {
    unit.take(ARRIVALS, &[]).map_err(|_| {
        Failure::Misused(
            "`keep_arrivals` came after an arrival was taken, after the head or after the receipt.",
        )
    })?;
    if arrivals.is_empty() {
        return Ok(unit);
    }
    let before = sqlx::query_scalar!(
        "INSERT INTO arrivals AS kept (org, number) VALUES ($1, 0)
        ON CONFLICT (org) DO UPDATE SET number = kept.number
        RETURNING number",
        org
    )
    .fetch_one(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    let mut newest = before;
    for arrival in arrivals {
        let next = newest.saturating_add(1);
        number(next)?;
        let kept = sqlx::query!(
            "INSERT INTO inbox (org, number, kind, key, body, trace) VALUES ($1, $2, $3, $4, $5, $6)
            ON CONFLICT (org, key) DO NOTHING",
            org,
            next,
            arrival.kind().as_str(),
            arrival.key(),
            arrival.body(),
            arrival.trace().map(TraceContext::as_str)
        )
        .execute(unit.connection())
        .await
        .map_err(|error| of(&error))?;
        if kept.rows_affected() > 0 {
            newest = next;
        }
    }
    if newest > before {
        sqlx::query!(
            "UPDATE arrivals SET number = $2 WHERE org = $1",
            org,
            newest
        )
        .execute(unit.connection())
        .await
        .map_err(|error| of(&error))?;
    }
    Ok(unit)
}

/// Returns the first arrival of the organisation `org` past `past` that no unit has taken, as the port's `next_arrival` says.
async fn next(
    mut unit: Transaction,
    org: &str,
    past: Option<ArrivalNumber>,
) -> Result<(Transaction, Option<KeptArrival>), Failure> {
    let row = sqlx::query!(
        r#"SELECT number, kind, body AS "body!", trace
        FROM inbox WHERE org = $1 AND number > $2 AND taken_at IS NULL ORDER BY number LIMIT 1"#,
        org,
        past.map_or(0, i64::from)
    )
    .fetch_optional(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    let Some(row) = row else {
        return Ok((unit, None));
    };
    let trace = row.trace.map(|line| {
        TraceContext::read(&line).ok_or_else(|| {
            Failure::Corrupt(format!(
                "The arrival {} is kept with a trace that is no `traceparent`.",
                row.number
            ))
        })
    });
    let arrival = KeptArrival {
        number: number(row.number)?,
        kind: ArrivalKind::read(&row.kind),
        body: row.body,
        trace: trace.transpose()?,
    };
    Ok((unit, Some(arrival)))
}

/// Marks the arrival numbered `number` of the organisation `org` taken at the unit's time, and empties its body, as the port's `take_arrival` says. A unit that waits for another that is taking the same one finds it taken.
async fn take(
    mut unit: Transaction,
    org: &str,
    number: ArrivalNumber,
) -> Result<Transaction, Failure> {
    if !unit.taken(TIME, &[]) {
        return Err(Failure::Misused(
            "`take_arrival` came before the time was read.",
        ));
    }
    unit.take(TAKEN, &steps::arrival(number)).map_err(|_| {
        Failure::Misused(
            "`take_arrival` came after an arrival of a greater number was taken, after the head or after the receipt.",
        )
    })?;
    let micros = unit.time().await.map_err(read)?;
    let marked = sqlx::query!(
        "UPDATE inbox SET body = NULL, taken_at = timestamptz 'epoch' + $3::bigint * interval '1 microsecond'
        WHERE org = $1 AND number = $2 AND taken_at IS NULL",
        org,
        i64::from(number),
        micros
    )
    .execute(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    if marked.rows_affected() == 0 {
        return Err(Failure::Misused(
            "`take_arrival` came for an arrival that the inbox does not hold, or that a unit has taken.",
        ));
    }
    Ok(unit)
}

/// Reads an arrival's number from its column.
///
/// # Errors
///
/// [`Failure::Corrupt`] where it is none.
pub(crate) fn number(number: i64) -> Result<ArrivalNumber, Failure> {
    u64::try_from(number)
        .ok()
        .and_then(ArrivalNumber::new)
        .ok_or_else(|| {
            Failure::Corrupt(format!(
                "{number} is no arrival's number: a number is from 1 to {GREATEST_EXACT}."
            ))
        })
}
