// SPDX-License-Identifier: Apache-2.0
//! The given facts that a unit reads for a decision, under the locks that it holds: a capped tag's count for the day, the reporter of the card that a new card grows out of, and the line that wrote the cited words.

use std::collections::{BTreeMap, BTreeSet};

use board_ports::{Facts, Failure, Wanted};
use pg::Transaction;
use uuid::Uuid;
use wire::board::{ActorId, BoardId, CardId, CommentId, Seq, TagId};
use wire::log::Event;

use crate::failures::{of, read};
use crate::lines::{Readable, Row, creation, of_card, of_cards, parsed, readable};
use crate::steps::{self, BOARD, CARD, TIME};

/// A UTC day in microseconds. Unix time counts no leap second, so each day is as long.
const DAY: i64 = 86_400_000_000;

/// Returns the given facts that `wanted` names, of the organisation `org`, as the port's `facts` says.
///
/// # Errors
///
/// [`Failure::Misused`] before the time was read, for a count of a board that the unit has not locked, or for a comment on a card that it has not locked; [`Failure::Corrupt`] where a line of a kind and a shape that this program knows, which the reporter or the cause is read from, does not read; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn facts(
    mut unit: Transaction,
    org: &str,
    wanted: &Wanted,
) -> Result<(Transaction, Facts), Failure> {
    if !unit.taken(TIME, &[]) {
        return Err(Failure::Misused("`facts` came before the time was read."));
    }
    let today = match &wanted.capped {
        Some((board, tags)) => {
            if !unit.taken(BOARD, steps::board(board)) {
                return Err(Failure::Misused(
                    "`facts` counted the cards of a board that the unit has not locked.",
                ));
            }
            today(&mut unit, org, board, tags).await?
        }
        None => BTreeMap::new(),
    };
    let from_reporter = match wanted.from {
        Some(card) => reporter(&mut unit, org, card).await?,
        None => None,
    };
    let cause = match &wanted.cites {
        Some((card, comment)) => {
            if !unit.taken(CARD, &steps::card(*card)) {
                return Err(Failure::Misused(
                    "`facts` read a comment on a card that the unit has not locked.",
                ));
            }
            cited(&mut unit, org, *card, comment).await?
        }
        None => None,
    };
    let facts = Facts {
        today,
        from_reporter,
        cause,
    };
    Ok((unit, facts))
}

