// SPDX-License-Identifier: Apache-2.0
//! A line of the log as its row holds it, the reads of a card's lines and the card that they fold into, and the numbers, the ids and the time as Postgres holds them.

use std::num::{NonZeroU16, NonZeroU32};
use std::str::FromStr as _;

use board_domain::chain::LineDigest;
use board_domain::{Card, Listed, WaitingAsk, waiting};
use board_ports::{Failure, Read, WithLines};
use jiff::Timestamp;
use pg::Transaction;
use serde_json::{Value, json};
use uuid::Uuid;
use wire::Time;
use wire::access::OrganisationId;
use wire::board::{BoardId, CardCreated, Seq, Via};
use wire::log::{Entry, Event};

use crate::failures::of;

/// A row of the log as the store reads it, its time in microseconds since the Unix epoch.
pub(crate) struct Row {
    /// Its number in the whole log.
    pub(crate) seq: i64,
    /// Its card, where it names one: a line about the organisation names none.
    pub(crate) card: Option<Uuid>,
    /// Its card's revision after it, where it names a card.
    pub(crate) revision: Option<i64>,
    /// When it was written. Absent where microseconds count no such instant, as in the read for the check of the chain, which says why: the line is then unread, and fails no read whole.
    pub(crate) at: Option<i64>,
    /// Who did what it says.
    pub(crate) actor: Uuid,
    /// The door that the act came through.
    pub(crate) via: String,
    /// Its event's kind.
    pub(crate) kind: String,
    /// The shape of its kind that it was written in.
    pub(crate) v: i32,
    /// The text of its payload's JSON.
    pub(crate) body: String,
    /// The number of the policy that judged it.
    pub(crate) policy: i64,
    /// The `seq` of the line that led to it.
    pub(crate) cause: Option<i64>,
}

/// What a row reads as: a line of a kind and a shape that this program knows, or one that a newer program wrote.
pub(crate) enum Readable {
    /// A line that this program reads.
    Entry(Box<Entry>),
    /// A line of a kind, or of a shape of its kind, that this program does not know.
    Newer {
        /// Its kind.
        kind: String,
        /// The shape of its kind that it was written in.
        v: NonZeroU16,
    },
}

/// Returns the text of `event`'s payload, as its JSON is written, which a row keeps as its body.
pub(crate) fn body(event: &Event) -> Result<String, Failure> {
    let mut written = serde_json::to_value(event)
        .map_err(|_| Failure::Corrupt(format!("A line of `{}` does not write.", event.kind())))?;
    Ok(written
        .get_mut("payload")
        .map_or(Value::Null, Value::take)
        .to_string())
}

/// Returns the lines of the card `id` of the organisation `org`, in the order of its revisions, as `unit` reads them.
///
/// # Errors
///
/// The failure that the database answered, as the store reads it.
pub(crate) async fn of_card(
    unit: &mut Transaction,
    org: &str,
    id: Uuid,
) -> Result<Vec<Row>, Failure> {
    sqlx::query_as!(
        Row,
        "SELECT seq, card, revision,
            CASE WHEN isfinite(at) AND at < timestamptz '294247-01-01 00:00:00+00'
                THEN (extract(epoch FROM at) * 1000000)::bigint END AS at,
            actor, via, kind, v, body, policy, cause
        FROM events WHERE org = $1 AND card = $2 ORDER BY revision",
        org,
        id
    )
    .fetch_all(unit.connection())
    .await
    .map_err(|error| of(&error))
}

/// Returns the lines of the cards `ids` of the organisation `org`, each card's in the order of its revisions, the cards by id, as `unit` reads them.
///
/// # Errors
///
/// The failure that the database answered, as the store reads it.
pub(crate) async fn of_cards(
    unit: &mut Transaction,
    org: &str,
    ids: &[Uuid],
) -> Result<Vec<Row>, Failure> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    sqlx::query_as!(
        Row,
        "SELECT seq, card, revision,
            CASE WHEN isfinite(at) AND at < timestamptz '294247-01-01 00:00:00+00'
                THEN (extract(epoch FROM at) * 1000000)::bigint END AS at,
            actor, via, kind, v, body, policy, cause
        FROM events WHERE org = $1 AND card = ANY($2) ORDER BY card, revision",
        org,
        ids
    )
    .fetch_all(unit.connection())
    .await
    .map_err(|error| of(&error))
}

/// Returns the card that `event` creates, where it creates one.
pub(crate) const fn creation(event: &Event) -> Option<&CardCreated> {
    if let Event::CardCreated(card) = event {
        return Some(card);
    }
    None
}

