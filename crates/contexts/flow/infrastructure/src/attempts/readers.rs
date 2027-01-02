// SPDX-License-Identifier: Apache-2.0
//! The readers' side of the store on Postgres: what no line (of the log) says of a card, and the organisation's pause with what it has yet to stop, each read as it stands, with no lock.

use flow_domain::{Pause, PoolHeard, Slots, Unlogged};
use flow_ports::{Failure, Readers};
use pg::Transaction;
use wire::board::{ActorId, CardId};
use wire::flow::Since;

use super::{PostgresAttempts, of_card};
use crate::columns::{pause_line, slots, time};
use crate::failures::of;
use crate::fleet::missing;
use crate::pools::paused;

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
                organisation_flow.paused_line,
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
        let line = row.paused_line.map(pause_line).transpose()?;
        let paused = row.paused.map(time).transpose()?;
        let unlogged = Unlogged {
            kept,
            offered: row.offered.map(time).transpose()?,
            lapsed: row.lapsed.map(time).transpose()?,
            pool,
            paused_since: paused.map(|at| Since { at, line }),
            failing_since: row.failing.map(time).transpose()?,
            leased_until: row.leased.map(time).transpose()?,
        };
        Ok((unit, unlogged))
    }

    async fn standing(
        &self,
        mut unit: Transaction,
    ) -> Result<(Transaction, Option<(Pause, u64)>), Failure> {
        let org = self.ours(&unit)?;
        // One statement, so one snapshot: the pause, and what is kept while it stands.
        let row = sqlx::query!(
            r#"SELECT (extract(epoch FROM paused_since) * 1000000)::bigint AS since,
                paused_by, paused_why, paused_line,
                (SELECT count(*) FROM attempts WHERE org = $1 AND runner IS NOT NULL) AS "stopping!"
            FROM organisation_flow WHERE org = $1"#,
            org
        )
        .fetch_optional(unit.connection())
        .await
        .map_err(|error| of(&error))?;
        // An organisation that never had a pool nor a pause has no row.
        let Some(row) = row else {
            return Ok((unit, None));
        };
        let by = row.paused_by.map(ActorId::from_uuid);
        let pause = paused(row.since, by, row.paused_why, row.paused_line)?;
        // A count is never below 0.
        let stopping = u64::try_from(row.stopping).unwrap_or(0);
        Ok((unit, pause.map(|pause| (pause, stopping))))
    }
}
