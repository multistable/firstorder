// SPDX-License-Identifier: Apache-2.0
//! How a unit writes its lines: under its organisation's head, each with the organisation's next `seq`, its card's next revision where it names one, the unit's time, a salt of its own, the digest of the line before it and its own digest, and with each card's row, what a list tells of the card and which of its asks wait among it, each board's next number and each card's links moved on, all in the unit's organisation.

mod salts;

use std::collections::BTreeMap;
use std::num::NonZeroU32;

use board_domain::chain::{KeptLine, LineDigest, digest};
use board_ports::{Failure, Line};
use pg::Transaction;
use uuid::Uuid;
use wire::board::{BoardId, CardId, GREATEST_EXACT, Seq, Spot};
use wire::log::Entry;

use crate::failures::{CARD_ID, of, raced_on, read};
use crate::lines::{
    Folded, Row, body, creation, folded, number, of_cards, organisation, parsed, read_digest, time,
    via,
};
use crate::links;
use crate::reads::Columns;
use crate::steps::{self, BOARD, CARD, HEAD, TIME};

pub(crate) use salts::Salts;

/// Writes `lines`, in their order, in the log of the organisation `org`, as the port's `append` says, each with a salt that `salts` gives, and returns them as the log holds them.
///
/// # Errors
///
/// [`Failure::Misused`] before the time was read, for a line on a card that the unit did not name by its lock, for a card created without its board's lock, for a line other than a card's creation on a card that the store does not hold, for a card's creation or a change of its links that names no card, or for a line that has no canonical text; [`Failure::Raced`] where another unit kept a card of the same id first; [`Failure::Corrupt`] for a number past its bound, where the log lacks the line that its head says is its last, or where the system gives no random bytes; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn append(
    mut unit: Transaction,
    org: &str,
    salts: &Salts,
    lines: &[Line],
) -> Result<(Transaction, Vec<Entry>), Failure> {
    named(&unit, lines)?;
    unit.take(HEAD, &[])
        .map_err(|_| Failure::Misused("The head was locked out of order."))?;
    let micros = unit.time().await.map_err(read)?;
    let at = time(micros)?;
    let organisation = organisation(org)?;
    let (first, mut prev) = head(&mut unit, org, lines.len()).await?;
    let mut revisions: BTreeMap<CardId, NonZeroU32> = BTreeMap::new();
    let mut created: BTreeMap<BoardId, u32> = BTreeMap::new();
    let mut entries = Vec::with_capacity(lines.len());
    for (line, seq) in lines.iter().zip(first..) {
        let spot = if let Some(card) = line.card {
            let revision = if let Some(made) = creation(&line.event) {
                keep_card(&mut unit, org, card, &made.board, made.number).await?;
                let count = created.entry(made.board.clone()).or_default();
                *count = count.saturating_add(1);
                NonZeroU32::MIN
            } else {
                let last = revisions.get(&card).copied();
                next_revision(&mut unit, org, card, last).await?
            };
            revisions.insert(card, revision);
            Some(Spot { card, revision })
        } else {
            None
        };
        let seq = Seq::new(seq.unsigned_abs()).ok_or_else(|| past_seq(seq))?;
        let kept = KeptLine {
            organisation: &organisation,
            seq,
            spot,
            at_micros: micros,
            actor: line.actor,
            via: &via(line.via)?,
            kind: line.event.kind(),
            v: line.event.v(),
            payload: &body(&line.event)?,
            policy: line.policy,
            cause: line.cause,
            salt: salts.next()?,
        };
        prev = Some(write(&mut unit, &kept, prev.as_ref()).await?);
        links::keep(&mut unit, org, line).await?;
        entries.push(Entry {
            seq,
            spot,
            at,
            actor: line.actor,
            via: line.via.into(),
            event: line.event.clone(),
            policy: line.policy,
            cause: line.cause,
        });
    }
    for (card, revision) in &revisions {
        sqlx::query!(
            "UPDATE cards SET revision = $3 WHERE org = $1 AND id = $2",
            org,
            card.as_uuid(),
            i64::from(revision.get())
        )
        .execute(unit.connection())
        .await
        .map_err(|error| of(&error))?;
    }
    let touched: Vec<Uuid> = revisions.into_keys().map(CardId::as_uuid).collect();
    list(&mut unit, org, &touched).await?;
    for (board, count) in created {
        move_number(&mut unit, org, &board, count).await?;
    }
    Ok((unit, entries))
}