/// A card as its lines fold, with those lines, and what its row keeps of it for a list of cards and for one of asks.
pub(crate) struct FoldedCard {
    /// The card.
    pub(crate) card: Card,
    /// What a list of cards tells of it.
    pub(crate) listed: Listed,
    /// Its asks that are not settled, each with whom it waits for.
    pub(crate) asks: Vec<WaitingAsk>,
    /// The lines, in the order of its revisions.
    pub(crate) lines: Vec<Entry>,
}

/// What a card's lines fold into, by themselves.
pub(crate) enum Folded {
    /// The card, with what its row keeps of it for the lists.
    Card(Box<FoldedCard>),
    /// Nothing: this line, which a newer program wrote, is the first of them that this program cannot read.
    Newer {
        /// Its kind.
        kind: String,
        /// The shape of its kind that it was written in.
        v: NonZeroU16,
    },
    /// Nothing: a line that does not read is the first of them that this program cannot read.
    Unread {
        /// That line.
        first: Unread,
        /// Whether a newer program wrote a line after it.
        newer: bool,
    },
}

/// Folds `rows`, the lines of the card `card` in the order of its revisions, into the card that the store reads, or into the first line that this program cannot read, with `board`, the board that the card's row holds.
///
/// # Errors
///
/// [`Failure::Unread`] where a line of a kind and a shape that this program knows does not read, with that board, where it is one's id; [`Failure::Corrupt`] where the lines make no card, or where `board` is no board's id.
pub(crate) fn fold(card: Uuid, board: &str, rows: Vec<Row>) -> Result<Read, Failure> {
    with_lines(card, board, rows).map(|whole| whole.read)
}

/// Folds `rows` as [`fold`] does, and returns the card with the lines that it was folded from: none beside a card that holds a newer program's line.
///
/// # Errors
///
/// As [`fold`].
pub(crate) fn with_lines(card: Uuid, board: &str, rows: Vec<Row>) -> Result<WithLines, Failure> {
    match folded(rows.into_iter().map(parsed)) {
        Some(Folded::Card(folded)) => Ok(WithLines {
            read: Read::Card(Box::new(folded.card)),
            lines: folded.lines,
        }),
        Some(Folded::Unread { first, newer: _ }) => {
            Err(first.failed(BoardId::from_str(board).ok()))
        }
        Some(Folded::Newer { kind, v }) => Ok(WithLines {
            read: Read::Newer {
                board: BoardId::from_str(board).map_err(|_| {
                    Failure::Corrupt(format!(
                        "The card `{card}` is kept on the board `{board}`, which is no board's id."
                    ))
                })?,
                kind,
                v,
            },
            lines: Vec::new(),
        }),
        None => Err(Failure::Corrupt(format!(
            "The card `{card}` is kept, and no line of the log creates it."
        ))),
    }
}

/// Folds `lines`, a card's in the order of its revisions, each as [`parsed`] read it, for each that folds them: a read of the card and its lock, by [`fold`], the unit that writes the card's row and the replay. None where they make no card.
pub(crate) fn folded(lines: impl IntoIterator<Item = Result<Readable, Unread>>) -> Option<Folded> {
    let (mut entries, mut unread) = (Vec::new(), None);
    for line in lines {
        match line {
            Ok(Readable::Entry(entry)) => entries.push(*entry),
            Ok(Readable::Newer { kind, v }) => {
                return Some(match unread {
                    None => Folded::Newer { kind, v },
                    Some(first) => Folded::Unread { first, newer: true },
                });
            }
            Err(line) => unread = unread.or(Some(line)),
        }
    }
    if let Some(first) = unread {
        return Some(Folded::Unread {
            first,
            newer: false,
        });
    }
    board_domain::listed(&entries).map(|(card, listed)| {
        let asks = waiting(&card, &entries);
        Folded::Card(Box::new(FoldedCard {
            card,
            listed,
            asks,
            lines: entries,
        }))
    })
}

/// A row that does not read as a line, and is of no newer program's: what may be said of it, and nothing of its text.
pub(crate) struct Unread {
    /// Its number in the whole log, as its column holds it.
    pub(crate) seq: i64,
    /// Its event's kind.
    pub(crate) kind: String,
}

impl Unread {
    /// Returns the failure of a call that the line stops, which folds a card whose row holds `board`, or folds none, or one whose row holds no board's id.
    fn failed(&self, board: Option<BoardId>) -> Failure {
        Failure::Unread(board_ports::Unread {
            board,
            sentence: format!(
                "The line {} of the log does not read as a line of `{}`.",
                self.seq, self.kind
            ),
        })
    }
}

/// Reads `row` as [`parsed`] does, for a caller that a line which does not read stops, and that folds no card.
///
/// # Errors
///
/// [`Failure::Unread`] where it is of a kind and a shape that this program knows, and does not read.
pub(crate) fn readable(row: Row) -> Result<Readable, Failure> {
    parsed(row).map_err(|unread| unread.failed(None))
}

