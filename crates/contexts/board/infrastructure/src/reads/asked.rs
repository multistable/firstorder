// SPDX-License-Identifier: Apache-2.0
//! The read of a page of a list of asks: which ones wait, and for whom, from what the cards' rows keep of them, and what each says from the line that put it.

use std::collections::BTreeMap;
use std::num::NonZeroU16;

use board_ports::{Failure, KeptAsk, ListReader, ListedAsks};
use pg::{Bound, Transaction};
use uuid::Uuid;
use wire::board::{BoardId, CardId, CardType, Seq};

use super::{fed, last, snapshot};
use crate::failures::{of, read};
use crate::lines::{Row, number};

/// Asks what `$then` says of `waiting`, the asks of the list that `$given` names, each as a row of `$row`, with `$more` for the parameters past the narrowing's six: of the open cards of the organisation that their reader reads and that hold an ask that is not settled, those of one card where it is named, and else those that wait for the reader. It is the one place that says which asks a list holds: the total, the boards and the page are all made here, so that none counts what another lacks.
///
/// The cards are found by the index of those that hold an ask, whose condition is written here as it is there. The time of each ask is looked up by its line's number alone: a plain join would be planned as one over the organisation's whole log, since Postgres takes each card to hold a hundred asks, and a subquery with a limit is asked once of each. An ask whose line has a time that microseconds count no instant for, which no unit writes, is in no list, and fails none.
macro_rules! of_waiting {
    ($row:ident, $then:literal, $given:expr $(, $more:expr)*) => {
        sqlx::query_as!(
            $row,
            "WITH waiting AS (
                SELECT cards.id, cards.board, cards.number, cards.revision, cards.title,
                    cards.type, (ask.kept ->> 'line')::bigint AS line, put.at
                FROM cards
                CROSS JOIN LATERAL jsonb_array_elements(cards.asks::jsonb) AS ask (kept)
                CROSS JOIN LATERAL (
                    SELECT events.at FROM events
                    WHERE events.org = $1 AND events.seq = (ask.kept ->> 'line')::bigint
                    LIMIT 1
                ) AS put
                WHERE cards.org = $1 AND cards.open AND cards.asks <> '[]'
                    AND (cards.board = ANY($2)
                        OR (cardinality($3::text[]) > 0 AND cards.board = ANY($3)
                            AND cards.reporter = $5)
                        OR (cardinality($4::text[]) > 0 AND cards.board = ANY($4)
                            AND cards.owner = $5))
                    AND (cards.id = $6
                        OR ($6::uuid IS NULL AND ask.kept -> 'for' ? ($5::uuid)::text))
                    AND isfinite(put.at) AND put.at < timestamptz '294247-01-01 00:00:00+00'
            )" + $then,
            $given.org,
            &$given.whole,
            &$given.reported,
            &$given.owned,
            $given.actor,
            $given.card
            $(, $more)*
        )
    };
}

/// What [`of_waiting`] narrows by, each as a column holds it.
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
    /// The one card asked for.
    card: Option<Uuid>,
}

/// How many asks a list holds and the boards that hold them, as its statement answers them.
struct Whole {
    /// How many asks.
    total: i64,
    /// The boards, each once.
    boards: Vec<String>,
}

/// An ask of a page, as its card's row holds it.
struct Told {
    /// Its card's id.
    id: Uuid,
    /// Its card's board.
    board: String,
    /// Its card's number on the board.
    number: i64,
    /// How many lines its card has.
    revision: i64,
    /// Its card's title, as the text of its JSON.
    title: String,
    /// Its card's type, as the text of its JSON.
    r#type: Option<String>,
    /// The number of the line that put it.
    line: i64,
}

