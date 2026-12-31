// SPDX-License-Identifier: Apache-2.0
//! What a card's row keeps for a list of cards: its columns as the card's lines fold into them, which the unit that writes a line writes, and which a replay compares with the row's; and the read of a page of the list, with the count of each role beside it, from those columns alone.

use std::collections::BTreeMap;
use std::num::NonZeroU16;

use board_domain::{Card, Listed};
use board_ports::{Counted, Failure, KeptCard, ListReader, ListedCards};
use jiff::Timestamp;
use pg::{Bound, Transaction};
use uuid::Uuid;
use wire::board::{ActorId, BoardId, CardFilter, CardId, CardType, Seq, TagId};

use super::snapshot;
use crate::failures::{of, read};
use crate::lines::{Readable, Unread, number, seq, time};

/// The columns of a card's row that a list of cards reads, as a row holds them: each absent where no unit has written it, and the type and the engineer where the card has none.
#[derive(PartialEq, Eq)]
pub(crate) struct Columns {
    /// The card's id.
    pub(crate) id: Uuid,
    /// The number of the line that created it.
    pub(crate) created: Option<i64>,
    /// Its title, as the text of its JSON.
    pub(crate) title: Option<String>,
    /// Its type, as the text of its JSON.
    pub(crate) r#type: Option<String>,
    /// The role of its column, as the text of its JSON.
    pub(crate) role: Option<String>,
    /// Since when it stands in a column of that role, in microseconds since the Unix epoch.
    pub(crate) since: Option<i64>,
    /// Who holds it, as the text of its JSON.
    pub(crate) holder: Option<String>,
    /// Its owner.
    pub(crate) owner: Option<Uuid>,
    /// Its reporter.
    pub(crate) reporter: Option<Uuid>,
    /// Its engineer.
    pub(crate) engineer: Option<Uuid>,
    /// The ids of its tags, in their order.
    pub(crate) tags: Option<Vec<String>>,
    /// Whether it is open.
    pub(crate) open: Option<bool>,
}

impl Columns {
    /// Returns what the row of `card` holds, of which a list tells `listed`.
    fn of(card: &Card, listed: &Listed) -> Result<Self, Failure> {
        let card_type = listed.card_type.as_ref().map(serde_json::to_string);
        Ok(Self {
            id: card.id.as_uuid(),
            created: Some(i64::from(listed.created)),
            title: Some(serde_json::to_string(&listed.title).map_err(|_| unwritten())?),
            r#type: card_type.transpose().map_err(|_| unwritten())?,
            role: Some(serde_json::to_string(&listed.role).map_err(|_| unwritten())?),
            since: Some(Timestamp::from(listed.since).as_microsecond()),
            holder: Some(serde_json::to_string(&listed.holder).map_err(|_| unwritten())?),
            owner: Some(listed.owner.as_uuid()),
            reporter: Some(listed.reporter.as_uuid()),
            engineer: listed.engineer.map(ActorId::as_uuid),
            tags: Some(listed.tags.iter().map(TagId::to_string).collect()),
            open: Some(card.closed.is_none()),
        })
    }
}

/// Says that a value which a column keeps as the text of its JSON would be written as none.
fn unwritten() -> Failure {
    Failure::Corrupt("What a list tells of a card would be written as no JSON.".to_owned())
}

/// What a card's lines fold into, with what its row keeps of them for a list.
pub(crate) enum Folded {
    /// The card, and its columns.
    Card(Box<Card>, Box<Columns>),
    /// Nothing: a line that a newer program wrote is among them.
    Newer,
    /// Nothing: a line that does not read is among them, and none that a newer program wrote.
    Unread,
}

/// Folds `lines`, a card's in the order of its revisions, each as [`parsed`](crate::lines::parsed) read it, into the card and the columns that its row keeps, as [`lines::folded`](crate::lines::folded) folds a card. None where they make no card.
///
/// # Errors
///
/// [`Failure::Corrupt`] where what a list tells of the card would be written as no JSON.
pub(crate) fn folded(
    lines: impl IntoIterator<Item = Result<Readable, Unread>>,
) -> Result<Option<Folded>, Failure> {
    let (mut entries, mut unread) = (Vec::new(), false);
    for line in lines {
        match line {
            Ok(Readable::Entry(entry)) => entries.push(*entry),
            Ok(Readable::Newer { kind: _, v: _ }) => return Ok(Some(Folded::Newer)),
            Err(Unread { seq: _, kind: _ }) => unread = true,
        }
    }
    if unread {
        return Ok(Some(Folded::Unread));
    }
    board_domain::listed(&entries)
        .map(|(card, listed)| {
            let columns = Columns::of(&card, &listed)?;
            Ok(Folded::Card(Box::new(card), Box::new(columns)))
        })
        .transpose()
}