/// Reads `row` as the published language reads an entry, its payload under its kind, so that a line reads with the same bounds as an entry: a `seq` up to 2^53 − 1, a revision and a policy's number from 1, and a card's spot whole, or absent from a line that names no card.
///
/// # Errors
///
/// [`Unread`] where it is of a kind and a shape that this program knows, and does not read, or where its shape is no number of one.
pub(crate) fn parsed(row: Row) -> Result<Readable, Unread> {
    let shape = u16::try_from(row.v).ok().and_then(NonZeroU16::new);
    let known = Event::KINDS
        .iter()
        .find(|(kind, _)| *kind == row.kind)
        .map(|(_, known)| *known);
    let read = match shape {
        Some(v) if known.is_none_or(|known| v > known) => {
            return Ok(Readable::Newer { kind: row.kind, v });
        }
        Some(_) => entry(&row),
        None => None,
    };
    read.map(|entry| Readable::Entry(Box::new(entry)))
        .ok_or(Unread {
            seq: row.seq,
            kind: row.kind,
        })
}

/// Returns the entry that `row`, of a kind and a shape that this program knows, reads as, where it reads.
fn entry(row: &Row) -> Option<Entry> {
    let payload: Value = serde_json::from_str(&row.body).ok()?;
    let at = Timestamp::from_microsecond(row.at?).ok()?;
    let written = json!({
        "seq": row.seq,
        "card": row.card.map(|card| card.to_string()),
        "revision": row.revision,
        "at": at.to_string(),
        "actor": row.actor.to_string(),
        "via": row.via,
        "kind": row.kind,
        "payload": payload,
        "policy": row.policy,
        "cause": row.cause,
    });
    serde_json::from_value(written).ok()
}

/// Returns `time` in microseconds since the Unix epoch, as the store reads it from Postgres, as a time.
///
/// # Errors
///
/// [`Failure::Corrupt`] where it is past the times that a time holds.
pub(crate) fn time(time: i64) -> Result<Time, Failure> {
    Timestamp::from_microsecond(time)
        .map(Time::from)
        .map_err(|_| {
            Failure::Corrupt(format!(
                "The database's clock reads {time} µs since 1970, past what a time holds."
            ))
        })
}

/// Returns the `seq` that a column holds.
///
/// # Errors
///
/// [`Failure::Corrupt`] where it is no line's number: below 1, or past 2^53 − 1.
pub(crate) fn seq(seq: i64) -> Result<Seq, Failure> {
    u64::try_from(seq)
        .ok()
        .and_then(Seq::new)
        .ok_or_else(|| Failure::Corrupt(format!("The `seq` {seq} is no line's number.")))
}

/// Returns the head that a column holds: none where it is 0, the head of a log that holds no line.
///
/// # Errors
///
/// [`Failure::Corrupt`] where it is neither 0 nor a line's number, as [`seq`] says.
pub(crate) fn head(number: i64) -> Result<Option<Seq>, Failure> {
    match number {
        0 => Ok(None),
        number => seq(number).map(Some),
    }
}

/// Returns the name of the door `via`, as a row keeps it and the published language writes it.
///
/// # Errors
///
/// [`Failure::Corrupt`] where the published language writes it as no name.
pub(crate) fn via(via: Via) -> Result<String, Failure> {
    serde_json::to_value(via)
        .ok()
        .and_then(|written| written.as_str().map(str::to_owned))
        .ok_or_else(|| Failure::Corrupt(format!("The door `{via:?}` is written as no name.")))
}

/// Returns the organisation whose key is `org`, as a line's digest names it.
///
/// # Errors
///
/// [`Failure::Corrupt`] where the key is no organisation's id.
pub(crate) fn organisation(org: &str) -> Result<OrganisationId, Failure> {
    OrganisationId::from_str(org).map_err(|_| {
        Failure::Corrupt(format!(
            "The store's database is bound to the key `{org}`, which is no organisation's id."
        ))
    })
}

/// Returns the digest that `text` holds, as a statement writes a column's bytes.
///
/// # Errors
///
/// [`Failure::Corrupt`] where it is no line's digest.
pub(crate) fn read_digest(text: &str) -> Result<LineDigest, Failure> {
    LineDigest::read(text)
        .ok_or_else(|| Failure::Corrupt(format!("The digest `{text}` is no line's digest.")))
}

/// Returns `number`, as a column holds it, as a number of the program from 1, where it is one.
pub(crate) fn number(number: i64) -> Option<NonZeroU32> {
    u32::try_from(number).ok().and_then(NonZeroU32::new)
}
