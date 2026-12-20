// SPDX-License-Identifier: Apache-2.0
//! How a unit writes its lines: under the head, each with the next `seq`, its card's next revision and the unit's time, and with each card's row and each board's next number moved on.

use std::collections::BTreeMap;
use std::num::NonZeroU32;

use board_ports::{Failure, Line};
use pg::Transaction;
use wire::board::{BoardId, CardCreated, CardId, GREATEST_EXACT, Seq, Spot};
use wire::log::{Entry, Event};

use crate::failures::{CARD_ID, of, raced_on, read};
use crate::lines::{body, number, seq_column, time, uuid, via};
use crate::steps::{self, BOARD, CARD, HEAD, TIME};

/// Writes `lines`, in their order, as the port's `append` says, and returns them as the log holds them.
///
/// # Errors
///
/// [`Failure::Misused`] before the time was read, for a line on a card that the unit did not name by its lock, for a card created without its board's lock, or for a line other than a card's creation on a card that the store does not hold; [`Failure::Raced`] where another unit kept a card of the same id first; [`Failure::Corrupt`] for a number past its bound, or where the head is missing; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn append(
    mut unit: Transaction,
    lines: &[Line],
) -> Result<(Transaction, Vec<Entry>), Failure> {
    named(&unit, lines)?;
    unit.take(HEAD, &[])
        .map_err(|_| Failure::Misused("The head was locked out of order."))?;
    let micros = unit.time().await.map_err(read)?;
    let at = time(micros)?;
    let first = head(&mut unit, lines.len()).await?;
    let mut revisions: BTreeMap<CardId, NonZeroU32> = BTreeMap::new();
    let mut created: BTreeMap<BoardId, u32> = BTreeMap::new();
    let mut entries = Vec::with_capacity(lines.len());
    for (line, seq) in lines.iter().zip(first..) {
        let revision = if let Some(card) = creation(&line.event) {
            keep_card(&mut unit, line.card, &card.board, card.number).await?;
            let count = created.entry(card.board.clone()).or_default();
            *count = count.saturating_add(1);
            NonZeroU32::MIN
        } else {
            let last = revisions.get(&line.card).copied();
            next_revision(&mut unit, line, last).await?
        };
        revisions.insert(line.card, revision);
        let seq = Seq::new(seq.unsigned_abs()).ok_or_else(|| past_seq(seq))?;
        write(&mut unit, line, seq, revision, micros).await?;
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
            "UPDATE cards SET revision = $2 WHERE id = $1",
            uuid(&card)?,
            i64::from(revision.get())
        )
        .execute(unit.connection())
        .await
        .map_err(|error| of(&error))?;
    }
    for (board, count) in created {
        move_number(&mut unit, &board, count).await?;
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

/// Returns the card that `event` creates, where it creates one.
fn creation(event: &Event) -> Option<&CardCreated> {
    if let Event::CardCreated(card) = event {
        return Some(card);
    }
    None
}

/// Moves the head on by `count` lines, and returns the `seq` of the first of them. The head's row stays locked until the unit ends, so that no other unit numbers a line meanwhile.
async fn head(unit: &mut Transaction, count: usize) -> Result<i64, Failure> {
    let count = i64::try_from(count).unwrap_or(i64::MAX);
    let last = sqlx::query_scalar!("UPDATE head SET seq = seq + $1 RETURNING seq", count)
        .fetch_optional(unit.connection())
        .await
        .map_err(|error| of(&error))?
        .ok_or_else(|| Failure::Corrupt("The log's head is missing.".to_owned()))?;
    if u64::try_from(last).is_ok_and(|last| last > GREATEST_EXACT) {
        return Err(past_seq(last));
    }
    Ok(last.saturating_sub(count).saturating_add(1))
}

/// Says that a line's `seq` would pass its bound.
fn past_seq(seq: i64) -> Failure {
    Failure::Corrupt(format!(
        "A line's `seq` would be {seq}, past {GREATEST_EXACT}, the greatest that a line's number holds."
    ))
}

/// Keeps the row of `card`, created on `board` with `number`, at its first revision.
async fn keep_card(
    unit: &mut Transaction,
    card: CardId,
    board: &BoardId,
    number: NonZeroU32,
) -> Result<(), Failure> {
    sqlx::query!(
        "INSERT INTO cards (id, board, number, revision) VALUES ($1, $2, $3, 1)",
        uuid(&card)?,
        board.as_str(),
        i64::from(number.get())
    )
    .execute(unit.connection())
    .await
    .map(|_| ())
    .map_err(|error| raced_on(pg::Failure::of(&error), Some(CARD_ID)))
}

/// Returns the revision of `line`'s card after it: one past `last`, its revision after the unit's last line on it, or else past the revision that its row keeps.
async fn next_revision(
    unit: &mut Transaction,
    line: &Line,
    last: Option<NonZeroU32>,
) -> Result<NonZeroU32, Failure> {
    let last = match last {
        Some(last) => i64::from(last.get()),
        None => sqlx::query_scalar!(
            "SELECT revision FROM cards WHERE id = $1",
            uuid(&line.card)?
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

/// Writes the row of `line`, numbered `seq`, its card at `revision` after it, at the unit's time, `micros` since the Unix epoch.
async fn write(
    unit: &mut Transaction,
    line: &Line,
    seq: Seq,
    revision: NonZeroU32,
    micros: i64,
) -> Result<(), Failure> {
    sqlx::query!(
        "INSERT INTO events (seq, card, revision, at, actor, via, kind, v, body, policy, cause)
        VALUES ($1, $2, $3, timestamptz 'epoch' + $4::bigint * interval '1 microsecond',
            $5, $6, $7, $8, $9, $10, $11)",
        seq_column(seq),
        uuid(&line.card)?,
        i64::from(revision.get()),
        micros,
        uuid(&line.actor)?,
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

/// Moves `board`'s next number on by `count`, the cards that the unit created on it.
async fn move_number(unit: &mut Transaction, board: &BoardId, count: u32) -> Result<(), Failure> {
    let next = sqlx::query_scalar!(
        "UPDATE boards SET next_number = next_number + $2 WHERE id = $1 RETURNING next_number",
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