/// Returns the columns of every card of the organisation `org` as its row holds them, by the card's id, as `reading` reads them. A `since` that microseconds count no instant for, which no unit writes, is read as absent, so that a replay names its card and fails no read whole.
///
/// # Errors
///
/// [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(super) async fn kept(
    reading: &mut Transaction,
    org: &str,
) -> Result<BTreeMap<Uuid, Columns>, Failure> {
    let rows = sqlx::query_as!(
        Columns,
        "SELECT id, created, title, type, role,
            CASE WHEN isfinite(since) AND since < timestamptz '294247-01-01 00:00:00+00'
                THEN (extract(epoch FROM since) * 1000000)::bigint END AS since,
            holder, owner, reporter, engineer, tags, open
        FROM cards WHERE org = $1",
        org
    )
    .fetch_all(reading.connection())
    .await
    .map_err(|error| of(&error))?;
    Ok(rows.into_iter().map(|row| (row.id, row)).collect())
}

/// Asks what `$then` says of `narrowed`, the open cards of `$given` that their reader reads and that its filter leaves, whatever their role, each as a row of `$row`, with `$more` for the parameters past the narrowing's ten. It is the one place that says which cards a list holds: the page's statement and the counts' are both made here, so that neither narrows by a rule that the other lacks. A row whose `since` microseconds count no instant for, which no unit writes and a replay names, is in neither, and fails neither. A reader's own cards are asked for only where a board gives them some, so that a list for one who reads its boards whole is answered from an index that holds neither a reporter nor an owner.
macro_rules! of_narrowed {
    ($row:ident, $then:literal, $given:expr $(, $more:expr)*) => {
        sqlx::query_as!(
            $row,
            "WITH narrowed AS (
                SELECT id, board, number, revision, created, title, type, role, since, holder,
                    owner, reporter, engineer, tags
                FROM cards
                WHERE org = $1 AND open
                    AND isfinite(since) AND since < timestamptz '294247-01-01 00:00:00+00'
                    AND (board = ANY($2)
                        OR (cardinality($3::text[]) > 0 AND board = ANY($3) AND reporter = $5)
                        OR (cardinality($4::text[]) > 0 AND board = ANY($4) AND owner = $5))
                    AND ($6::text IS NULL OR board = $6)
                    AND ($7::uuid IS NULL OR owner = $7)
                    AND ($8::text IS NULL OR holder = $8)
                    AND ($9::text IS NULL OR $9 = ANY(tags))
                    AND ($10::text IS NULL OR type = $10)
            )" + $then,
            $given.org,
            &$given.whole,
            &$given.reported,
            &$given.owned,
            $given.actor,
            $given.board,
            $given.owner,
            $given.holder,
            $given.tag,
            $given.card_type
            $(, $more)*
        )
    };
}

/// What [`of_narrowed`] narrows by, each as a column holds it.
struct Narrowing<'a> {
    /// The organisation.
    org: &'a str,
    /// The boards that the reader reads whole.
    whole: Vec<String>,
    /// The boards of which they read what they reported.
    reported: Vec<String>,
    /// The boards of which they read what they own.
    owned: Vec<String>,
    /// Who they are.
    actor: Uuid,
    /// The one board asked for.
    board: Option<&'a str>,
    /// The owner asked for.
    owner: Option<Uuid>,
    /// The holder asked for, as the text of its JSON.
    holder: Option<String>,
    /// The tag asked for.
    tag: Option<&'a str>,
    /// The type asked for, as the text of its JSON.
    card_type: Option<String>,
}

impl<'a> Narrowing<'a> {
    /// Returns what narrows the cards of `org` to those that `reader` reads and that `filter`, but its role, leaves.
    fn of(org: &'a str, reader: &ListReader, filter: &'a CardFilter) -> Result<Self, Failure> {
        let CardFilter {
            board,
            role: _,
            owner,
            holder,
            tag,
            r#type,
        } = filter;
        let texts = |boards: &[BoardId]| boards.iter().map(BoardId::to_string).collect();
        let holder = holder.as_ref().map(serde_json::to_string);
        let card_type = r#type.as_ref().map(serde_json::to_string);
        Ok(Self {
            org,
            whole: texts(&reader.whole),
            reported: texts(&reader.reported),
            owned: texts(&reader.owned),
            actor: reader.actor.as_uuid(),
            board: board.as_ref().map(BoardId::as_str),
            owner: owner.map(ActorId::as_uuid),
            holder: holder.transpose().map_err(|_| unwritten())?,
            tag: tag.as_ref().map(TagId::as_str),
            card_type: card_type.transpose().map_err(|_| unwritten())?,
        })
    }
}

/// A role's count, as its statement answers it.
struct Count {
    /// The role, as the text of its JSON.
    role: String,
    /// How many cards stand there.
    cards: i64,
    /// Since when the oldest does, in microseconds since the Unix epoch.
    oldest: i64,
}

