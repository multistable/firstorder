// SPDX-License-Identifier: Apache-2.0
//! The reads that need no unit, each on a connection of its own and in the organisation that the store's database is bound to: a card, by its id or by its board and number, the same with its lines, in a unit that reads one moment, which its caller goes on with, the feed, a replay of the organisation's whole log, which compares each card's fold with its row, what a list tells of the card and which of its asks wait among it (`listed`), and with its links, in `chain`, a run of lines for the check of the log's chain, in `page`, a page of lines, each with its board, in `listed`, a page of a list of cards, and, in `asked`, one of a list of asks, neither of which folds any; and in `reader`, which cards whoever either is for reads. Each that folds a card's lines folds them as a unit's lock does, by one function.

mod asked;
mod chain;
mod listed;
mod page;
mod reader;

use std::collections::{BTreeMap, BTreeSet};
use std::num::{NonZeroU16, NonZeroU32};

use board_ports::{CardNamed, Failure, Fed, Followed, Read, Replay, UnreadLine, WithLines};
use pg::{Bound, Isolation, Transaction};
use uuid::Uuid;
use wire::board::{BoardId, CardId, Seq};

use crate::failures::{of, read};
use crate::lines::{
    Folded, Readable, Row, Unread, fold, folded, head, of_card, parsed, seq, with_lines,
};
use crate::links::{self, KeptLink};

pub(crate) use asked::asks;
pub(crate) use chain::chained;
pub(crate) use listed::{Columns, listed};
pub(crate) use page::page;

/// A card as the store keeps it beside its lines.
struct Kept {
    /// Its id.
    id: Uuid,
    /// Its board.
    board: String,
    /// Its number on the board.
    number: i64,
    /// How many lines it has.
    revision: i64,
}

/// Returns `card` folded from its lines, as the port's `read_card` says.
///
/// # Errors
///
/// [`Failure::Unread`] where a line of a kind and a shape that this program knows does not read; [`Failure::Corrupt`] where no line creates a card that the store keeps; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn card(database: &Bound, card: CardId) -> Result<Option<Read>, Failure> {
    let (org, id) = (database.key().as_str(), card.as_uuid());
    let mut reading = database.begin().await.map_err(read)?;
    let kept = board_of(&mut reading, org, id).await?;
    // A card's row and its first line are kept by one unit, so the lines that a later
    // statement reads hold its creation. They are asked for where there is no row too, so
    // that a card that is not there takes the same statements as one that is, which its
    // caller may not be told of.
    let rows = of_card(&mut reading, org, id).await?;
    reading.finish().await.map_err(read)?;
    kept.map(|board| fold(id, &board, rows)).transpose()
}

/// Returns the card numbered `number` on `board`, folded from its lines, as the port's `read_numbered` says.
///
/// # Errors
///
/// As [`card`].
pub(crate) async fn numbered(
    database: &Bound,
    board: &BoardId,
    number: NonZeroU32,
) -> Result<Option<Read>, Failure> {
    let org = database.key().as_str();
    let mut reading = database.begin().await.map_err(read)?;
    let kept = numbered_on(&mut reading, org, board, number).await?;
    // As for `card`: the row and the card's first line are kept by one unit.
    let rows = match kept {
        Some(id) => Some((id, of_card(&mut reading, org, id).await?)),
        None => None,
    };
    reading.finish().await.map_err(read)?;
    rows.map(|(id, rows)| fold(id, board.as_str(), rows))
        .transpose()
}

/// Begins a unit that reads one snapshot of the store and writes nothing, and returns it with the card that `named` names and its lines, as the port's `begin_on` says.
///
/// # Errors
///
/// As [`card`].
pub(crate) async fn begin_on(
    database: &Bound,
    named: &CardNamed,
) -> Result<(Transaction, Option<WithLines>), Failure> {
    let org = database.key().as_str();
    let mut reading = snapshot(database).await?;
    let (id, board) = match named {
        CardNamed::Id(card) => {
            let id = card.as_uuid();
            (id, board_of(&mut reading, org, id).await?)
        }
        CardNamed::Numbered(board, number) => {
            let kept = numbered_on(&mut reading, org, board, *number).await?;
            let board = kept.map(|_| board.as_str().to_owned());
            // The id of no card, so that the lines of a card that is not there are asked for too.
            (kept.unwrap_or(Uuid::nil()), board)
        }
    };
    let rows = of_card(&mut reading, org, id).await?;
    let read = board
        .map(|board| with_lines(id, &board, rows))
        .transpose()?;
    Ok((reading, read))
}

/// Returns the board that the row of the card `id` of the organisation `org` names, as `reading` reads it. None where the store keeps no such row.
///
/// # Errors
///
/// The failure that the database answered, as the store reads it.
async fn board_of(
    reading: &mut Transaction,
    org: &str,
    id: Uuid,
) -> Result<Option<String>, Failure> {
    sqlx::query_scalar!(
        "SELECT board FROM cards WHERE org = $1 AND id = $2",
        org,
        id
    )
    .fetch_optional(reading.connection())
    .await
    .map_err(|error| of(&error))
}

