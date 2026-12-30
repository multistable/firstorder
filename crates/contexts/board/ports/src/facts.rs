// SPDX-License-Identifier: Apache-2.0
//! The given facts that the store reads for a decision, under the unit's locks, and the cause of its lines.

use std::collections::BTreeMap;

use wire::board::{ActorId, BoardId, CardId, CommentId, Seq, TagId};

/// Which given facts a decision needs of the store.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wanted {
    /// The board, which the unit has locked, and its capped tags that the command names, whose counts for today are wanted.
    pub capped: Option<(BoardId, Vec<TagId>)>,
    /// The card that a new card grows out of, whose reporter passes to it.
    pub from: Option<CardId>,
    /// The comment that the command cites, by the name that wire's commands give it, on the card that the command acts on, which the unit has locked. The store holds only that the unit has locked that card: that it is the card that the command acts on is the caller's to hold.
    pub cites: Option<(CardId, CommentId)>,
}

/// The given facts that the store reads, each as [`Wanted`] asked, and the cause of the command's lines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Facts {
    /// How many cards each capped tag has brought today, each tag that was wanted at 0 where it brought none: the cards that a create made on the board on the UTC day of the unit's time, with the tag among the tags that the create gave. A split's pieces are not counted, a tag removed since still counts, and a tag added since does not. The count passes over what a line says that a newer program wrote or that does not read: a tag that it gave is not counted; a piece that it names is, and so is one that it creates, where no other card made on the board that day says that it grew out of the same card. A card whose creation's time or revision does not read is not counted at all.
    pub today: BTreeMap<TagId, u32>,
    /// The reporter of the card that a new card grows out of. Absent where none was wanted, where the card is not there, or where the line that creates it is of a shape that this program does not know.
    pub from_reporter: Option<ActorId>,
    /// The `seq` of the line that last wrote the cited words, the comment or its last edit: the cause of the command's lines, as each [`Line`](crate::Line) carries it. Absent where none was wanted, or the comment is not on the card.
    pub cause: Option<Seq>,
}