/// A card of a page, as its row holds it.
struct Told {
    /// Its id.
    id: Uuid,
    /// Its board.
    board: String,
    /// Its number on the board.
    number: i64,
    /// How many lines it has.
    revision: i64,
    /// The number of the line that created it.
    created: i64,
    /// Its title, as the text of its JSON.
    title: String,
    /// Its type, as the text of its JSON.
    r#type: Option<String>,
    /// The role of its column, as the text of its JSON.
    role: String,
    /// Since when it stands there, in microseconds since the Unix epoch.
    since: i64,
    /// Who holds it, as the text of its JSON.
    holder: String,
    /// Its owner.
    owner: Uuid,
    /// Its reporter.
    reporter: Uuid,
    /// Its engineer.
    engineer: Option<Uuid>,
    /// The ids of its tags, in their order.
    tags: Vec<String>,
}

/// Returns the page of the list of the cards of the organisation that `database` is bound to that `reader` reads and that `filter` leaves, at most `limit` of them that a line before `after` created, with the counts beside them, as the port's `listed` says, the two read in one snapshot.
///
/// # Errors
///
/// [`Failure::Corrupt`] where a row that is listed or counted holds what does not read; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn listed(
    database: &Bound,
    reader: &ListReader,
    filter: &CardFilter,
    (after, limit): (Option<Seq>, NonZeroU16),
) -> Result<ListedCards, Failure> {
    let given = Narrowing::of(database.key().as_str(), reader, filter)?;
    let role = filter.role.as_ref().map(serde_json::to_string);
    let role = role.transpose().map_err(|_| unwritten())?;
    let mut reading = snapshot(database).await?;
    let counts = of_narrowed!(
        Count,
        r#" SELECT role AS "role!", count(*) AS "cards!",
                (extract(epoch FROM min(since)) * 1000000)::bigint AS "oldest!"
            FROM narrowed GROUP BY role ORDER BY role"#,
        given
    )
    .fetch_all(reading.connection())
    .await
    .map_err(|error| of(&error))?;
    let cards = of_narrowed!(
        Told,
        r#" SELECT id, board, number, revision, created AS "created!", title AS "title!", type,
                role AS "role!", (extract(epoch FROM since) * 1000000)::bigint AS "since!",
                holder AS "holder!", owner AS "owner!", reporter AS "reporter!", engineer,
                tags AS "tags!"
            FROM narrowed
            WHERE ($11::text IS NULL OR role = $11) AND ($12::bigint IS NULL OR created < $12)
            ORDER BY created DESC LIMIT $13"#,
        given,
        role,
        after.map(i64::from),
        i64::from(limit.get())
    )
    .fetch_all(reading.connection())
    .await
    .map_err(|error| of(&error))?;
    reading.finish().await.map_err(read)?;
    Ok(ListedCards {
        cards: cards.iter().map(told).collect::<Result<_, _>>()?,
        counts: counts.iter().map(counted).collect::<Result<_, _>>()?,
    })
}

/// Returns the count that `row` holds.
fn counted(row: &Count) -> Result<Counted, Failure> {
    let unread = || {
        Failure::Corrupt(format!(
            "The cards of the role `{}` are kept for a list in a form that does not read.",
            row.role
        ))
    };
    Ok(Counted {
        role: serde_json::from_str(&row.role).map_err(|_| unread())?,
        cards: u64::try_from(row.cards).map_err(|_| unread())?,
        oldest: time(row.oldest)?,
    })
}

/// Returns the card that `row` holds.
fn told(row: &Told) -> Result<KeptCard, Failure> {
    let id = CardId::from_uuid(row.id);
    let unread = || {
        Failure::Corrupt(format!(
            "The card `{id}` is kept for a list in a form that does not read."
        ))
    };
    let card_type = row.r#type.as_deref().map(serde_json::from_str::<CardType>);
    let tags: Option<Vec<TagId>> = row.tags.iter().map(|tag| tag.parse().ok()).collect();
    Ok(KeptCard {
        id,
        board: row.board.parse().map_err(|_| unread())?,
        number: number(row.number).ok_or_else(unread)?,
        revision: number(row.revision).ok_or_else(unread)?,
        listed: Listed {
            created: seq(row.created)?,
            title: serde_json::from_str(&row.title).map_err(|_| unread())?,
            card_type: card_type.transpose().map_err(|_| unread())?,
            role: serde_json::from_str(&row.role).map_err(|_| unread())?,
            since: time(row.since)?,
            holder: serde_json::from_str(&row.holder).map_err(|_| unread())?,
            owner: ActorId::from_uuid(row.owner),
            reporter: ActorId::from_uuid(row.reporter),
            engineer: row.engineer.map(ActorId::from_uuid),
            tags: tags.ok_or_else(unread)?,
        },
    })
}