/// Returns the id of the card numbered `number` on `board` of the organisation `org`, as `reading` reads it. None where the store keeps no such card.
///
/// # Errors
///
/// The failure that the database answered, as the store reads it.
async fn numbered_on(
    reading: &mut Transaction,
    org: &str,
    board: &BoardId,
    number: NonZeroU32,
) -> Result<Option<Uuid>, Failure> {
    sqlx::query_scalar!(
        "SELECT id FROM cards WHERE org = $1 AND board = $2 AND number = $3",
        org,
        board.as_str(),
        i64::from(number.get())
    )
    .fetch_optional(reading.connection())
    .await
    .map_err(|error| of(&error))
}

/// Returns the lines of the organisation's log after `after`, at most `limit` of them, and its head, as the port's `follow` says: 0, which reads as none, where the organisation has no row of the head. Both are read in one snapshot, which holds every line of each unit kept before it and none of the others: a unit numbers its lines under its organisation's head's lock, which it holds until it is kept, so the lines kept are always those from 1 to the head.
///
/// # Errors
///
/// [`Failure::Corrupt`] where a line's number, or the head, is no line's; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn follow(
    database: &Bound,
    after: Option<Seq>,
    limit: NonZeroU16,
) -> Result<Followed, Failure> {
    let org = database.key().as_str();
    let mut reading = snapshot(database).await?;
    let head = last(&mut reading, org).await?;
    let rows = sqlx::query_as!(
        Row,
        "SELECT seq, card, revision,
            CASE WHEN isfinite(at) AND at < timestamptz '294247-01-01 00:00:00+00'
                THEN (extract(epoch FROM at) * 1000000)::bigint END AS at,
            actor, via, kind, v, body, policy, cause
        FROM events WHERE org = $1 AND seq > $2 ORDER BY seq LIMIT $3",
        org,
        after.map_or(0, i64::from),
        i64::from(limit.get())
    )
    .fetch_all(reading.connection())
    .await
    .map_err(|error| of(&error))?;
    reading.finish().await.map_err(read)?;
    let lines = rows.into_iter().map(fed).collect::<Result<_, _>>()?;
    Ok(Followed { lines, head })
}

/// Returns the head of the log of the organisation `org` as `reading` reads it: none where the organisation has no row of it, or one at 0.
///
/// # Errors
///
/// [`Failure::Corrupt`] where it is no line's number; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
async fn last(reading: &mut Transaction, org: &str) -> Result<Option<Seq>, Failure> {
    let kept = sqlx::query_scalar!("SELECT seq FROM head WHERE org = $1", org)
        .fetch_optional(reading.connection())
        .await
        .map_err(|error| of(&error))?;
    head(kept.unwrap_or(0))
}

/// Returns `row` as the feed passes it: a line that this program reads; or, by its place and its kind, one that a newer program wrote or one that does not read.
///
/// # Errors
///
/// [`Failure::Corrupt`] where its number is no line's, since nobody could then say which line was passed.
fn fed(row: Row) -> Result<Fed, Failure> {
    let (seq, card) = (seq(row.seq)?, row.card.map(CardId::from_uuid));
    Ok(match parsed(row) {
        Ok(Readable::Entry(entry)) => Fed::Line(entry),
        Ok(Readable::Newer { kind, v }) => Fed::Newer { seq, card, kind, v },
        Err(unread) => Fed::Unread {
            seq,
            card,
            kind: unread.kind,
        },
    })
}

