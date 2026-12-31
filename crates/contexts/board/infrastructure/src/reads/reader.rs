// SPDX-License-Identifier: Apache-2.0
//! Which cards whoever a list is for reads, as the statements of a list ask for them: the condition on a card's row, and the values that it compares with the row. Both stand here once, so that a list of cards and one of asks are never narrowed to different cards for one reader.

use board_ports::ListReader;
use uuid::Uuid;
use wire::board::BoardId;

/// Asks a statement whose text is `$before`, then the condition that a row of `cards` is a card which `$reader`, a [`Reader`], reads, and then each of `$after`, and whose answer is rows of `$row`. The condition takes the statement's first five parameters, and `$more` are those past them. The boards that a reader reads whole, and their own cards, are each asked for only where they have some: so a list for one who reads its boards whole is answered from an index that holds neither a reporter nor an owner, and one for a guest reads no index for boards that they do not read, where Postgres would take any for what no row meets.
macro_rules! of_reader {
    ($row:ident, $before:literal, [$($after:literal),+], $reader:expr $(, $more:expr)*) => {
        sqlx::query_as!(
            $row,
            $before
                + "org = $1
                    AND ((cardinality($2::text[]) > 0 AND board = ANY($2))
                        OR (cardinality($3::text[]) > 0 AND board = ANY($3) AND reporter = $5)
                        OR (cardinality($4::text[]) > 0 AND board = ANY($4) AND owner = $5))"
                $(+ $after)+,
            $reader.org,
            &$reader.whole,
            &$reader.reported,
            &$reader.owned,
            $reader.actor
            $(, $more)*
        )
    };
}

pub(super) use of_reader;

/// Whoever a list is for, with what of each board's cards they read, each as a column holds it: what [`of_reader`] narrows by.
pub(super) struct Reader<'a> {
    /// The organisation.
    pub(super) org: &'a str,
    /// The boards that they read whole.
    pub(super) whole: Vec<String>,
    /// The boards of which they read what they reported.
    pub(super) reported: Vec<String>,
    /// The boards of which they read what they own.
    pub(super) owned: Vec<String>,
    /// Who they are.
    pub(super) actor: Uuid,
}

impl<'a> Reader<'a> {
    /// Returns what narrows the cards of `org` to those that `reader` reads.
    pub(super) fn of(org: &'a str, reader: &ListReader) -> Self {
        let texts = |boards: &[BoardId]| boards.iter().map(BoardId::to_string).collect();
        Self {
            org,
            whole: texts(&reader.whole),
            reported: texts(&reader.reported),
            owned: texts(&reader.owned),
            actor: reader.actor.as_uuid(),
        }
    }
}
