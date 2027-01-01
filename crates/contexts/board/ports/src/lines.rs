// SPDX-License-Identifier: Apache-2.0
//! The log's lines, as a unit hands them to the store and as the store reads them back: a card, the feed, a list of cards, a list of asks and a replay.

use std::collections::BTreeSet;
use std::num::{NonZeroU16, NonZeroU32};

use board_domain::{Card, Listed};
use wire::board::{ActorId, BoardId, CardId, CardType, PolicyNumber, Role, Seq, Via};
use wire::log::{Entry, Event};
use wire::{Open, Time};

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

/// What names a card to a store: its id, or its board and its number there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CardNamed {
    /// The card's id.
    Id(CardId),
    /// The card's board, and its number on that board.
    Numbered(BoardId, NonZeroU32),
}

/// A card as a store reads it with its lines, both of one moment.
#[derive(Clone, Debug, PartialEq)]
pub struct WithLines {
    /// The card.
    pub read: Read,
    /// Every line of it, in the card's order. None where the card holds a line that a newer program wrote.
    pub lines: Vec<Entry>,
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

/// Whoever a list of cards, or of asks, is for, with what of each board's cards they read. Of a board that none of the three names, a list tells nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListReader {
    /// Who they are.
    pub actor: ActorId,
    /// The boards of which they read every card.
    pub whole: Vec<BoardId>,
    /// The boards of which they read the cards that they reported.
    pub reported: Vec<BoardId>,
    /// The boards of which they read the cards that they own.
    pub owned: Vec<BoardId>,
}

impl ListReader {
    /// Returns whether they read no card of any board, so that a list for them holds none.
    #[must_use]
    pub const fn reads_none(&self) -> bool {
        self.whole.is_empty() && self.reported.is_empty() && self.owned.is_empty()
    }
}

/// What the store reads for one page of a list of cards, all at one moment.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ListedCards {
    /// The page's cards, the newest first.
    pub cards: Vec<KeptCard>,
    /// The count of each role that a card of the list stands in, whatever page is read, by the role's name.
    pub counts: Vec<Counted>,
}

/// A card as the store keeps it for a list: folded from no line as it is read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeptCard {
    /// Its id.
    pub id: CardId,
    /// Its board.
    pub board: BoardId,
    /// Its number on the board.
    pub number: NonZeroU32,
    /// How many lines of the log are about it.
    pub revision: NonZeroU32,
    /// What a list tells of it beside.
    pub listed: Listed,
}

/// The count of the cards of a list that stand in the columns of one role.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Counted {
    /// The role.
    pub role: Open<Role>,
    /// How many cards stand there, one at the least.
    pub cards: u64,
    /// Since when the one that has stood there longest does.
    pub oldest: Time,
}

/// What the store reads for one page of a list of asks, all at one moment.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ListedAsks {
    /// The page's asks, the one put first before the others.
    pub asks: Vec<KeptAsk>,
    /// How many asks the list holds, whatever page is read.
    pub total: u64,
    /// The boards of the cards that hold them, whatever page is read.
    pub boards: BTreeSet<BoardId>,
    /// The `seq` of the log's last kept line when the list was read. Absent while the log is empty.
    pub head: Option<Seq>,
}

/// An ask that is not settled, as the store gives it for a list: what its card's row says of the card, folded from no line as it is read, and the line that put it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeptAsk {
    /// Its card's id.
    pub card: CardId,
    /// Its card's board.
    pub board: BoardId,
    /// Its card's number on the board.
    pub number: NonZeroU32,
    /// How many lines of the log are about its card.
    pub revision: NonZeroU32,
    /// Its card's title.
    pub title: String,
    /// Its card's type. Absent until someone gives it one.
    pub card_type: Option<CardType>,
    /// The line that put it, read from the log as a follower reads it, which alone holds its words.
    pub line: Fed,
}

/// What a replay of the whole log found: how much it folded, each card as kept that differs from the fold of its lines, and each line that does not read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Replay {
    /// How many cards it folded.
    pub cards: u64,
    /// How many cards it left unfolded, since each holds a line of a kind or a shape that this program does not know.
    pub newer: u64,
    /// How many lines it read, those that do not read among them.
    pub lines: u64,
    /// The cards as kept that differ from the fold of their lines, by id.
    pub drifted: Vec<CardId>,
    /// The lines that are unread, by their numbers, as their rows hold them, each row whose number is none that a line has among them, whatever its kind and its shape. The card of each was left unfolded, and is counted among neither the cards folded nor, but where a line of it is of a kind or a shape that this program does not know, the newer ones.
    pub unread: Vec<UnreadLine>,
}

/// An unread line, as a replay names it: which it is, and nothing else that its row holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnreadLine {
    /// Its number in the whole log. Absent where its row holds none that a line has.
    pub seq: Option<Seq>,
    /// The card that it is about, where it is about one.
    pub card: Option<CardId>,
    /// Its kind.
    pub kind: String,
}
