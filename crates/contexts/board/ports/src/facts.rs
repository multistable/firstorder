// SPDX-License-Identifier: Apache-2.0
//! The given facts that the store reads for a decision, under the unit's locks, and the cause of its lines.

use std::collections::BTreeMap;

use wire::board::{ActorId, BoardId, CardId, CommentId, Seq, TagName};

/// Which given facts a decision needs of the store.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wanted {
    /// The board, which the unit has locked, and its capped tags that the command names, whose counts for today are wanted.
    pub capped: Option<(BoardId, Vec<TagName>)>,
    /// The card that a new card grows out of, whose reporter passes to it.
    pub from: Option<CardId>,
    /// The comment that the command cites, by the name that wire's commands give it.
    pub cites: Option<CommentId>,
}

/// The given facts that the store reads, each as [`Wanted`] asked, and the cause of the command's lines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Facts {
    /// How many cards each capped tag has brought today: the cards that a create made on the UTC day of the unit's time, with the tag among its tags. A split's pieces are not counted, and a tag removed since still counts.
    pub today: BTreeMap<TagName, u32>,
    /// The reporter of the card that a new card grows out of. Absent where none was wanted, or the card is not there.
    pub from_reporter: Option<ActorId>,
    /// The `seq` of the line that wrote the cited words: the cause of the command's lines, as each [`Line`](crate::Line) carries it. Absent where none was wanted, or the comment is not on the card.
    pub cause: Option<Seq>,
}
