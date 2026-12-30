// SPDX-License-Identifier: Apache-2.0
//! The read of a page of the log, or of one card's lines, each line with its board.

use std::num::NonZeroU16;
use std::str::FromStr as _;

use board_ports::{Failure, Paged};
use pg::Bound;
use uuid::Uuid;
use wire::board::{BoardId, CardId, Seq};

use super::fed;
use crate::failures::{of, read};
use crate::lines;

/// A row of the log as a page reads it: a line's row, as [`lines::Row`] holds it, and its board.
struct Row {
    /// The board of the card that it is about, where it names one.
    board: Option<String>,
    /// Its number in the whole log.
    seq: i64,
    /// Its card, where it names one.
    card: Option<Uuid>,
    /// Its card's revision after it, where it names a card.
    revision: Option<i64>,
    /// When it was written, in microseconds since the Unix epoch. Absent where they count no such instant.
    at: Option<i64>,
    /// Who did what it says.
    actor: Uuid,
    /// The door that the act came through.
    via: String,
    /// Its event's kind.
    kind: String,
    /// The shape of its kind that it was written in.
    v: i32,
    /// The text of its payload's JSON.
    body: String,
    /// The number of the policy that judged it.
    policy: i64,
    /// The `seq` of the line that led to it.
    cause: Option<i64>,
}

/// Returns the lines after `after`, of the whole log or of `card` alone, at most `limit` of them, as the port's `page` says. A card's lines are in the order of their numbers in the log, and never of their revisions, one of which may be spoilt: a page that ended at a line of a wrong revision would have its reader go on past lines that they were not given. The card's own rows are taken first, by its id, and then ordered, so that no other card's row is read; each page of a card reads all of them.
///
/// # Errors
///
/// [`Failure::Corrupt`] where a line's number is no line's, or its board no board's id; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn page(
    database: &Bound,
    after: Option<Seq>,
    card: Option<CardId>,
    limit: NonZeroU16,
) -> Result<Vec<Paged>, Failure> {
    let (org, limit) = (database.key().as_str(), i64::from(limit.get()));
    let after = after.map_or(0, i64::from);
    let mut reading = database.begin().await.map_err(read)?;
    let rows = match card {
        None => {
            sqlx::query_as!(
                Row,
                "SELECT board, seq, card, revision,
                    CASE WHEN isfinite(at) AND at < timestamptz '294247-01-01 00:00:00+00'
                        THEN (extract(epoch FROM at) * 1000000)::bigint END AS at,
                    actor, via, kind, v, body, policy, cause
                FROM events WHERE org = $1 AND seq > $2 ORDER BY seq LIMIT $3",
                org,
                after,
                limit
            )
            .fetch_all(reading.connection())
            .await
        }
        Some(card) => {
            sqlx::query_as!(
                Row,
                "WITH own AS MATERIALIZED (
                    SELECT board, seq, card, revision,
                        CASE WHEN isfinite(at) AND at < timestamptz '294247-01-01 00:00:00+00'
                            THEN (extract(epoch FROM at) * 1000000)::bigint END AS at,
                        actor, via, kind, v, body, policy, cause
                    FROM events WHERE org = $1 AND card = $2
                )
                SELECT board, seq, card, revision, at, actor, via, kind, v, body, policy, cause
                FROM own WHERE seq > $3 ORDER BY seq LIMIT $4",
                org,
                card.as_uuid(),
                after,
                limit
            )
            .fetch_all(reading.connection())
            .await
        }
    }
    .map_err(|error| of(&error))?;
    reading.finish().await.map_err(read)?;
    rows.into_iter().map(paged).collect()
}

/// Returns `row` as the feed passes it, with its board.
///
/// # Errors
///
/// [`Failure::Corrupt`] where its board is no board's id, since nobody could then say who reads the line, or where its number is no line's.
fn paged(row: Row) -> Result<Paged, Failure> {
    let board = match row.board {
        Some(board) => Some(BoardId::from_str(&board).map_err(|_| {
            Failure::Corrupt(format!(
                "The line {} of the log names the board `{board}`, which is no board's id.",
                row.seq
            ))
        })?),
        None => None,
    };
    let line = fed(lines::Row {
        seq: row.seq,
        card: row.card,
        revision: row.revision,
        at: row.at,
        actor: row.actor,
        via: row.via,
        kind: row.kind,
        v: row.v,
        body: row.body,
        policy: row.policy,
        cause: row.cause,
    })?;
    Ok(Paged { board, line })
}
