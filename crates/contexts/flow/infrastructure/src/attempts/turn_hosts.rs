// SPDX-License-Identifier: Apache-2.0
//! The turn hosts' side of the store on Postgres: one attempt's row, shared, and the work order that it holds.

use flow_domain::KeptAttempt;
use flow_ports::{Failure, TurnHosts};
use pg::Transaction;
use wire::flow::{AttemptRef, HandedOrder};

use super::{PostgresAttempts, Row, as_kept};
use crate::failures::of;
use crate::steps::ATTEMPTS;

impl TurnHosts for PostgresAttempts {
    type Unit = Transaction;

    async fn share_attempt(
        &self,
        mut unit: Transaction,
        attempt: AttemptRef,
    ) -> Result<(Transaction, Option<KeptAttempt>), Failure> {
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
                (extract(epoch FROM stopped_at) * 1000000)::bigint AS stopped
            FROM attempts WHERE org = $1 AND card = $2 AND turn = $3 AND attempt = $4 FOR SHARE"#,
            org,
            attempt.card.as_uuid(),
            i64::from(attempt.turn.get().get()),
            i64::from(attempt.attempt.get().get())
        )
        .fetch_optional(unit.connection())
        .await
        .map_err(|error| of(&error))?;
        let says = row.map(|row| Row {
            claimed: row.claimed,
            lapsed: row.lapsed,
            heard: row.heard,
            stopped: row.stopped,
        });
        let kept = says.map(|row| as_kept(attempt, row)).transpose()?;
        Ok((unit, kept))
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
