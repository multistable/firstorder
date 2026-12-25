// SPDX-License-Identifier: Apache-2.0
//! How a unit writes its lines: under its organisation's head, each with the organisation's next `seq`, its card's next revision and the unit's time, and with each card's row, each board's next number and each card's links moved on, all in the unit's organisation.

use std::collections::BTreeMap;
use std::num::NonZeroU32;

use board_ports::{Failure, Line};
use pg::Transaction;
use wire::board::{BoardId, CardId, GREATEST_EXACT, Seq, Spot};
use wire::log::Entry;

use crate::failures::{CARD_ID, of, raced_on, read};
use crate::lines::{body, creation, number, seq_column, time, via};
use crate::links;
use crate::steps::{self, BOARD, CARD, HEAD, TIME};

/// Writes `lines`, in their order, in the log of the organisation `org`, as the port's `append` says, and returns them as the log holds them.
///
/// # Errors
///
/// [`Failure::Misused`] before the time was read, for a line on a card that the unit did not name by its lock, for a card created without its board's lock, or for a line other than a card's creation on a card that the store does not hold; [`Failure::Raced`] where another unit kept a card of the same id first; [`Failure::Corrupt`] for a number past its bound; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn append(
    mut unit: Transaction,
    org: &str,
    lines: &[Line],
) -> Result<(Transaction, Vec<Entry>), Failure> {
    named(&unit, lines)?;
    unit.take(HEAD, &[])
        .map_err(|_| Failure::Misused("The head was locked out of order."))?;
    let micros = unit.time().await.map_err(read)?;
    let at = time(micros)?;
    let first = head(&mut unit, org, lines.len()).await?;
    let mut revisions: BTreeMap<CardId, NonZeroU32> = BTreeMap::new();
    let mut created: BTreeMap<BoardId, u32> = BTreeMap::new();
    let mut entries = Vec::with_capacity(lines.len());
    for (line, seq) in lines.iter().zip(first..) {
        let revision = if let Some(card) = creation(&line.event) {
            keep_card(&mut unit, org, line.card, &card.board, card.number).await?;
            let count = created.entry(card.board.clone()).or_default();
            *count = count.saturating_add(1);
            NonZeroU32::MIN
        } else {
            let last = revisions.get(&line.card).copied();
            next_revision(&mut unit, org, line, last).await?
        };
        revisions.insert(line.card, revision);
        let seq = Seq::new(seq.unsigned_abs()).ok_or_else(|| past_seq(seq))?;
        write(&mut unit, org, line, seq, revision, micros).await?;
        links::keep(&mut unit, org, line).await?;
        entries.push(Entry {
            seq,
            spot: Some(Spot {
                card: line.card,
                revision,
            }),
            at,
            actor: line.actor,
            via: line.via.into(),
            event: line.event.clone(),
            policy: line.policy,
            cause: line.cause,
        });
    }
    for (card, revision) in revisions {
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
    for (board, count) in created {
        move_number(&mut unit, org, &board, count).await?;
    }
    Ok((unit, entries))
}

/// Refuses `lines` where the unit has not read its time, has not named one of their cards by its lock, or creates a card without its board's lock.
fn named(unit: &Transaction, lines: &[Line]) -> Result<(), Failure> {
    if !unit.taken(TIME, &[]) {
        return Err(Failure::Misused("`append` came before the time was read."));
    }
    for line in lines {
        if !unit.taken(CARD, &steps::card(line.card)) {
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

/// Moves the head of the organisation `org` on by `count` lines, and returns the `seq` of the first of them. An organisation that has no row of the head stands at 0, and the statement that moves its head makes its row, under the row's lock, as it moves one that is there. The row stays locked until the unit ends, so that no other unit of the organisation numbers a line meanwhile, and a unit of another organisation waits for its own row alone; of two units that make an organisation's row at once, the second waits for the first and then moves the row that the first kept. A `seq` past its bound is refused as its line is numbered.
async fn head(unit: &mut Transaction, org: &str, count: usize) -> Result<i64, Failure> {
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
    Ok(last.saturating_sub(count).saturating_add(1))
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

/// Returns the revision of `line`'s card after it: one past `last`, its revision after the unit's last line on it, or else past the revision that its row in the organisation `org` keeps.
async fn next_revision(
    unit: &mut Transaction,
    org: &str,
    line: &Line,
    last: Option<NonZeroU32>,
) -> Result<NonZeroU32, Failure> {
    let last = match last {
        Some(last) => i64::from(last.get()),
        None => sqlx::query_scalar!(
            "SELECT revision FROM cards WHERE org = $1 AND id = $2",
            org,
            line.card.as_uuid()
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
            "The card `{}`'s revision would pass {}.",
            line.card,
            u32::MAX
        ))
    })
}

/// Writes the row of `line` in the log of the organisation `org`, numbered `seq`, its card at `revision` after it, at the unit's time, `micros` since the Unix epoch, with the board that its card's row says: the card's row is kept before its first line, and a card never moves to another board.
async fn write(
    unit: &mut Transaction,
    org: &str,
    line: &Line,
    seq: Seq,
    revision: NonZeroU32,
    micros: i64,
) -> Result<(), Failure> {
    sqlx::query!(
        "INSERT INTO events (org, seq, card, revision, board, at, actor, via, kind, v, body, policy, cause)
        VALUES ($1, $2, $3, $4, (SELECT board FROM cards WHERE org = $1 AND id = $3),
            timestamptz 'epoch' + $5::bigint * interval '1 microsecond',
            $6, $7, $8, $9, $10, $11, $12)",
        org,
        seq_column(seq),
        line.card.as_uuid(),
        i64::from(revision.get()),
        micros,
        line.actor.as_uuid(),
        via(line.via)?,
        line.event.kind(),
        i32::from(line.event.v().get()),
        body(&line.event)?,
        i64::from(line.policy.get().get()),
        line.cause.map(seq_column)
    )
    .execute(unit.connection())
    .await
    .map(|_| ())
    .map_err(|error| of(&error))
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
