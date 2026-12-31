// SPDX-License-Identifier: Apache-2.0
//! The readers' side of the store on Postgres: what no line (of the log) says of a card, read as it stands, with no lock.

use flow_domain::{PoolHeard, Slots, Unlogged};
use flow_ports::{Failure, Readers};
use pg::Transaction;
use wire::board::CardId;

use super::{PostgresAttempts, of_card};
use crate::columns::time;
use crate::failures::of;
use crate::fleet::missing;

impl Readers for PostgresAttempts {
    type Unit = Transaction;

    async fn unlogged(
        &self,
        mut unit: Transaction,
        card: CardId,
    ) -> Result<(Transaction, Unlogged), Failure> {
        let org = self.ours(&unit)?;
        let kept = of_card(&mut unit, org, card).await?;
        // A kind that a pool's row does not name has no slot.
        let row = sqlx::query!(
            r#"SELECT (extract(epoch FROM last.offered_at) * 1000000)::bigint AS offered,
                (extract(epoch FROM last.lapsed_at) * 1000000)::bigint AS lapsed,
                pool.slots IS NOT NULL AS "has_pool!",
                coalesce((pool.slots ->> 'build')::int, 0) AS "build!",
                coalesce((pool.slots ->> 'investigate')::int, 0) AS "investigate!",
                (extract(epoch FROM runners.heard_at) * 1000000)::bigint AS heard,
                (extract(epoch FROM organisation_flow.paused_since) * 1000000)::bigint AS paused,
                (extract(epoch FROM runs.failing_since) * 1000000)::bigint AS failing,
                CASE WHEN fleet.until <> '-infinity'
                    THEN (extract(epoch FROM fleet.until) * 1000000)::bigint END AS leased
            FROM fleet
            LEFT JOIN LATERAL (
                SELECT pool, offered_at, lapsed_at FROM attempts
                WHERE org = $1 AND card = $2 ORDER BY turn DESC LIMIT 1
            ) AS last ON true
            LEFT JOIN LATERAL (
                SELECT id, slots, active FROM pools
                WHERE org = $1 AND id = coalesce(last.pool, id) ORDER BY made LIMIT 1
            ) AS pool ON true
            LEFT JOIN runners
                ON runners.org = $1 AND runners.pool = pool.id AND runners.runner = pool.active
            LEFT JOIN organisation_flow ON organisation_flow.org = $1
            LEFT JOIN runs ON runs.org = $1 AND runs.card = $2"#,
            org,
            card.as_uuid()
        )
        .fetch_optional(unit.connection())
        .await
        .map_err(|error| of(&error))?
        .ok_or_else(missing)?;
        let pool = if row.has_pool {
            Some(PoolHeard {
                slots: Slots {
                    build: slots(row.build)?,
                    investigate: slots(row.investigate)?,
                },
                heard: row.heard.map(time).transpose()?,
            })
        } else {
            None
        };
        let unlogged = Unlogged {
            kept,
            offered: row.offered.map(time).transpose()?,
            lapsed: row.lapsed.map(time).transpose()?,
            pool,
            paused_since: row.paused.map(time).transpose()?,
            failing_since: row.failing.map(time).transpose()?,
            leased_until: row.leased.map(time).transpose()?,
        };
        Ok((unit, unlogged))
    }
}

/// Returns the slots of a kind of session that the row of a pool holds as `count`. The pool is not named, since what is read here is told of a card.
///
/// # Errors
///
/// [`Failure::Corrupt`] where it is no count of slots: below 0, or past what a count holds.
fn slots(count: i32) -> Result<u16, Failure> {
    u16::try_from(count).map_err(|_| {
        Failure::Corrupt(format!(
            "A pool keeps {count} slots of a kind, which is no count of slots."
        ))
    })
}
