// SPDX-License-Identifier: Apache-2.0
//! The turn hosts' side of the store on Postgres: one attempt's row, shared, or locked alone with what a report keeps on it, and the work order that it holds.

use flow_ports::{Failure, ReportedAttempt, TurnHosts};
use pg::Transaction;
use wire::Time;
use wire::flow::{AttemptRef, Doing, HandedOrder, ReportCall, Spend, UsdMicros};

use super::{PostgresAttempts, Row, as_kept, found};
use crate::columns::written;
use crate::failures::of;
use crate::steps::ATTEMPTS;

impl TurnHosts for PostgresAttempts {
    type Unit = Transaction;

    async fn share_attempt(
        &self,
        mut unit: Transaction,
        attempt: AttemptRef,
    ) -> Result<(Transaction, Option<ReportedAttempt>), Failure> {
        let org = self.ours(&unit)?;
        unit.take(ATTEMPTS, &key(attempt)).map_err(|_| {
            Failure::Misused(
                "The shared lock of an attempt came after a lock or a time that comes after it.",
            )
        })?;
        // One statement locks the row and reads it: where it waited for another unit, Postgres
        // reads the row again as that unit left it, and no row where that unit removed it.
        let row = sqlx::query!(
            r#"SELECT runner IS NOT NULL AS "claimed!", lapsed_at IS NOT NULL AS "lapsed!",
                (extract(epoch FROM heard_at) * 1000000)::bigint AS heard,
                (extract(epoch FROM stopped_at) * 1000000)::bigint AS stopped,
                spend
            FROM attempts WHERE org = $1 AND card = $2 AND turn = $3 AND attempt = $4 FOR SHARE"#,
            org,
            attempt.card.as_uuid(),
            i64::from(attempt.turn.get().get()),
            i64::from(attempt.attempt.get().get())
        )
        .fetch_optional(unit.connection())
        .await
        .map_err(|error| of(&error))?;
        let Some(row) = row else {
            return Ok((unit, None));
        };
        let says = Row {
            claimed: row.claimed,
            lapsed: row.lapsed,
            heard: row.heard,
            stopped: row.stopped,
        };
        Ok((unit, Some(reported(attempt, says, row.spend)?)))
    }

    async fn lock_attempt(
        &self,
        mut unit: Transaction,
        attempt: AttemptRef,
    ) -> Result<(Transaction, Option<ReportedAttempt>), Failure> {
        let org = self.ours(&unit)?;
        if unit.taken(ATTEMPTS, &key(attempt)) {
            return Err(Failure::Misused(
                "`lock_attempt` came in a unit that has shared the attempt.",
            ));
        }
        unit.take(ATTEMPTS, &alone(attempt)).map_err(|_| {
            Failure::Misused(
                "The lock of an attempt alone came after a lock or a time that comes after it.",
            )
        })?;
        // One statement locks the row and reads it, as that of the shared lock does.
        let row = sqlx::query!(
            r#"SELECT runner IS NOT NULL AS "claimed!", lapsed_at IS NOT NULL AS "lapsed!",
                (extract(epoch FROM heard_at) * 1000000)::bigint AS heard,
                (extract(epoch FROM stopped_at) * 1000000)::bigint AS stopped,
                spend
            FROM attempts WHERE org = $1 AND card = $2 AND turn = $3 AND attempt = $4 FOR UPDATE"#,
            org,
            attempt.card.as_uuid(),
            i64::from(attempt.turn.get().get()),
            i64::from(attempt.attempt.get().get())
        )
        .fetch_optional(unit.connection())
        .await
        .map_err(|error| of(&error))?;
        let Some(row) = row else {
            return Ok((unit, None));
        };
        let says = Row {
            claimed: row.claimed,
            lapsed: row.lapsed,
            heard: row.heard,
            stopped: row.stopped,
        };
        Ok((unit, Some(reported(attempt, says, row.spend)?)))
    }

