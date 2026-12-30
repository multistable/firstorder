// SPDX-License-Identifier: Apache-2.0
//! What a card's row keeps for a list of cards: its columns as the card's lines fold into them, which the unit that writes a line writes, and which a replay compares with the row's.

use std::collections::BTreeMap;

use board_domain::{Card, Listed};
use board_ports::Failure;
use jiff::Timestamp;
use pg::Transaction;
use uuid::Uuid;
use wire::board::{ActorId, TagId};

use crate::failures::of;
use crate::lines::{Readable, Row, readable};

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
    /// Nothing: a line that this program cannot read is among them.
    Newer,
}

/// Folds `rows`, a card's lines in the order of its revisions, as [`lines::folded`](crate::lines::folded) does, into the card and the columns that its row keeps. None where they make no card.
///
/// # Errors
///
/// [`Failure::Unread`] where a line of a kind and a shape that this program knows does not read.
pub(crate) fn folded(rows: Vec<Row>) -> Result<Option<Folded>, Failure> {
    let mut entries = Vec::with_capacity(rows.len());
    for row in rows {
        match readable(row)? {
            Readable::Entry(entry) => entries.push(*entry),
            Readable::Newer { kind: _, v: _ } => return Ok(Some(Folded::Newer)),
        }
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