/// Returns the page of the list of the asks that wait for `reader`, or of every one of `card` that is not settled where it is given, at most `limit` of them that come after the line `after`, with how many the list holds, the boards that hold them and the log's head, as the port's `asks` says, all read in one snapshot.
///
/// # Errors
///
/// [`Failure::Corrupt`] where a row of the page, or a board's id, holds what does not read; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
pub(crate) async fn asks(
    database: &Bound,
    reader: &ListReader,
    card: Option<CardId>,
    (after, limit): (Option<Seq>, NonZeroU16),
) -> Result<ListedAsks, Failure> {
    let org = database.key().as_str();
    let texts = |boards: &[BoardId]| boards.iter().map(BoardId::to_string).collect();
    let given = Narrowing {
        org,
        whole: texts(&reader.whole),
        reported: texts(&reader.reported),
        owned: texts(&reader.owned),
        actor: reader.actor.as_uuid(),
        card: card.map(CardId::as_uuid),
    };
    let mut reading = snapshot(database).await?;
    let whole = of_waiting!(
        Whole,
        r#" SELECT count(*) AS "total!",
                coalesce(array_agg(DISTINCT board), ARRAY[]::text[]) AS "boards!"
            FROM waiting"#,
        given
    )
    .fetch_one(reading.connection())
    .await
    .map_err(|error| of(&error))?;
    let page = of_waiting!(
        Told,
        r#" SELECT id, board, number, revision, title AS "title!", type, line AS "line!"
            FROM waiting
            WHERE $7::bigint IS NULL
                OR (at, line) > ((SELECT events.at FROM events
                    WHERE events.org = $1 AND events.seq = $7), $7)
            ORDER BY at, line LIMIT $8"#,
        given,
        after.map(i64::from),
        i64::from(limit.get())
    )
    .fetch_all(reading.connection())
    .await
    .map_err(|error| of(&error))?;
    let mut lines = put(&mut reading, org, &page).await?;
    let head = last(&mut reading, org).await?;
    reading.finish().await.map_err(read)?;
    let boards = whole.boards.iter().map(|board| of_board(board));
    Ok(ListedAsks {
        asks: page
            .iter()
            .map(|told| kept(told, lines.remove(&told.line)))
            .collect::<Result<_, _>>()?,
        total: u64::try_from(whole.total).unwrap_or(0),
        boards: boards.collect::<Result<_, _>>()?,
        head,
    })
}

/// Returns the lines of the organisation `org` that put the asks of `page`, by their numbers, as `reading` reads them.
async fn put(
    reading: &mut Transaction,
    org: &str,
    page: &[Told],
) -> Result<BTreeMap<i64, Row>, Failure> {
    let numbers: Vec<i64> = page.iter().map(|told| told.line).collect();
    let rows = sqlx::query_as!(
        Row,
        "SELECT seq, card, revision,
            CASE WHEN isfinite(at) AND at < timestamptz '294247-01-01 00:00:00+00'
                THEN (extract(epoch FROM at) * 1000000)::bigint END AS at,
            actor, via, kind, v, body, policy, cause
        FROM events WHERE org = $1 AND seq = ANY($2)",
        org,
        &numbers
    )
    .fetch_all(reading.connection())
    .await
    .map_err(|error| of(&error))?;
    Ok(rows.into_iter().map(|row| (row.seq, row)).collect())
}

/// Returns the board of the id that a card's row holds.
fn of_board(board: &str) -> Result<BoardId, Failure> {
    board.parse().map_err(|_| {
        Failure::Corrupt(format!(
            "A card is kept on the board `{board}`, which is no board's id."
        ))
    })
}

/// Returns the ask that `told` says of its card's row, with `row`, the line that put it.
fn kept(told: &Told, row: Option<Row>) -> Result<KeptAsk, Failure> {
    let card = CardId::from_uuid(told.id);
    let unread = || {
        Failure::Corrupt(format!(
            "The card `{card}` is kept for a list of asks in a form that does not read."
        ))
    };
    let card_type = told.r#type.as_deref().map(serde_json::from_str::<CardType>);
    Ok(KeptAsk {
        card,
        board: of_board(&told.board)?,
        number: number(told.number).ok_or_else(unread)?,
        revision: number(told.revision).ok_or_else(unread)?,
        title: serde_json::from_str(&told.title).map_err(|_| unread())?,
        card_type: card_type.transpose().map_err(|_| unread())?,
        line: fed(row.ok_or_else(unread)?)?,
    })
}