    async fn keep_report(
        &self,
        mut unit: Transaction,
        attempt: AttemptRef,
        report: &ReportCall,
        at: Time,
    ) -> Result<Transaction, Failure> {
        let org = self.ours(&unit)?;
        if !unit.taken(ATTEMPTS, &alone(attempt)) {
            return Err(Failure::Misused(
                "`keep_report` came in a unit that has not locked the attempt alone.",
            ));
        }
        let at = written(at)?;
        let kept = sqlx::query!(
            "UPDATE attempts
            SET doing = coalesce($5, doing),
                doing_at = CASE WHEN $5::text IS NULL THEN doing_at ELSE reported.at END,
                spend = $6,
                started_at = coalesce(started_at, reported.at),
                heard_at = reported.at
            FROM (
                SELECT timestamptz 'epoch' + $7::bigint * interval '1 second' + $8::bigint * interval '1 microsecond' AS at
            ) AS reported
            WHERE org = $1 AND card = $2 AND turn = $3 AND attempt = $4 AND runner IS NOT NULL",
            org,
            attempt.card.as_uuid(),
            i64::from(attempt.turn.get().get()),
            i64::from(attempt.attempt.get().get()),
            report.doing.as_ref().map(Doing::as_str),
            i64::from(report.spend.usd_micros),
            at.seconds,
            at.micros
        )
        .execute(unit.connection())
        .await
        .map_err(|error| of(&error))?;
        found(
            kept.rows_affected(),
            "`keep_report` came for an attempt that the store does not keep as one that a pool claimed.",
        )?;
        Ok(unit)
    }

    async fn work_order(
        &self,
        mut unit: Transaction,
        attempt: AttemptRef,
    ) -> Result<(Transaction, HandedOrder), Failure> {
        let org = self.ours(&unit)?;
        if !unit.taken(ATTEMPTS, &key(attempt)) {
            return Err(Failure::Misused(
                "`work_order` came in a unit that has not shared the attempt.",
            ));
        }
        let order = sqlx::query_scalar!(
            r#"SELECT work_order::text AS "work_order!"
            FROM attempts WHERE org = $1 AND card = $2 AND turn = $3 AND attempt = $4"#,
            org,
            attempt.card.as_uuid(),
            i64::from(attempt.turn.get().get()),
            i64::from(attempt.attempt.get().get())
        )
        .fetch_optional(unit.connection())
        .await
        .map_err(|error| of(&error))?;
        let order = order.ok_or(Failure::Misused(
            "`work_order` came for an attempt that the store does not keep.",
        ))?;
        let order = serde_json::from_str(&order).map_err(|_| {
            Failure::Corrupt(format!(
                "An attempt of the card `{}` keeps a work order that is no object.",
                attempt.card
            ))
        })?;
        Ok((unit, order))
    }
}

/// Returns the key of the step that shares `attempt`: its card's id, then its turn and its number, so that it comes after the lock of all the card's attempts, whose key is the card's id alone, and is never taken for it.
fn key(attempt: AttemptRef) -> Vec<u8> {
    let AttemptRef {
        card,
        turn,
        attempt,
    } = attempt;
    [
        card.as_uuid().as_bytes().as_slice(),
        &turn.get().get().to_be_bytes(),
        &attempt.get().get().to_be_bytes(),
    ]
    .concat()
}

/// Returns the key of the step that locks `attempt` alone: that of its share, and one byte more, so that an attempt that was locked alone is not taken for one that is shared, and is shared no more.
fn alone(attempt: AttemptRef) -> Vec<u8> {
    let mut key = key(attempt);
    key.push(1);
    key
}

/// Returns `attempt` where `row`, its own, says that it is, with what it had spent at its last report, which the row holds as `spend`.
///
/// # Errors
///
/// [`Failure::Corrupt`] where one of the row's times does not read, or the spend is no amount: below 0, or past what an amount holds.
fn reported(attempt: AttemptRef, row: Row, spend: Option<i64>) -> Result<ReportedAttempt, Failure> {
    let amount = |spend: i64| {
        let amount = u64::try_from(spend).ok().and_then(UsdMicros::new);
        let usd_micros = amount.ok_or_else(|| {
            Failure::Corrupt(format!(
                "An attempt of the card `{}` keeps a spend of {spend}, which is no amount.",
                attempt.card
            ))
        })?;
        Ok(Spend { usd_micros })
    };
    Ok(ReportedAttempt {
        kept: as_kept(attempt, row)?,
        spent: spend.map(amount).transpose()?,
    })
}
