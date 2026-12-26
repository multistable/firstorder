// SPDX-License-Identifier: Apache-2.0
//! The read of a run of the organisation's lines for the check of its chain: each row as it is kept, with its digests and its salt.

use std::num::NonZeroU16;

use board_domain::chain::{LineDigest, Salt};
use board_ports::{Chained, Failure, LineAsKept};
use pg::Bound;
use uuid::Uuid;
use wire::board::{ActorId, CardId, PolicyNumber, Seq, Spot};

use crate::failures::{of, read};
use crate::lines::{number, organisation, seq};

/// A row of the log as the check of its chain reads it: its digests in hexadecimal, and its time absent where it is no instant that microseconds count.
struct Row {
    /// Its number in the log.
    seq: i64,
    /// Its card, where it names one.
    card: Option<Uuid>,
    /// Its card's revision after it, where it names a card.
    revision: Option<i64>,
    /// When it was written, in microseconds since the Unix epoch.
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
    /// The digest of the line before it.
    prev: Option<String>,
    /// Its digest.
    digest: String,
    /// Its salt.
    salt: Vec<u8>,
}

/// Returns the lines of the organisation's log after `after`, at most `limit` rows of it, as the port's `chained` says.
///
/// # Errors
///
/// [`Failure::Corrupt`] where a row's number is no line's; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn chained(
    database: &Bound,
    after: Option<Seq>,
    limit: NonZeroU16,
) -> Result<Chained, Failure> {
    let org = database.key().as_str();
    let mut reading = database.begin().await.map_err(read)?;
    // From the log's start every row is read, one whose number is below 1 among them.
    // Microseconds in a `bigint` end in January of the year 294247, and Postgres holds later
    // times: a row that carries one is no line, and does not fail the whole read. The bound
    // stands at that year's start, since Postgres rounds the last of them; no line so late
    // has a digest, so nothing that the check would pass is lost.
    let rows = sqlx::query_as!(
        Row,
        r#"SELECT seq, card, revision,
            CASE WHEN isfinite(at) AND at < timestamptz '294247-01-01 00:00:00+00'
                THEN (extract(epoch FROM at) * 1000000)::bigint END AS at,
            actor, via, kind, v, body, policy, cause,
            encode(prev, 'hex') AS prev, encode(digest, 'hex') AS "digest!", salt
        FROM events WHERE org = $1 AND seq > $2 ORDER BY seq LIMIT $3"#,
        org,
        after.map_or(i64::MIN, i64::from),
        i64::from(limit.get())
    )
    .fetch_all(reading.connection())
    .await
    .map_err(|error| of(&error))?;
    reading.finish().await.map_err(read)?;
    let mut run = Chained {
        organisation: organisation(org)?,
        lines: Vec::with_capacity(rows.len()),
        unreadable: None,
    };
    for row in rows {
        let seq = seq(row.seq)?;
        let Some(line) = kept(seq, row) else {
            run.unreadable = Some(seq);
            break;
        };
        run.lines.push(line);
    }
    Ok(run)
}

/// Reads `row`, numbered `seq`, as a line of the log, whatever its kind; none where a value of it is past the bounds of its type.
fn kept(seq: Seq, row: Row) -> Option<LineAsKept> {
    let spot = match (row.card, row.revision) {
        (None, None) => None,
        (Some(card), Some(revision)) => Some(Spot {
            card: CardId::from_uuid(card),
            revision: number(revision)?,
        }),
        (Some(_), None) | (None, Some(_)) => return None,
    };
    let cause = match row.cause {
        Some(cause) => Some(Seq::new(u64::try_from(cause).ok()?)?),
        None => None,
    };
    let prev = match row.prev {
        Some(prev) => Some(LineDigest::read(&prev)?),
        None => None,
    };
    Some(LineAsKept {
        seq,
        spot,
        at_micros: row.at?,
        actor: ActorId::from_uuid(row.actor),
        via: row.via,
        kind: row.kind,
        v: NonZeroU16::new(u16::try_from(row.v).ok()?)?,
        payload: row.body,
        policy: PolicyNumber::new(number(row.policy)?),
        cause,
        salt: Salt(row.salt.try_into().ok()?),
        prev,
        digest: LineDigest::read(&row.digest)?,
    })
}