/// Refuses `lines` where the unit has not read its time, has not named one of their cards by its lock, or creates a card without its board's lock, or where a line that creates a card, or changes a card's links, names no card.
fn named(unit: &Transaction, lines: &[Line]) -> Result<(), Failure> {
    if !unit.taken(TIME, &[]) {
        return Err(Failure::Misused("`append` came before the time was read."));
    }
    for line in lines {
        let Some(card) = line.card else {
            if creation(&line.event).is_some() || links::changes(&line.event) {
                return Err(Failure::Misused(
                    "`append` created a card, or changed a card's links, by a line that names no card.",
                ));
            }
            continue;
        };
        if !unit.taken(CARD, &steps::card(card)) {
            return Err(Failure::Misused(
                "`append` wrote a line on a card that the unit did not name by `lock`.",
            ));
        }
        if let Some(card) = creation(&line.event)
            && !unit.taken(BOARD, steps::board(&card.board))
        {
            return Err(Failure::Misused(
                "`append` created a card without its board's lock.",
            ));
        }
    }
    Ok(())
}

/// Moves the head of the organisation `org` on by `count` lines, and returns the `seq` of the first of them and the digest of the line before it, none where it is the organisation's first. An organisation that has no row of the head stands at 0, and the statement that moves its head makes its row, under the row's lock, as it moves one that is there. The row stays locked until the unit ends, so that no other unit of the organisation numbers a line meanwhile, and a unit of another organisation waits for its own row alone; of two units that make an organisation's row at once, the second waits for the first and then moves the row that the first kept. A `seq` past its bound is refused as its line is numbered.
///
/// The digest is read in a statement after the one that locks the row, so that a unit that waited for the lock reads the line that the unit before it kept.
pub(crate) async fn head(
    unit: &mut Transaction,
    org: &str,
    count: usize,
) -> Result<(i64, Option<LineDigest>), Failure> {
    let count = i64::try_from(count).unwrap_or(i64::MAX);
    let last = sqlx::query_scalar!(
        "INSERT INTO head AS kept (org, seq) VALUES ($1, $2)
        ON CONFLICT (org) DO UPDATE SET seq = kept.seq + EXCLUDED.seq
        RETURNING seq",
        org,
        count
    )
    .fetch_one(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    let before = last.saturating_sub(count);
    let first = before.saturating_add(1);
    if before == 0 {
        return Ok((first, None));
    }
    let digest = sqlx::query_scalar!(
        r#"SELECT encode(digest, 'hex') AS "digest!" FROM events WHERE org = $1 AND seq = $2"#,
        org,
        before
    )
    .fetch_optional(unit.connection())
    .await
    .map_err(|error| of(&error))?
    .ok_or_else(|| {
        Failure::Corrupt(format!(
            "The log's head says that its last line is {before}, and the log holds no such line, so none can be kept after it."
        ))
    })?;
    Ok((first, Some(read_digest(&digest)?)))
}

/// Says that a line's `seq` would pass its bound.
fn past_seq(seq: i64) -> Failure {
    Failure::Corrupt(format!(
        "A line's `seq` would be {seq}, past {GREATEST_EXACT}, the greatest that a line's number holds."
    ))
}

/// Keeps the row of `card`, created on `board` with `number`, at its first revision, in the organisation `org`.
async fn keep_card(
    unit: &mut Transaction,
    org: &str,
    card: CardId,
    board: &BoardId,
    number: NonZeroU32,
) -> Result<(), Failure> {
    sqlx::query!(
        "INSERT INTO cards (org, id, board, number, revision) VALUES ($1, $2, $3, $4, 1)",
        org,
        card.as_uuid(),
        board.as_str(),
        i64::from(number.get())
    )
    .execute(unit.connection())
    .await
    .map(|_| ())
    .map_err(|error| raced_on(pg::Failure::of(&error), Some(CARD_ID)))
}

/// Returns the revision of `card` after its next line: one past `last`, its revision after the unit's last line on it, or else past the revision that its row in the organisation `org` keeps.
async fn next_revision(
    unit: &mut Transaction,
    org: &str,
    card: CardId,
    last: Option<NonZeroU32>,
) -> Result<NonZeroU32, Failure> {
    let last = match last {
        Some(last) => i64::from(last.get()),
        None => sqlx::query_scalar!(
            "SELECT revision FROM cards WHERE org = $1 AND id = $2",
            org,
            card.as_uuid()
        )
        .fetch_optional(unit.connection())
        .await
        .map_err(|error| of(&error))?
        .ok_or(Failure::Misused(
            "`append` wrote a line other than its creation on a card that the store does not hold.",
        ))?,
    };
    last.checked_add(1).and_then(number).ok_or_else(|| {
        Failure::Corrupt(format!(
            "The card `{card}`'s revision would pass {}.",
            u32::MAX
        ))
    })
}

/// Writes the row of `line` in its organisation's log, after the line whose digest is `prev`, and returns its digest, which its row keeps beside `prev` and its salt. What its digest covers is what is written: each column but the board, which its card's row says, since the card's row is kept before its first line, and a card never moves to another board.
pub(crate) async fn write(
    unit: &mut Transaction,
    line: &KeptLine<'_>,
    prev: Option<&LineDigest>,
) -> Result<LineDigest, Failure> {
    let digest = digest(line, prev).map_err(|_| {
        Failure::Misused(
            "`append` wrote a line that has no canonical text, and so no digest: a number of it is further from 0 than 2^53 − 1, or its payload is not JSON, nests deeper than 127 levels, writes a name twice in one object, holds half a surrogate pair, or holds a number that is a fraction or is written with a point, with an exponent or as `-0`.",
        )
    })?;
    sqlx::query!(
        "INSERT INTO events (org, seq, card, revision, board, at, actor, via, kind, v, body, policy, cause,
            prev, digest, salt)
        VALUES ($1, $2, $3, $4, (SELECT board FROM cards WHERE org = $1 AND id = $3),
            timestamptz 'epoch' + $5::bigint * interval '1 microsecond',
            $6, $7, $8, $9, $10, $11, $12,
            decode($13, 'hex'), decode($14, 'hex'), $15)",
        line.organisation.as_str(),
        i64::from(line.seq),
        line.spot.map(|spot| spot.card.as_uuid()),
        line.spot.map(|spot| i64::from(spot.revision.get())),
        line.at_micros,
        line.actor.as_uuid(),
        line.via,
        line.kind,
        i32::from(line.v.get()),
        line.payload,
        i64::from(line.policy.get().get()),
        line.cause.map(i64::from),
        prev.map(LineDigest::as_str),
        digest.as_str(),
        line.salt.0.as_slice()
    )
    .execute(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    Ok(digest)
}

/// Writes in the row of each of `cards`, of the organisation `org`, what a list tells of the card and which of its asks wait, and for whom, as its lines fold that `unit` reads, the unit's own among them. A card that holds a line that this program cannot read, a newer program's or one that does not read, keeps what its row holds.
///
/// # Errors
///
/// [`Failure::Corrupt`] where what a list tells of a card would be written as no JSON; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn list(unit: &mut Transaction, org: &str, cards: &[Uuid]) -> Result<(), Failure> {
    let mut lines: BTreeMap<Option<Uuid>, Vec<Row>> = BTreeMap::new();
    for row in of_cards(unit, org, cards).await? {
        lines.entry(row.card).or_default().push(row);
    }
    for rows in lines.into_values() {
        let columns = match folded(rows.into_iter().map(parsed)) {
            Some(Folded::Card(folded)) => Columns::of(&folded)?,
            Some(Folded::Newer { kind: _, v: _ } | Folded::Unread { first: _, newer: _ })
            | None => {
                continue;
            }
        };
        sqlx::query!(
            "UPDATE cards SET created = $3, title = $4, type = $5, role = $6,
                since = timestamptz 'epoch' + $7::bigint * interval '1 microsecond',
                holder = $8, owner = $9, reporter = $10, engineer = $11, tags = $12, open = $13,
                asks = $14
            WHERE org = $1 AND id = $2",
            org,
            columns.id,
            columns.created,
            columns.title,
            columns.r#type,
            columns.role,
            columns.since,
            columns.holder,
            columns.owner,
            columns.reporter,
            columns.engineer,
            columns.tags.as_deref(),
            columns.open,
            columns.asks
        )
        .execute(unit.connection())
        .await
        .map_err(|error| of(&error))?;
    }
    Ok(())
}

/// Moves `board`'s next number on by `count`, the cards that the unit created on it, in the organisation `org`.
async fn move_number(
    unit: &mut Transaction,
    org: &str,
    board: &BoardId,
    count: u32,
) -> Result<(), Failure> {
    let next = sqlx::query_scalar!(
        "UPDATE boards SET next_number = next_number + $3 WHERE org = $1 AND id = $2
        RETURNING next_number",
        org,
        board.as_str(),
        i64::from(count)
    )
    .fetch_optional(unit.connection())
    .await
    .map_err(|error| of(&error))?
    .ok_or_else(|| Failure::Corrupt(format!("The store keeps no board `{board}`.")))?;
    if number(next).is_none() {
        return Err(Failure::Corrupt(format!(
            "The board `{board}`'s next number would be {next}, past {}.",
            u32::MAX
        )));
    }
    Ok(())
}