/// Folds every card that the organisation's log holds lines of or that the store keeps of it, and compares each fold with the card as kept, as the port's `replay` says, reading the cards and the lines in one snapshot. A line that names no card is counted among the lines read, and folds into no card. A line that does not read is named, whether it names a card or none, and its card is left unfolded. A row whose number is none that a line has is named too, whatever its kind and its shape.
///
/// # Errors
///
/// [`Failure::Corrupt`] where what a list tells of a card, or a link's locator, would be written as no JSON; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn replay(database: &Bound) -> Result<Replay, Failure> {
    let org = database.key().as_str();
    let mut reading = snapshot(database).await?;
    let cards = sqlx::query_as!(
        Kept,
        "SELECT id, board, number, revision FROM cards WHERE org = $1 ORDER BY id",
        org
    )
    .fetch_all(reading.connection())
    .await
    .map_err(|error| of(&error))?;
    let mut kept_columns = listed::kept(&mut reading, org).await?;
    let rows = sqlx::query_as!(
        Row,
        "SELECT seq, card, revision,
            CASE WHEN isfinite(at) AND at < timestamptz '294247-01-01 00:00:00+00'
                THEN (extract(epoch FROM at) * 1000000)::bigint END AS at,
            actor, via, kind, v, body, policy, cause
        FROM events WHERE org = $1 ORDER BY card, revision",
        org
    )
    .fetch_all(reading.connection())
    .await
    .map_err(|error| of(&error))?;
    let linked = sqlx::query!(
        "SELECT card, link, form, locator FROM links WHERE org = $1",
        org
    )
    .fetch_all(reading.connection())
    .await
    .map_err(|error| of(&error))?;
    reading.finish().await.map_err(read)?;
    let mut replayed = Replay {
        cards: 0,
        newer: 0,
        lines: u64::try_from(rows.len()).unwrap_or(u64::MAX),
        drifted: Vec::new(),
        unread: Vec::new(),
    };
    // By the number that each row holds, whether it is a line's or not.
    let mut unreadable: BTreeMap<i64, UnreadLine> = BTreeMap::new();
    let mut lines: BTreeMap<Uuid, Vec<Result<Readable, Unread>>> = BTreeMap::new();
    for row in rows {
        let (number, card) = (row.seq, row.card);
        let line = parsed(row);
        if let Some(named) = unread(&line, number, card) {
            unreadable.insert(number, named);
        }
        if let Some(card) = card {
            lines.entry(card).or_default().push(line);
        }
    }
    replayed.unread = unreadable.into_values().collect();
    let mut kept_links: BTreeMap<Uuid, BTreeSet<KeptLink>> = BTreeMap::new();
    for row in linked {
        kept_links
            .entry(row.card)
            .or_default()
            .insert((row.link, row.form, row.locator));
    }
    let mut kept: BTreeMap<Uuid, Kept> = cards.into_iter().map(|card| (card.id, card)).collect();
    let every: BTreeSet<Uuid> = kept.keys().chain(lines.keys()).copied().collect();
    for id in every {
        let own = lines.remove(&id).unwrap_or_default();
        let held = (
            kept_links.remove(&id).unwrap_or_default(),
            kept_columns.remove(&id),
        );
        let kept = kept.remove(&id);
        compare(&mut replayed, id, kept.as_ref(), &held, folded(own))?;
    }
    Ok(replayed)
}

/// Returns the row that was read as `line`, whose number is `number` and which is about `card`, as a replay names an unread line: none where it reads, or where a newer program wrote it. But a row whose number is none that a line has is unread whatever its kind and its shape, since no program gives a line such a number, a newer one either.
fn unread(line: &Result<Readable, Unread>, number: i64, card: Option<Uuid>) -> Option<UnreadLine> {
    let seq = seq(number).ok();
    let kind = match line {
        Err(unread) => &unread.kind,
        Ok(Readable::Newer { kind, v: _ }) if seq.is_none() => kind,
        Ok(Readable::Entry(_) | Readable::Newer { kind: _, v: _ }) => return None,
    };
    Some(UnreadLine {
        seq,
        card: card.map(CardId::from_uuid),
        kind: kind.clone(),
    })
}

/// Counts `read`, the fold of the lines of the card `id`, in `replayed`: a card folded, which drifted where the store keeps no row of it, `kept` none, or where it differs from `kept` in its id, its board, its number or its revision, or from `held`, the rows of its links and what its row keeps for a list, in either; a card left unfolded, since it holds a line that a newer program wrote or one that does not read, which drifted where the store keeps no row of it; or no card, which drifted.
fn compare(
    replayed: &mut Replay,
    id: Uuid,
    kept: Option<&Kept>,
    (links, columns): &(BTreeSet<KeptLink>, Option<Columns>),
    read: Option<Folded>,
) -> Result<(), Failure> {
    let same = match read {
        Some(Folded::Card(folded)) => {
            replayed.cards = replayed.cards.saturating_add(1);
            let (card, told) = (&folded.card, Columns::of(&folded)?);
            match kept {
                Some(kept) => {
                    card.id.as_uuid() == kept.id
                        && card.board.as_str() == kept.board
                        && i64::from(card.number.get()) == kept.number
                        && i64::from(card.revision.get()) == kept.revision
                        && links::rows(card.links.values())? == *links
                        && columns.as_ref() == Some(&told)
                }
                None => false,
            }
        }
        Some(
            Folded::Newer { kind: _, v: _ }
            | Folded::Unread {
                first: _,
                newer: true,
            },
        ) => {
            replayed.newer = replayed.newer.saturating_add(1);
            kept.is_some()
        }
        Some(Folded::Unread {
            first: _,
            newer: false,
        }) => kept.is_some(),
        None => false,
    };
    if !same {
        replayed.drifted.push(CardId::from_uuid(id));
    }
    Ok(())
}

/// Begins a transaction that reads one snapshot of the store and writes nothing, on a connection of its own.
async fn snapshot(database: &Bound) -> Result<Transaction, Failure> {
    let mut reading = database.begin().await.map_err(read)?;
    reading
        .isolate(Isolation::RepeatableRead)
        .await
        .map_err(read)?;
    reading.read_only().await.map_err(read)?;
    Ok(reading)
}