/// Returns how many cards each of `tags` has brought on `board` on the UTC day of the unit's time, each tag counted, at 0 where it brought none.
///
/// A card counts where a create made it that day with the tag among the lines of its creating unit: the lines on it that carry its creation's time, since a later unit on the card reads its time after this one ended. A tag removed since still counts, and a split's pieces, which their card's split names, never do.
async fn today(
    unit: &mut Transaction,
    org: &str,
    board: &BoardId,
    tags: &[TagId],
) -> Result<BTreeMap<TagId, u32>, Failure> {
    let micros = unit.time().await.map_err(read)?;
    let start = micros.saturating_sub(micros.rem_euclid(DAY));
    let rows = sqlx::query_as!(
        Row,
        r#"SELECT line.seq, line.card, line.revision,
            (extract(epoch FROM line.at) * 1000000)::bigint AS "at!",
            line.actor, line.via, line.kind, line.v, line.body, line.policy, line.cause
        FROM cards
        JOIN events made ON made.org = cards.org AND made.card = cards.id AND made.revision = 1
        JOIN events line ON line.org = made.org AND line.card = made.card AND line.at = made.at
        WHERE cards.org = $1 AND cards.board = $2
            AND made.at >= timestamptz 'epoch' + $3::bigint * interval '1 microsecond'
            AND made.at < timestamptz 'epoch' + $4::bigint * interval '1 microsecond'
        ORDER BY line.card, line.revision"#,
        org,
        board.as_str(),
        start,
        start.saturating_add(DAY)
    )
    .fetch_all(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    let made = created(rows);
    let parents: Vec<Uuid> = made
        .values()
        .filter_map(|made| made.from.map(CardId::as_uuid))
        .collect();
    let pieces = pieces(of_cards(unit, org, &parents).await?);
    let mut counts: BTreeMap<TagId, u32> = tags.iter().map(|tag| (tag.clone(), 0)).collect();
    for (card, made) in made {
        if pieces.contains(&card) {
            continue;
        }
        for tag in made.tags {
            if let Some(count) = counts.get_mut(&tag) {
                *count = count.saturating_add(1);
            }
        }
    }
    Ok(counts)
}

/// A card as its creating unit made it, for a count of its tags.
#[derive(Default)]
struct Made {
    /// The card that it grew out of, where it grew out of one.
    from: Option<CardId>,
    /// The tags that its creating unit added.
    tags: BTreeSet<TagId>,
}

/// Returns each card that `rows`, the lines of creating units in the order of their cards' revisions, create, by its id. A line of a kind or a shape that this program does not know adds no tag, and nor does one that does not read, which so stops no create of another card.
fn created(rows: Vec<Row>) -> BTreeMap<Uuid, Made> {
    let mut made: BTreeMap<Uuid, Made> = BTreeMap::new();
    for row in rows {
        // Each row is joined to its card's, so each names its card.
        let Some(card) = row.card else {
            continue;
        };
        if let Ok(Readable::Entry(entry)) = parsed(row) {
            let card = made.entry(card).or_default();
            if let Some(creation) = creation(&entry.event) {
                card.from = creation.from;
            }
            if let Event::TagAdded(tag) = entry.event {
                card.tags.insert(tag.tag);
            }
        }
    }
    made
}

/// Returns the ids of the pieces that the splits among `rows` name, going past a line as [`created`] does.
fn pieces(rows: Vec<Row>) -> BTreeSet<Uuid> {
    let mut pieces = BTreeSet::new();
    for row in rows {
        if let Ok(Readable::Entry(entry)) = parsed(row)
            && let Event::CardSplit(split) = entry.event
        {
            for piece in split.pieces {
                pieces.insert(piece.card.as_uuid());
            }
        }
    }
    pieces
}

/// Returns the reporter of `card`, from the line that creates it. None where the store holds no such card, or where its creation is of a shape that this program does not know.
async fn reporter(
    unit: &mut Transaction,
    org: &str,
    card: CardId,
) -> Result<Option<ActorId>, Failure> {
    let row = sqlx::query_as!(
        Row,
        r#"SELECT seq, card, revision, (extract(epoch FROM at) * 1000000)::bigint AS "at!",
            actor, via, kind, v, body, policy, cause
        FROM events WHERE org = $1 AND card = $2 AND revision = 1"#,
        org,
        card.as_uuid()
    )
    .fetch_optional(unit.connection())
    .await
    .map_err(|error| of(&error))?;
    let Some(row) = row else {
        return Ok(None);
    };
    let seq = row.seq;
    match readable(row)? {
        Readable::Entry(entry) => creation(&entry.event)
            .map(|created| Some(created.reporter))
            .ok_or_else(|| {
                Failure::Corrupt(format!(
                    "The line {seq} of the log, the first of the card `{card}`, does not create it."
                ))
            }),
        Readable::Newer { kind: _, v: _ } => Ok(None),
    }
}

/// Returns the `seq` of the line of `card` that last wrote the words of `comment`: its comment, or its last edit. None where no line of the card writes them.
async fn cited(
    unit: &mut Transaction,
    org: &str,
    card: CardId,
    comment: &CommentId,
) -> Result<Option<Seq>, Failure> {
    let mut cause = None;
    for row in of_card(unit, org, card.as_uuid()).await? {
        if let Readable::Entry(entry) = readable(row)?
            && words(&entry.event) == Some(comment)
        {
            cause = Some(entry.seq);
        }
    }
    Ok(cause)
}

/// Returns the comment whose words `event` writes, where it writes some: a comment, or its edit.
const fn words(event: &Event) -> Option<&CommentId> {
    if let Event::CommentAdded(added) = event {
        return Some(&added.comment);
    }
    if let Event::CommentEdited(edited) = event {
        return Some(&edited.comment);
    }
    None
}
