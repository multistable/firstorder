// SPDX-License-Identifier: Apache-2.0
//! The log's lines, as a unit hands them to the store and as the store reads them back: a card, the feed and a replay.

use std::num::NonZeroU16;

use board_domain::Card;
use wire::board::{ActorId, BoardId, CardId, PolicyNumber, Seq, Via};
use wire::log::{Entry, Event};

/// A line that a unit hands to the store to write: what happened on a card, or to the organisation itself, before the store gives it its `seq`, its card's revision and its time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    /// The card that it is about, which the unit has named by [`Store::lock`](crate::Store::lock). Absent from a line about the organisation, which moves no card's revision.
    pub card: Option<CardId>,
    /// What happened.
    pub event: Event,
    /// Who did it.
    pub actor: ActorId,
    /// The door that they came through.
    pub via: Via,
    /// The number of the policy that judged it.
    pub policy: PolicyNumber,
    /// The `seq` of the line that led to it, where one did.
    pub cause: Option<Seq>,
}

/// A card as the store reads it: its lines folded, or the first line that this program cannot read.
#[derive(Clone, Debug, PartialEq)]
pub enum Read {
    /// The card, folded from its lines.
    Card(Box<Card>),
    /// The card holds a line that a newer program wrote, of a kind or a shape that this program does not know: no command is decided on it until this program is newer too.
    Newer {
        /// The card's board, as the store keeps it beside the card's lines, by which a caller decides who is told of the card.
        board: BoardId,
        /// The line's kind.
        kind: String,
        /// The shape of its kind that the line was written in.
        v: NonZeroU16,
    },
}

/// What a follower reads of the feed in one call: lines in `seq` order, and the head.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Followed {
    /// The lines after the place that the follower named, in `seq` order, no more than it asked for.
    pub lines: Vec<Fed>,
    /// The `seq` of the log's last kept line when the lines were read. Absent while the log is empty.
    pub head: Option<Seq>,
}

/// One line of the feed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fed {
    /// A line that this program reads.
    Line(Box<Entry>),
    /// A line that a newer program wrote, of a kind or a shape that this program does not know, passed with its place so that a follower goes on past it.
    Newer {
        /// Its number in the whole log.
        seq: Seq,
        /// The card that it is about, where it is about one.
        card: Option<CardId>,
        /// Its kind.
        kind: String,
        /// The shape of its kind that it was written in.
        v: NonZeroU16,
    },
    /// A line that is unread: of a kind and a shape that this program knows, or of a shape that is none, whose row does not read as one. It is passed with its place, so that a follower goes on past it, and with nothing else that its row holds.
    Unread {
        /// Its number in the whole log.
        seq: Seq,
        /// The card that it is about, where it is about one, whose lines fold into no card while it stands among them.
        card: Option<CardId>,
        /// Its kind.
        kind: String,
    },
}

/// One line of a page, with its board, by which a caller decides who reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Paged {
    /// The board of the card that it is about. Absent from a line about the organisation.
    pub board: Option<BoardId>,
    /// The line, as a follower reads it.
    pub line: Fed,
}

/// What a replay of the whole log found: how much it folded, and each card as kept that differs from the fold of its lines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Replay {
    /// How many cards it folded.
    pub cards: u64,
    /// How many cards it left unfolded, since each holds a line of a kind or a shape that this program does not know.
    pub newer: u64,
    /// How many lines it read.
    pub lines: u64,
    /// The cards as kept that differ from the fold of their lines, by id.
    pub drifted: Vec<CardId>,
}
